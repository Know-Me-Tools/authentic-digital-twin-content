//! Trusted host execution. Kernels have no network or credential access.
mod edgequake;

use crate::config::sha256;
use adt_adapters::{
    AdapterConfig, HttpError, HttpPolicy,
    memory::{MemoryClient, MemoryEntityInput, MemoryGraph},
    uar::{
        UarAdmitTask, UarAttempt, UarClient, UarClientConfig, UarControl, UarCreateTask,
        UarReservation,
    },
};
use adt_core::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

#[derive(Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExecutionConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub http: HttpPolicy,
    #[serde(default)]
    pub grants: Vec<ExecutionGrant>,
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExecutionGrant {
    pub tenant_id: String,
    pub profile_id: String,
    #[serde(default)]
    pub allow_uar_upload: bool,
    #[serde(default)]
    pub allow_generation: bool,
    #[serde(default)]
    pub allow_memory_projection: bool,
    #[serde(default)]
    pub memory_gateway_isolation_confirmed: bool,
    #[serde(default)]
    pub allow_edgequake_upload: bool,
    #[serde(default)]
    pub edgequake_workspace_isolation_confirmed: bool,
    pub uar_expected_version: Option<String>,
    pub uar_instance_id: Option<String>,
    pub uar_member_id: Option<String>,
    pub uar_role: Option<String>,
    pub reservation: Option<UarReservation>,
}
impl ExecutionConfig {
    pub fn validate(&self) -> std::result::Result<(), &'static str> {
        let mut seen = BTreeSet::new();
        if self.grants.len() > 10_000 {
            return Err("Execution grant limit exceeded");
        }
        for g in &self.grants {
            if g.tenant_id.is_empty()
                || g.profile_id.is_empty()
                || g.profile_id == "*"
                || !seen.insert((&g.tenant_id, &g.profile_id))
            {
                return Err("Execution requires unique exact tenant/profile grants");
            }
            if g.allow_generation
                && (g.uar_member_id.as_ref().is_none_or(String::is_empty)
                    || g.uar_role.as_ref().is_none_or(String::is_empty)
                    || g.reservation.as_ref().is_none_or(|r| {
                        r.tokens == 0
                            || r.tokens > 1_000_000
                            || r.cost_microunits > 1_000_000_000
                            || r.elapsed_seconds == 0
                            || r.elapsed_seconds > 3600
                    }))
            {
                return Err("Generation requires an explicit member, role and bounded reservation");
            }
            if (g.allow_generation || g.allow_uar_upload)
                && (g.uar_expected_version.as_ref().is_none_or(String::is_empty)
                    || g.uar_instance_id.as_ref().is_none_or(String::is_empty))
            {
                return Err("UAR execution requires an exact version and instance identity");
            }
            if g.allow_memory_projection && !g.memory_gateway_isolation_confirmed {
                return Err("Memory execution requires confirmed gateway isolation");
            }
            if g.allow_edgequake_upload && !g.edgequake_workspace_isolation_confirmed {
                return Err("EdgeQuake execution requires confirmed workspace isolation");
            }
        }
        Ok(())
    }
}

