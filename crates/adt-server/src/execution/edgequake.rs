//! EdgeQuake uploads, status, cleanup and queries for one profile-only workspace.
use super::*;
use adt_adapters::{EdgeQuakeClient, EdgeQuakeState};

/// A stored excerpt found by a query. Text from outside the projection is never returned.
#[derive(Serialize)]
pub(crate) struct QueryHit {
    evidence_id: String,
    document_id: String,
    text: String,
    score: f64,
}

#[derive(Serialize)]
pub(crate) struct QueryResult {
    hits: Vec<QueryHit>,
    /// Passages dropped because they differ from the authorized text.
    withheld: usize,
    /// EdgeQuake shortened or left out passages to fit its response limit.
    truncated: bool,
}

fn documents(op: &ExternalOperation) -> Vec<RemoteCorrelation> {
    op.correlations
        .iter()
        .filter(|c| c.kind == CorrelationKind::Document)
        .cloned()
        .collect()
}

/// The command already sent for this action and source, if any.
fn dispatched<'a>(
    op: &'a ExternalOperation,
    action: ExternalAction,
    evidence_id: Option<&String>,
) -> Option<&'a ExternalCommand> {
    op.commands.iter().find(|command| {
        command.spec.action == action
            && command.spec.evidence_id.as_ref() == evidence_id
            && !matches!(
                command.status,
                ExternalCommandStatus::Prepared | ExternalCommandStatus::Invalidated
            )
    })
}

fn command(key: String, action: ExternalAction, evidence_id: Option<String>) -> CommandSpec {
    CommandSpec {
        key,
        action,
        evidence_id,
        expected_revision: None,
    }
}

impl ExternalHost {
    fn edgequake(&self, p: &Principal, profile: &str) -> Result<EdgeQuakeClient> {
        let grant = self.grant(p, profile, ExternalKind::EdgequakeUpload)?;
        let config = self.adapters.edgequake.as_ref().ok_or(Error::Forbidden)?;
        let token = std::env::var(&config.bearer_token_env).map_err(|_| {
            Error::Validation("Configured EdgeQuake credential reference is unavailable")
        })?;
        let validated = self
            .adapters
            .validate()
            .map_err(|_| Error::Validation("Invalid adapter binding"))?;
        EdgeQuakeClient::new(
            &validated,
            &p.tenant_id,
            profile,
            &token,
            grant.edgequake_workspace_isolation_confirmed,
            self.config.http.clone(),
        )
        .map_err(remote_error)
    }

    pub(super) async fn edgequake_upload(
        &self,
        p: &Principal,
        profile: &str,
        work: ExternalWork,
    ) -> Result<ExternalOperation> {
        let sent = documents(&work.operation);
        let id = work.operation.id;
        let client = self
            .edgequake(p, profile)?
            .with_dispatch_check(self.dispatch_check(p, profile, &id));
        for projection in work.projections {
            let evidence = projection.source.evidence_id;
            if sent
                .iter()
                .any(|c| c.evidence_id.as_ref() == Some(&evidence))
            {
                continue;
            }
            let title = format!("adt-{id}-{evidence}");
            // Check first: a failed check then leaves the upload unclaimed and repeatable.
            let verified = client.verify().await.map_err(remote_error)?;
            let claimed = self.prepare(
                p,
                profile,
                &id,
                command(
                    format!("upload:{evidence}"),
                    ExternalAction::Upload,
                    Some(evidence.clone()),
                ),
                |_| Ok(projection.text.clone().into_bytes()),
            )?;
            match client.ingest(verified, &title, &projection.text).await {
                Ok(document) => self.observe(
                    p,
                    profile,
                    &claimed,
                    ObservationStatus::Pending,
                    vec![correlation(
                        CorrelationKind::Document,
                        document,
                        Some(evidence),
                        None,
                    )],
                    None,
                )?,
                Err(error) => return self.failure(p, profile, &claimed, error),
            };
        }
        let op = self.store.get_external(p, profile, &id)?;
        self.edgequake_reconcile(p, profile, op).await
    }

    /// Reuse one command for repeated reads or deletions of the same target, so that
    /// waiting for EdgeQuake cannot use up the operation's command limit.
    fn repeatable(
        &self,
        p: &Principal,
        profile: &str,
        op: &ExternalOperation,
        action: ExternalAction,
        evidence_id: Option<String>,
    ) -> Result<ExternalCommandWork> {
        if let Some(command) = dispatched(op, action, evidence_id.as_ref()) {
            return Ok(ExternalCommandWork {
                operation: op.clone(),
                command: command.clone(),
                body: vec![],
            });
        }
        let key = format!("{action:?}:{}", uuid::Uuid::new_v4()).to_lowercase();
        self.prepare(
            p,
            profile,
            &op.id,
            command(key, action, evidence_id),
            |_| Ok(vec![]),
        )
    }