#[derive(Clone)]
pub(crate) struct ExternalHost {
    pub store: Store,
    config: Arc<ExecutionConfig>,
    adapters: Arc<AdapterConfig>,
}
impl ExternalHost {
    pub fn new(store: Store, config: ExecutionConfig, adapters: AdapterConfig) -> Self {
        Self {
            store,
            config: Arc::new(config),
            adapters: Arc::new(adapters),
        }
    }
    fn grant(&self, p: &Principal, profile: &str, kind: ExternalKind) -> Result<&ExecutionGrant> {
        if !self.config.enabled {
            return Err(Error::Validation("External execution is disabled"));
        }
        if !p.allows_profile(profile) {
            return Err(Error::Forbidden);
        }
        let grant = self
            .config
            .grants
            .iter()
            .find(|g| g.tenant_id == p.tenant_id && g.profile_id == profile)
            .ok_or(Error::Forbidden)?;
        if !match kind {
            ExternalKind::UarUpload => grant.allow_uar_upload,
            ExternalKind::UarGenerate => grant.allow_generation,
            ExternalKind::MemoryProject => grant.allow_memory_projection,
            ExternalKind::EdgequakeUpload => grant.allow_edgequake_upload,
        } {
            return Err(Error::Forbidden);
        }
        Ok(grant)
    }
    fn binding(&self, p: &Principal, profile: &str, kind: ExternalKind) -> Result<HostBinding> {
        self.grant(p, profile, kind)?;
        let mut binding = HostBinding {
            binding_id: String::new(),
            endpoint_id: String::new(),
            owner_id: None,
            workspace_id: None,
            knowledge_base_id: None,
            team_id: None,
            namespace: None,
            database: None,
        };
        match kind {
            ExternalKind::UarUpload | ExternalKind::UarGenerate => {
                let c = self.adapters.uar.as_ref().ok_or(Error::Forbidden)?;
                let b = c
                    .bindings
                    .iter()
                    .find(|b| b.tenant_id == p.tenant_id && b.profile_id == profile)
                    .ok_or(Error::Forbidden)?;
                binding.endpoint_id = sha256(c.endpoint.as_bytes());
                binding.owner_id = Some(b.owner_key.clone());
                binding.workspace_id = Some(b.workspace_id.clone());
                binding.knowledge_base_id = Some(b.knowledge_base_id.clone());
                // Uploads record no team, so adding one later cannot block their cleanup.
                if kind == ExternalKind::UarGenerate {
                    binding.team_id = b.team_instance_id.clone();
                }
            }
            ExternalKind::MemoryProject => {
                let c = self
                    .adapters
                    .surreal_memory
                    .as_ref()
                    .ok_or(Error::Forbidden)?;
                let b = c
                    .bindings
                    .iter()
                    .find(|b| b.tenant_id == p.tenant_id && b.profile_id == profile)
                    .ok_or(Error::Forbidden)?;
                binding.endpoint_id =
                    sha256(format!("{}|{}", b.memory_endpoint, c.database_endpoint).as_bytes());
                binding.namespace = Some(b.namespace.clone());
                binding.database = Some(b.database.clone());
            }
            ExternalKind::EdgequakeUpload => {
                let c = self.adapters.edgequake.as_ref().ok_or(Error::Forbidden)?;
                let b = c
                    .bindings
                    .iter()
                    .find(|b| b.tenant_id == p.tenant_id && b.profile_id == profile)
                    .ok_or(Error::Forbidden)?;
                let endpoint = c.canonical_endpoint().map_err(|_| Error::Forbidden)?;
                binding.endpoint_id = sha256(endpoint.as_bytes());
                binding.workspace_id = Some(b.workspace_id.clone());
            }
        }
        binding.binding_id = sha256(&serde_json::to_vec(&binding).map_err(|_| Error::Storage)?);
        Ok(binding)
    }
    fn uar(&self, p: &Principal, profile: &str, kind: ExternalKind) -> Result<UarClient> {
        let grant = self.grant(p, profile, kind)?;
        let c = self.adapters.uar.as_ref().ok_or(Error::Forbidden)?;
        let b = c
            .bindings
            .iter()
            .find(|b| b.tenant_id == p.tenant_id && b.profile_id == profile)
            .ok_or(Error::Forbidden)?;
        // This is the only UAR credential lookup; disabled/ungranted requests never reach it.
        let token = c
            .bearer_token_env
            .as_ref()
            .map(std::env::var)
            .transpose()
            .map_err(|_| Error::Validation("Configured UAR credential reference is unavailable"))?;
        UarClient::new(
            UarClientConfig {
                endpoint: c.endpoint.clone(),
                expected_version: grant.uar_expected_version.clone().ok_or(Error::Forbidden)?,
                instance_id: grant.uar_instance_id.clone().ok_or(Error::Forbidden)?,
                owner_id: b.owner_key.clone(),
                document_owner_id: b
                    .document_owner_key
                    .clone()
                    .unwrap_or_else(|| b.owner_key.clone()),
                workspace_id: b.workspace_id.clone(),
                team_id: b.team_instance_id.clone(),
                knowledge_base_id: b.knowledge_base_id.clone(),
                http: self.config.http.clone(),
            },
            token.as_deref(),
        )
        .map_err(remote_error)
    }
    fn memory(&self, p: &Principal, profile: &str) -> Result<MemoryClient> {
        let grant = self.grant(p, profile, ExternalKind::MemoryProject)?;
        let c = self
            .adapters
            .surreal_memory
            .as_ref()
            .ok_or(Error::Forbidden)?;
        let b = c
            .bindings
            .iter()
            .find(|b| b.tenant_id == p.tenant_id && b.profile_id == profile)
            .ok_or(Error::Forbidden)?;
        let token = std::env::var(&b.bearer_token_env).map_err(|_| {
            Error::Validation("Configured memory credential reference is unavailable")
        })?;
        let validated = self
            .adapters
            .validate()
            .map_err(|_| Error::Validation("Invalid adapter binding"))?;
        MemoryClient::new(
            &validated,
            &p.tenant_id,
            profile,
            &token,
            grant.memory_gateway_isolation_confirmed,
            self.config.http.clone(),
        )
        .map_err(remote_error)
    }
    fn dispatch_check(
        &self,
        p: &Principal,
        profile: &str,
        id: &str,
    ) -> Arc<dyn Fn() -> std::result::Result<(), HttpError> + Send + Sync> {
        let store = self.store.clone();
        let principal = p.clone();
        let profile = profile.to_owned();
        let id = id.to_owned();
        Arc::new(move || {
            store
                .external_work(&principal, &profile, &id)
                .map(|_| ())
                .map_err(|_| HttpError::InvalidRequest)
        })
    }
    fn bind_attempt(
        &self,
        client: UarClient,
        p: &Principal,
        profile: &str,
        op: &ExternalOperation,
    ) -> Result<UarClient> {
        let admitted = op
            .correlations
            .iter()
            .find(|c| c.kind == CorrelationKind::Attempt)
            .ok_or(Error::Conflict)?;
        let member = admitted.member_id.clone().ok_or(Error::Conflict)?;
        let run = admitted.run_id.clone().ok_or(Error::Conflict)?;
        if self.grant(p, profile, op.kind)?.uar_member_id.as_ref() != Some(&member) {
            return Err(Error::Conflict);
        }
        Ok(client.with_attempt_identity(member, run))
    }
    fn current_binding(&self, p: &Principal, profile: &str, op: &ExternalOperation) -> Result<()> {
        let current = self.binding(p, profile, op.kind)?;
        // Earlier versions recorded a team for uploads. It has no effect on documents.
        let earlier_upload =
            op.kind == ExternalKind::UarUpload && op.binding.same_knowledge_scope(&current);
        if current != op.binding && !earlier_upload {
            return Err(Error::Conflict);
        }
        Ok(())
    }
    pub fn admit(
        &self,
        p: &Principal,
        profile: &str,
        request: &ExternalRequest,
    ) -> Result<ExternalOperation> {
        let binding = self.binding(p, profile, request.kind)?;
        self.store.admit_external(p, profile, request, &binding)
    }
    /// Explicit execution advances an admitted operation. Restart never calls this write path.
    pub async fn execute(
        &self,
        p: &Principal,
        profile: &str,
        id: &str,
    ) -> Result<ExternalOperation> {
        let work = self.store.external_work(p, profile, id)?;
        self.current_binding(p, profile, &work.operation)?;
        match work.operation.kind {
            ExternalKind::UarUpload => self.upload(p, profile, work).await,
            ExternalKind::MemoryProject => self.project(p, profile, work).await,
            ExternalKind::UarGenerate => self.generate(p, profile, work).await,
            ExternalKind::EdgequakeUpload => self.edgequake_upload(p, profile, work).await,
        }
    }
    fn prepare<F>(
        &self,
        p: &Principal,
        profile: &str,
        id: &str,
        spec: CommandSpec,
        build: F,
    ) -> Result<ExternalCommandWork>
    where
        F: FnOnce(&str) -> Result<Vec<u8>>,
    {
        let c = self
            .store
            .prepare_external_command(p, profile, id, &spec, build)?;
        self.store.claim_external_command(p, profile, id, &c.id)
    }
    fn observe(
        &self,
        p: &Principal,
        profile: &str,
        work: &ExternalCommandWork,
        status: ObservationStatus,
        correlations: Vec<RemoteCorrelation>,
        result: Option<GeneratedOutput>,
    ) -> Result<ExternalOperation> {
        self.store.observe_external(
            p,
            profile,
            &work.operation.id,
            &work.command.id,
            &ExternalObservation {
                binding: work.operation.binding.clone(),
                status,
                correlations,
                result,
            },
        )
    }
    fn failure(
        &self,
        p: &Principal,
        profile: &str,
        work: &ExternalCommandWork,
        error: HttpError,
    ) -> Result<ExternalOperation> {
        self.observe(
            p,
            profile,
            work,
            if error.uncertain() {
                ObservationStatus::Uncertain
            } else {
                ObservationStatus::Failed
            },
            vec![],
            None,
        )
    }
    async fn upload(
        &self,
        p: &Principal,
        profile: &str,
        work: ExternalWork,
    ) -> Result<ExternalOperation> {
        let client = self
            .uar(p, profile, ExternalKind::UarUpload)?
            .with_dispatch_check(self.dispatch_check(p, profile, &work.operation.id));
        for projection in work.projections {
            let id = projection.source.evidence_id;
            let latest = self.store.get_external(p, profile, &work.operation.id)?;
            if latest
                .correlations
                .iter()
                .any(|c| c.kind == CorrelationKind::Document && c.evidence_id.as_ref() == Some(&id))
            {
                continue;
            }
            let command = self.prepare(
                p,
                profile,
                &work.operation.id,
                CommandSpec {
                    key: format!("upload:{id}"),
                    action: ExternalAction::Upload,
                    evidence_id: Some(id.clone()),
                    expected_revision: None,
                },
                move |_| Ok(projection.text.into_bytes()),
            )?;
            match client.upload(&format!("{id}.txt"), &command.body).await {
                Ok(document) => {
                    self.observe(
                        p,
                        profile,
                        &command,
                        ObservationStatus::Pending,
                        vec![correlation(
                            CorrelationKind::Document,
                            document.id,
                            Some(id),
                            None,
                        )],
                        None,
                    )?;
                }
                Err(error) => return self.failure(p, profile, &command, error),
            }
        }
        self.reconcile(p, profile, &work.operation.id).await
    }
    async fn project(
        &self,
        p: &Principal,
        profile: &str,
        work: ExternalWork,
    ) -> Result<ExternalOperation> {
        let client = self
            .memory(p, profile)?
            .with_dispatch_check(self.dispatch_check(p, profile, &work.operation.id));
        let count = work.projections.len();
        for (index, projection) in work.projections.into_iter().enumerate() {
            let evidence = projection.source.evidence_id;
            let name = format!("adt-{}-{}", work.operation.id, evidence);
            let latest = self.store.get_external(p, profile, &work.operation.id)?;
            if latest.correlations.iter().any(|c| {
                c.kind == CorrelationKind::Entity && c.evidence_id.as_ref() == Some(&evidence)
            }) {
                continue;
            }
            let input = MemoryEntityInput {
                name: name.clone(),
                entity_type: "authorized_author_evidence".into(),
                observations: vec![projection.text],
            };
            let command = self.prepare(
                p,
                profile,
                &work.operation.id,
                CommandSpec {
                    key: format!("project:{evidence}"),
                    action: ExternalAction::Project,
                    evidence_id: Some(evidence.clone()),
                    expected_revision: None,
                },
                move |_| encode(&serde_json::to_value(input).map_err(|_| Error::Storage)?),
            )?;
            let input: MemoryEntityInput =
                serde_json::from_slice(&command.body).map_err(|_| Error::Storage)?;
            match client.create_entity(&input).await {
                Ok(entity) => {
                    self.observe(
                        p,
                        profile,
                        &command,
                        if index + 1 == count {
                            ObservationStatus::Completed
                        } else {
                            ObservationStatus::Pending
                        },
                        vec![correlation(
                            CorrelationKind::Entity,
                            entity.name,
                            Some(evidence),
                            None,
                        )],
                        None,
                    )?;
                }
                Err(error) => {
                    return self.observe(
                        p,
                        profile,
                        &command,
                        if error.uncertain() {
                            ObservationStatus::Uncertain
                        } else {
                            ObservationStatus::Failed
                        },
                        vec![correlation(
                            CorrelationKind::Entity,
                            name,
                            Some(evidence),
                            None,
                        )],
                        None,
                    );
                }
            }
        }
        self.store.get_external(p, profile, &work.operation.id)
    }
    async fn generate(
        &self,
        p: &Principal,
        profile: &str,
        mut work: ExternalWork,
    ) -> Result<ExternalOperation> {
        let client = self
            .uar(p, profile, ExternalKind::UarGenerate)?
            .with_dispatch_check(self.dispatch_check(p, profile, &work.operation.id));
        let grant = self.grant(p, profile, ExternalKind::UarGenerate)?.clone();
        if !work
            .operation
            .correlations
            .iter()
            .any(|c| c.kind == CorrelationKind::Task)
        {
            let instruction = work
                .instruction
                .clone()
                .ok_or(Error::Validation("Generation requires an instruction"))?;
            // Search needs no team, so check for one before sending the instruction.
            client.verify().await.map_err(remote_error)?;
            let search = self.prepare(
                p,
                profile,
                &work.operation.id,
                CommandSpec {
                    key: "search".into(),
                    action: ExternalAction::Search,
                    evidence_id: None,
                    expected_revision: None,
                },
                |_| encode(&json!({"query":instruction,"limit":64,"min_score":0.0})),
            )?;
            let results = match client.search(&instruction, 64, 0.0).await {
                Ok(r) => r,
                Err(e) => return self.failure(p, profile, &search, e),
            };
            let uploads = self.store.list_external(p, profile)?;
            let mut mapped = BTreeMap::new();
            for upload in uploads.iter().filter(|u| {
                u.kind == ExternalKind::UarUpload
                    && u.status == ExternalStatus::Completed
                    && u.source_version == work.operation.source_version
                    && u.binding.same_knowledge_scope(&work.operation.binding)
            }) {
                for c in &upload.correlations {
                    if c.kind == CorrelationKind::Document
                        && let Some(e) = &c.evidence_id
                    {
                        mapped.insert(c.remote_id.clone(), e.clone());
                    }
                }
            }
            let mut contexts = Vec::new();
            for result in results {
                let Some(document) = result.document_id.or_else(|| {
                    result
                        .metadata
                        .get("document_id")
                        .and_then(Value::as_str)
                        .map(str::to_owned)
                }) else {
                    continue;
                };
                let Some(evidence) = mapped.get(&document) else {
                    continue;
                };
                if result.content.is_empty()
                    || !work.projections.iter().any(|p| {
                        p.source.evidence_id == *evidence && p.text.contains(&result.content)
                    })
                {
                    continue;
                }
                contexts.push(RetrievedContext {
                    evidence_id: evidence.clone(),
                    document_id: document,
                    text: result.content,
                });
            }
            self.store
                .cache_external_context(p, profile, &work.operation.id, contexts)?;
            self.observe(
                p,
                profile,
                &search,
                ObservationStatus::Pending,
                vec![],
                None,
            )?;
            work = self.store.external_work(p, profile, &work.operation.id)?;
            let team = client.team().await.map_err(remote_error)?;
            if !team.members.iter().any(|m| {
                Some(&m.id) == grant.uar_member_id.as_ref()
                    && Some(&m.role) == grant.uar_role.as_ref()
            }) {
                return Err(Error::Validation(
                    "Configured generation member/role does not match the team",
                ));
            }
            let task_id = format!("adt-{}", work.operation.id);
            let task = UarCreateTask {
                command_id: String::new(),
                task_id: task_id.clone(),
                expected_team_revision: team.revision,
                title: "Authorized profile generation".into(),
                role: grant.uar_role.clone().ok_or(Error::Forbidden)?,
                input: json!({"instruction":work.instruction,"context":work.context,"profile_version":work.operation.source_version}),
                output_contract: output_contract(),
                depends_on: vec![],
            };
            let command = self.prepare(
                p,
                profile,
                &work.operation.id,
                CommandSpec {
                    key: "create_task".into(),
                    action: ExternalAction::CreateTask,
                    evidence_id: None,
                    expected_revision: Some(team.revision),
                },
                move |id| {
                    let mut task = task;
                    task.command_id = id.into();
                    encode(&task)
                },
            )?;
            match client.create_task(&command.body).await {
                Ok(team) => {
                    let task = team
                        .tasks
                        .iter()
                        .find(|t| t.id == task_id)
                        .ok_or(Error::Conflict)?;
                    self.observe(
                        p,
                        profile,
                        &command,
                        ObservationStatus::Pending,
                        vec![
                            correlation(
                                CorrelationKind::Team,
                                team.id.clone(),
                                None,
                                Some(team.revision),
                            ),
                            correlation(
                                CorrelationKind::Task,
                                task_id.clone(),
                                None,
                                Some(task.revision),
                            ),
                        ],
                        None,
                    )?;
                }
                Err(error) => {
                    return self.observe(
                        p,
                        profile,
                        &command,
                        if error.uncertain() {
                            ObservationStatus::Uncertain
                        } else {
                            ObservationStatus::Failed
                        },
                        vec![
                            correlation(
                                CorrelationKind::Team,
                                team.id.clone(),
                                None,
                                Some(team.revision),
                            ),
                            correlation(CorrelationKind::Task, task_id, None, None),
                        ],
                        None,
                    );
                }
            }
        }
        let op = self.store.get_external(p, profile, &work.operation.id)?;
        if !op
            .correlations
            .iter()
            .any(|c| c.kind == CorrelationKind::Attempt)
        {
            let task_id = remote_id(&op, CorrelationKind::Task)?;
            let team = client.team().await.map_err(remote_error)?;
            let task = client.task(&task_id).await.map_err(remote_error)?;
            let body = UarAdmitTask {
                command_id: String::new(),
                expected_team_revision: team.revision,
                expected_task_revision: task.revision,
                member_id: grant.uar_member_id.ok_or(Error::Forbidden)?,
                reservation: grant.reservation.ok_or(Error::Forbidden)?,
                context_artifact_ids: vec![],
            };
            let command = self.prepare(
                p,
                profile,
                &op.id,
                CommandSpec {
                    key: "admit_task".into(),
                    action: ExternalAction::AdmitTask,
                    evidence_id: None,
                    expected_revision: Some(team.revision),
                },
                move |id| {
                    let mut body = body;
                    body.command_id = id.into();
                    encode(&body)
                },
            )?;
            match client.admit_task(&task_id, &command.body).await {
                Ok(attempt) => {
                    let correlations = vec![attempt_correlation(&attempt)];
                    let current = self.store.external_work(p, profile, &op.id).ok();
                    let (status, result) = current
                        .as_ref()
                        .map(|w| validate_output(&attempt, &w.context))
                        .unwrap_or((ObservationStatus::Pending, None));
                    return self.observe(p, profile, &command, status, correlations, result);
                }
                Err(error) => return self.failure(p, profile, &command, error),
            }
        }
        self.reconcile(p, profile, &op.id).await
    }
    /// Reconciliation is read-only, including after process restart; it never admits or reposts work.
    pub async fn reconcile(
        &self,
        p: &Principal,
        profile: &str,
        id: &str,
    ) -> Result<ExternalOperation> {
        let op = self.store.get_external(p, profile, id)?;
        self.current_binding(p, profile, &op)?;
        match op.kind {
            ExternalKind::EdgequakeUpload => self.edgequake_reconcile(p, profile, op).await,
            ExternalKind::UarUpload => {
                let client = self.uar(p, profile, op.kind)?;
                let documents: Vec<_> = op
                    .correlations
                    .iter()
                    .filter(|c| c.kind == CorrelationKind::Document)
                    .cloned()
                    .collect();
                if documents.is_empty() {
                    return Ok(op);
                }
                let mut indexed = 0;
                for c in &documents {
                    let command = self.prepare(
                        p,
                        profile,
                        id,
                        CommandSpec {
                            key: format!("poll:{}:{}", c.remote_id, uuid::Uuid::new_v4()),
                            action: ExternalAction::Poll,
                            evidence_id: None,
                            expected_revision: None,
                        },
                        |_| Ok(vec![]),
                    )?;
                    match client.ingestion(&c.remote_id).await {
                        Ok(receipt) => {
                            let status = if receipt.state == "failed" {
                                ObservationStatus::Failed
                            } else {
                                ObservationStatus::Pending
                            };
                            self.observe(p, profile, &command, status, vec![c.clone()], None)?;
                            if receipt.state == "indexed" {
                                indexed += 1;
                            }
                            if let Some(original) = op.commands.iter().find(|cmd| {
                                cmd.spec.action == ExternalAction::Upload
                                    && cmd.spec.evidence_id == c.evidence_id
                                    && cmd.status == ExternalCommandStatus::Uncertain
                            }) {
                                self.store.observe_external(
                                    p,
                                    profile,
                                    id,
                                    &original.id,
                                    &ExternalObservation {
                                        binding: op.binding.clone(),
                                        status,
                                        correlations: vec![c.clone()],
                                        result: None,
                                    },
                                )?;
                            }
                            if receipt.state == "failed" {
                                return self.store.get_external(p, profile, id);
                            }
                        }
                        Err(e) => return self.failure(p, profile, &command, e),
                    }
                }
                if indexed == op.sources.len() {
                    let command = self.prepare(
                        p,
                        profile,
                        id,
                        CommandSpec {
                            key: format!("indexed:{}", uuid::Uuid::new_v4()),
                            action: ExternalAction::Poll,
                            evidence_id: None,
                            expected_revision: None,
                        },
                        |_| Ok(vec![]),
                    )?;
                    self.observe(
                        p,
                        profile,
                        &command,
                        ObservationStatus::Completed,
                        documents,
                        None,
                    )
                } else {
                    self.store.get_external(p, profile, id)
                }
            }
            ExternalKind::UarGenerate => {
                let client = self.uar(p, profile, op.kind)?;
                let Ok(attempt_id) = remote_id(&op, CorrelationKind::Attempt) else {
                    if let Ok(task_id) = remote_id(&op, CorrelationKind::Task) {
                        let command = self.prepare(
                            p,
                            profile,
                            id,
                            CommandSpec {
                                key: format!("task_read:{}", uuid::Uuid::new_v4()),
                                action: ExternalAction::Poll,
                                evidence_id: None,
                                expected_revision: None,
                            },
                            |_| Ok(vec![]),
                        )?;
                        match client.task(&task_id).await {
                            Ok(task) => {
                                let correlations = vec![correlation(
                                    CorrelationKind::Task,
                                    task_id,
                                    None,
                                    Some(task.revision),
                                )];
                                if let Some(original) = op.commands.iter().find(|c| {
                                    c.spec.action == ExternalAction::CreateTask
                                        && c.status == ExternalCommandStatus::Uncertain
                                }) {
                                    self.store.observe_external(
                                        p,
                                        profile,
                                        id,
                                        &original.id,
                                        &ExternalObservation {
                                            binding: op.binding.clone(),
                                            status: ObservationStatus::Pending,
                                            correlations: correlations.clone(),
                                            result: None,
                                        },
                                    )?;
                                }
                                return self.observe(
                                    p,
                                    profile,
                                    &command,
                                    ObservationStatus::Pending,
                                    correlations,
                                    None,
                                );
                            }
                            Err(e) => return self.failure(p, profile, &command, e),
                        }
                    }
                    return Ok(op);
                };
                let client = self.bind_attempt(client, p, profile, &op)?;
                let task_id = remote_id(&op, CorrelationKind::Task)?;
                let command = self.prepare(
                    p,
                    profile,
                    id,
                    CommandSpec {
                        key: format!("poll:{}", uuid::Uuid::new_v4()),
                        action: ExternalAction::Poll,
                        evidence_id: None,
                        expected_revision: None,
                    },
                    |_| Ok(vec![]),
                )?;
                match client.attempt(&task_id, &attempt_id).await {
                    Ok(attempt) => {
                        if op.cleanup_requested {
                            let mut correlations = vec![attempt_correlation(&attempt)];
                            let status = if attempt.status == "cancelled" {
                                correlations.push(correlation(
                                    CorrelationKind::Task,
                                    task_id.clone(),
                                    None,
                                    None,
                                ));
                                ObservationStatus::Cancelled
                            } else {
                                ObservationStatus::Pending
                            };
                            return self.observe(p, profile, &command, status, correlations, None);
                        }
                        let current = self.store.external_work(p, profile, id).ok();
                        let (status, result) = current
                            .as_ref()
                            .map(|w| validate_output(&attempt, &w.context))
                            .unwrap_or((ObservationStatus::Pending, None));
                        self.observe(
                            p,
                            profile,
                            &command,
                            status,
                            vec![attempt_correlation(&attempt)],
                            result,
                        )
                    }
                    Err(e) => self.failure(p, profile, &command, e),
                }
            }
            ExternalKind::MemoryProject => {
                let client = self.memory(p, profile)?;
                let Ok(work) = self.store.external_work(p, profile, id) else {
                    return Ok(op);
                };
                let mut found = 0;
                let total = work.projections.len();
                for projection in work.projections {
                    let evidence = projection.source.evidence_id;
                    let name = format!("adt-{id}-{evidence}");
                    let input = MemoryEntityInput {
                        name,
                        entity_type: "authorized_author_evidence".into(),
                        observations: vec![projection.text],
                    };
                    let command = self.prepare(
                        p,
                        profile,
                        id,
                        CommandSpec {
                            key: format!("read:{}", uuid::Uuid::new_v4()),
                            action: ExternalAction::Read,
                            evidence_id: None,
                            expected_revision: None,
                        },
                        |_| Ok(vec![]),
                    )?;
                    match client.reconcile_entity(&input).await {
                        Ok(Some(entity)) => {
                            found += 1;
                            let correlation = correlation(
                                CorrelationKind::Entity,
                                entity.name,
                                Some(evidence.clone()),
                                None,
                            );
                            if let Some(original) = op.commands.iter().find(|c| {
                                c.spec.action == ExternalAction::Project
                                    && c.spec.evidence_id.as_ref() == Some(&evidence)
                                    && c.status == ExternalCommandStatus::Uncertain
                            }) {
                                self.store.observe_external(
                                    p,
                                    profile,
                                    id,
                                    &original.id,
                                    &ExternalObservation {
                                        binding: op.binding.clone(),
                                        status: ObservationStatus::Pending,
                                        correlations: vec![correlation.clone()],
                                        result: None,
                                    },
                                )?;
                            }
                            self.observe(
                                p,
                                profile,
                                &command,
                                if found == total {
                                    ObservationStatus::Completed
                                } else {
                                    ObservationStatus::Pending
                                },
                                vec![correlation],
                                None,
                            )?;
                        }
                        Ok(None) => {
                            self.observe(
                                p,
                                profile,
                                &command,
                                ObservationStatus::Uncertain,
                                vec![],
                                None,
                            )?;
                        }
                        Err(e) => return self.failure(p, profile, &command, e),
                    }
                }
                self.store.get_external(p, profile, id)
            }
        }
    }
    pub async fn cleanup(
        &self,
        p: &Principal,
        profile: &str,
        id: &str,
    ) -> Result<ExternalOperation> {
        let before = self.store.get_external(p, profile, id)?;
        self.current_binding(p, profile, &before)?;
        let op = self.store.request_external_cleanup(p, profile, id)?;
        if op.cleanup_confirmed {
            return Ok(op);
        }
        match op.kind {
            ExternalKind::EdgequakeUpload => {
                return self.edgequake_cleanup(p, profile, op).await;
            }
            ExternalKind::UarUpload => {
                let client = self.uar(p, profile, op.kind)?;
                for c in op
                    .correlations
                    .iter()
                    .filter(|c| c.kind == CorrelationKind::Document)
                {
                    if op
                        .cleanup_receipts
                        .iter()
                        .any(|r| r.kind == c.kind && r.remote_id == c.remote_id)
                    {
                        continue;
                    }
                    let command = self.prepare(
                        p,
                        profile,
                        id,
                        CommandSpec {
                            key: format!("delete:{}:{}", c.remote_id, uuid::Uuid::new_v4()),
                            action: ExternalAction::Delete,
                            evidence_id: None,
                            expected_revision: None,
                        },
                        |_| Ok(vec![]),
                    )?;
                    match client.delete_document(&c.remote_id).await {
                        Ok(()) => {
                            self.observe(
                                p,
                                profile,
                                &command,
                                ObservationStatus::Deleted,
                                vec![c.clone()],
                                None,
                            )?;
                        }
                        Err(e) => return self.failure(p, profile, &command, e),
                    }
                }
            }
            ExternalKind::UarGenerate => {
                let client = self.uar(p, profile, op.kind)?;
                if let (Ok(task_id), Ok(attempt_id)) = (
                    remote_id(&op, CorrelationKind::Task),
                    remote_id(&op, CorrelationKind::Attempt),
                ) {
                    let client = self.bind_attempt(client, p, profile, &op)?;
                    let team = client.team().await.map_err(remote_error)?;
                    let command = self.prepare(
                        p,
                        profile,
                        id,
                        CommandSpec {
                            key: format!("cancel:{}", uuid::Uuid::new_v4()),
                            action: ExternalAction::Cancel,
                            evidence_id: None,
                            expected_revision: Some(team.revision),
                        },
                        |id| {
                            encode(&UarControl {
                                command_id: id.into(),
                                expected_team_revision: team.revision,
                                reason: "Evidence authorization revoked".into(),
                            })
                        },
                    )?;
                    match client
                        .cancel_attempt(&task_id, &attempt_id, &command.body)
                        .await
                    {
                        Ok(receipt) => {
                            let status = if receipt.status == "cancelled" {
                                ObservationStatus::Cancelled
                            } else {
                                ObservationStatus::Pending
                            };
                            self.observe(
                                p,
                                profile,
                                &command,
                                status,
                                vec![
                                    attempt_correlation(&receipt),
                                    correlation(CorrelationKind::Task, task_id, None, None),
                                ],
                                None,
                            )?;
                        }
                        Err(e) => return self.failure(p, profile, &command, e),
                    }
                }
            }
            ExternalKind::MemoryProject => {
                let client = self.memory(p, profile)?;
                let mapped = op
                    .correlations
                    .iter()
                    .filter(|c| c.kind == CorrelationKind::Entity)
                    .map(|c| c.remote_id.clone())
                    .collect();
                for c in op
                    .correlations
                    .iter()
                    .filter(|c| c.kind == CorrelationKind::Entity)
                {
                    if op
                        .cleanup_receipts
                        .iter()
                        .any(|r| r.kind == c.kind && r.remote_id == c.remote_id)
                    {
                        continue;
                    }
                    let command = self.prepare(
                        p,
                        profile,
                        id,
                        CommandSpec {
                            key: format!("delete:{}:{}", c.remote_id, uuid::Uuid::new_v4()),
                            action: ExternalAction::Delete,
                            evidence_id: None,
                            expected_revision: None,
                        },
                        |_| Ok(vec![]),
                    )?;
                    match client.delete_entity(&c.remote_id, &mapped).await {
                        Ok(receipt) if receipt.entity_and_relations_deleted => {
                            self.observe(
                                p,
                                profile,
                                &command,
                                ObservationStatus::Deleted,
                                vec![c.clone()],
                                None,
                            )?;
                        }
                        Ok(_) => {
                            self.observe(
                                p,
                                profile,
                                &command,
                                ObservationStatus::Uncertain,
                                vec![],
                                None,
                            )?;
                        }
                        Err(e) => return self.failure(p, profile, &command, e),
                    }
                }
            }
        }
        self.store.get_external(p, profile, id)
    }
    pub async fn graph(&self, p: &Principal, profile: &str, id: &str) -> Result<MemoryGraph> {
        let work = self.store.external_work(p, profile, id)?;
        self.current_binding(p, profile, &work.operation)?;
        if work.operation.kind != ExternalKind::MemoryProject
            || work.operation.status != ExternalStatus::Completed
        {
            return Err(Error::Conflict);
        }
        let mapped: BTreeSet<_> = work
            .operation
            .correlations
            .iter()
            .filter(|c| c.kind == CorrelationKind::Entity)
            .map(|c| c.remote_id.clone())
            .collect();
        let name = mapped.iter().next().ok_or(Error::NotFound)?;
        let client = self.memory(p, profile)?;
        let graph = client
            .neighborhood(name, &mapped, 2, 100)
            .await
            .map_err(remote_error)?;
        if graph.entities.iter().any(|entity| {
            !work.projections.iter().any(|projection| {
                entity.name == format!("adt-{id}-{}", projection.source.evidence_id)
                    && entity.entity_type == "authorized_author_evidence"
                    && entity.observations == vec![projection.text.clone()]
            })
        }) {
            return Err(Error::Validation(
                "Remote graph entity differs from the current authorized projection",
            ));
        }
        // The response is released only while its source version is still current.
        self.store.external_work(p, profile, id)?;
        Ok(graph)
    }
}
fn remote_error(_: HttpError) -> Error {
    Error::Validation(
        "Remote identity, capability, credential or response contract was not verified",
    )
}
fn encode<T: Serialize>(value: &T) -> Result<Vec<u8>> {
    serde_json::to_vec(value).map_err(|_| Error::Storage)
}
fn correlation(
    kind: CorrelationKind,
    remote_id: String,
    evidence_id: Option<String>,
    revision: Option<u64>,
) -> RemoteCorrelation {
    RemoteCorrelation {
        kind,
        remote_id,
        evidence_id,
        revision,
        member_id: None,
        run_id: None,
        accounting_state: None,
    }
}
fn attempt_correlation(attempt: &UarAttempt) -> RemoteCorrelation {
    RemoteCorrelation {
        kind: CorrelationKind::Attempt,
        remote_id: attempt.id.clone(),
        evidence_id: None,
        revision: None,
        member_id: Some(attempt.member_id.clone()),
        run_id: Some(attempt.run_id.clone()),
        accounting_state: Some(
            match attempt.accounting_state.as_str() {
                "settled" => "settled",
                "reserved-unknown" => "reserved-unknown",
                _ => "unknown",
            }
            .into(),
        ),
    }
}
fn remote_id(op: &ExternalOperation, kind: CorrelationKind) -> Result<String> {
    op.correlations
        .iter()
        .find(|c| c.kind == kind)
        .map(|c| c.remote_id.clone())
        .ok_or(Error::NotFound)
}
fn output_contract() -> Value {
    json!({"type":"object","properties":{"text":{"type":"string","minLength":1},"evidence_ids":{"type":"array","items":{"type":"string"},"minItems":1},"document_ids":{"type":"array","items":{"type":"string"},"minItems":1},"provider":{"type":["string","null"]},"model":{"type":["string","null"]}},"required":["text","evidence_ids","document_ids"],"additionalProperties":false})
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Output {
    text: String,
    evidence_ids: Vec<String>,
    document_ids: Vec<String>,
    #[serde(rename = "provider")]
    _provider: Option<String>,
    #[serde(rename = "model")]
    _model: Option<String>,
}
fn validate_output(
    attempt: &UarAttempt,
    context: &[RetrievedContext],
) -> (ObservationStatus, Option<GeneratedOutput>) {
    if let Some(value) = attempt.confirmed_output() {
        let Ok(output) = serde_json::from_value::<Output>(value.clone()) else {
            return (ObservationStatus::Failed, None);
        };
        if output.text.trim().is_empty()
            || output.text.len() > 2 * 1024 * 1024
            || output.evidence_ids.is_empty()
            || output.document_ids.is_empty()
            || output
                .evidence_ids
                .iter()
                .any(|id| !context.iter().any(|c| &c.evidence_id == id))
            || output
                .document_ids
                .iter()
                .any(|id| !context.iter().any(|c| &c.document_id == id))
        {
            return (ObservationStatus::Failed, None);
        }
        return (
            ObservationStatus::Completed,
            Some(GeneratedOutput {
                text: output.text,
                provider: None,
                model: None,
            }),
        );
    }
    (
        match attempt.status.as_str() {
            "uncertain" => ObservationStatus::Uncertain,
            "failed" | "succeeded" => ObservationStatus::Failed,
            "cancelled" => ObservationStatus::Failed,
            _ => ObservationStatus::Pending,
        },
        None,
    )
}