    /// A failed read changes nothing, so a completed operation stays completed.
    pub(super) async fn edgequake_reconcile(
        &self,
        p: &Principal,
        profile: &str,
        op: ExternalOperation,
    ) -> Result<ExternalOperation> {
        let known = documents(&op);
        // Cleanup reads its own progress; a missing document is expected there.
        if known.is_empty() || op.cleanup_requested {
            return Ok(op);
        }
        let client = self.edgequake(p, profile)?;
        let verified = client.verify().await.map_err(remote_error)?;
        let mut indexed = 0;
        let mut failed = false;
        for document in &known {
            match client
                .document(&verified, &document.remote_id)
                .await
                .map_err(remote_error)?
            {
                EdgeQuakeState::Indexed => indexed += 1,
                EdgeQuakeState::Processing => (),
                _ => failed = true,
            }
        }
        let status = if failed {
            ObservationStatus::Failed
        } else if indexed == op.sources.len() {
            ObservationStatus::Completed
        } else {
            ObservationStatus::Pending
        };
        let poll = self.repeatable(p, profile, &op, ExternalAction::Poll, None)?;
        self.observe(p, profile, &poll, status, known, None)
    }

    /// Try every document, then report the first problem. One refused deletion must not
    /// leave the others in place.
    pub(super) async fn edgequake_cleanup(
        &self,
        p: &Principal,
        profile: &str,
        op: ExternalOperation,
    ) -> Result<ExternalOperation> {
        let client = self.edgequake(p, profile)?;
        let verified = client.verify().await.map_err(remote_error)?;
        let mut problem = None;
        for document in documents(&op) {
            if op
                .cleanup_receipts
                .iter()
                .any(|r| r.kind == document.kind && r.remote_id == document.remote_id)
            {
                continue;
            }
            let state = match client.document(&verified, &document.remote_id).await {
                Ok(state) => state,
                Err(error) => {
                    problem.get_or_insert(remote_error(error));
                    continue;
                }
            };
            let evidence = document.evidence_id.clone();
            // The command exists only if this service saw the document before. Without
            // that, "missing" may only mean that the credential cannot see it.
            if state == EdgeQuakeState::Absent
                && dispatched(&op, ExternalAction::Delete, evidence.as_ref()).is_none()
            {
                problem.get_or_insert(Error::Validation(
                    "EdgeQuake reports a document as missing that this service did not delete",
                ));
                continue;
            }
            let delete = self.repeatable(p, profile, &op, ExternalAction::Delete, evidence)?;
            // Record that the document exists before a deletion that may be refused.
            if state != EdgeQuakeState::Absent && op.operator_confirmed_absent_at.is_some() {
                let seen = vec![document.clone()];
                self.observe(p, profile, &delete, ObservationStatus::Pending, seen, None)?;
            }
            let status = match state {
                EdgeQuakeState::Absent => ObservationStatus::Deleted,
                EdgeQuakeState::Deleting => ObservationStatus::Pending,
                _ => match client.delete_document(&verified, &document.remote_id).await {
                    Ok(()) => ObservationStatus::Pending,
                    Err(error) => {
                        self.failure(p, profile, &delete, error.clone())?;
                        problem.get_or_insert(remote_error(error));
                        continue;
                    }
                },
            };
            self.observe(p, profile, &delete, status, vec![document], None)?;
        }
        match problem {
            Some(error) => Err(error),
            None => self.store.get_external(p, profile, &op.id),
        }
    }

    pub(crate) async fn edgequake_query(
        &self,
        p: &Principal,
        profile: &str,
        id: &str,
        query: &str,
    ) -> Result<QueryResult> {
        let work = self.store.external_work(p, profile, id)?;
        self.current_binding(p, profile, &work.operation)?;
        if work.operation.kind != ExternalKind::EdgequakeUpload
            || work.operation.status != ExternalStatus::Completed
        {
            return Err(Error::Conflict);
        }
        let owners: BTreeMap<String, String> = documents(&work.operation)
            .into_iter()
            .filter_map(|c| Some((c.remote_id, c.evidence_id?)))
            .collect();
        let client = self
            .edgequake(p, profile)?
            .with_dispatch_check(self.dispatch_check(p, profile, id));
        let verified = client.verify().await.map_err(remote_error)?;
        let found = client
            .retrieve(verified, query, &owners.keys().cloned().collect())
            .await
            .map_err(remote_error)?;
        let total = found.hits.len();
        let hits: Vec<_> = found
            .hits
            .into_iter()
            .filter_map(|hit| {
                let evidence = owners.get(&hit.document_id)?;
                let text = hit.text.trim();
                let stored = work.projections.iter().any(|projection| {
                    projection.source.evidence_id == *evidence && projection.text.contains(text)
                });
                (stored && !text.is_empty()).then(|| QueryHit {
                    evidence_id: evidence.clone(),
                    text: text.to_owned(),
                    document_id: hit.document_id,
                    score: hit.score,
                })
            })
            .collect();
        // Release text only while its source version is still current.
        self.store.external_work(p, profile, id)?;
        Ok(QueryResult {
            withheld: total - hits.len(),
            truncated: found.truncated,
            hits,
        })
    }
}
