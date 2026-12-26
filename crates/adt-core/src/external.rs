//! Durable external-operation application contracts. No network clients or credentials.
use crate::store::{State, authorize, now};
use crate::{Authorship, Error, EvidenceSplit, Principal, Result, Store};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ExternalKind {
    UarUpload,
    UarGenerate,
    MemoryProject,
    EdgequakeUpload,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ExternalRequest {
    pub kind: ExternalKind,
    pub evidence_ids: Vec<String>,
    pub expected_version: Option<u64>,
    pub instruction: Option<String>,
}

/// Non-secret destination identity supplied by trusted host configuration, never client JSON.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct HostBinding {
    pub binding_id: String,
    pub endpoint_id: String,
    pub owner_id: Option<String>,
    pub workspace_id: Option<String>,
    pub knowledge_base_id: Option<String>,
    pub team_id: Option<String>,
    pub namespace: Option<String>,
    pub database: Option<String>,
}

impl HostBinding {
    /// True when both bindings reach the same knowledge base. Uploads record no
    /// team, so the team is not part of this comparison.
    pub fn same_knowledge_scope(&self, other: &Self) -> bool {
        self.endpoint_id == other.endpoint_id
            && self.owner_id == other.owner_id
            && self.workspace_id == other.workspace_id
            && self.knowledge_base_id == other.knowledge_base_id
    }

    /// The workspace that is itself the store: no knowledge base divides it further.
    fn workspace_store(&self) -> Option<&str> {
        self.workspace_id
            .as_deref()
            .filter(|_| self.knowledge_base_id.is_none())
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ExternalStatus {
    Admitted,
    Dispatching,
    Pending,
    Completed,
    Failed,
    Uncertain,
    Invalidated,
    Cancelled,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ExternalAction {
    Upload,
    Search,
    CreateTask,
    AdmitTask,
    Poll,
    Cancel,
    Delete,
    VersionProbe,
    Project,
    Read,
}

impl ExternalAction {
    fn reconciliation(self) -> bool {
        matches!(
            self,
            Self::Poll | Self::Read | Self::Cancel | Self::Delete | Self::VersionProbe
        )
    }
    fn write(self) -> bool {
        matches!(
            self,
            Self::Upload | Self::CreateTask | Self::AdmitTask | Self::Project
        )
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ExternalCommandStatus {
    Prepared,
    Dispatching,
    Observed,
    Uncertain,
    Invalidated,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CommandSpec {
    pub key: String,
    pub action: ExternalAction,
    pub evidence_id: Option<String>,
    pub expected_revision: Option<u64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ExternalCommand {
    pub id: String,
    pub spec: CommandSpec,
    pub body_sha256: String,
    pub status: ExternalCommandStatus,
    pub prepared_at: String,
    #[serde(default)]
    pub last_observation: Option<ObservationStatus>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum CorrelationKind {
    Document,
    Team,
    Task,
    Attempt,
    Entity,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RemoteCorrelation {
    pub kind: CorrelationKind,
    pub remote_id: String,
    pub evidence_id: Option<String>,
    pub revision: Option<u64>,
    #[serde(default)]
    pub member_id: Option<String>,
    #[serde(default)]
    pub run_id: Option<String>,
    #[serde(default)]
    pub accounting_state: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CleanupReceipt {
    pub kind: CorrelationKind,
    pub remote_id: String,
    pub status: ObservationStatus,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectionSpan {
    pub source_start_byte: usize,
    pub source_end_byte: usize,
    pub projected_start_byte: usize,
    pub projected_end_byte: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectedSource {
    pub evidence_id: String,
    pub source_sha256: String,
    pub projected_sha256: String,
    pub spans: Vec<ProjectionSpan>,
}

/// Internal source-bearing handoff; intentionally does not implement Serialize or Debug.
pub struct SourceProjection {
    pub source: ProjectedSource,
    pub text: String,
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RetrievedContext {
    pub evidence_id: String,
    pub document_id: String,
    pub text: String,
}

/// Safe response and event data: no instruction, source, context, result or request bytes.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ExternalOperation {
    pub id: String,
    pub tenant_id: String,
    pub profile_id: String,
    pub kind: ExternalKind,
    pub source_version: u64,
    pub binding: HostBinding,
    pub sources: Vec<ProjectedSource>,
    pub instruction_sha256: Option<String>,
    pub result_sha256: Option<String>,
    pub status: ExternalStatus,
    pub commands: Vec<ExternalCommand>,
    pub correlations: Vec<RemoteCorrelation>,
    pub cleanup_receipts: Vec<CleanupReceipt>,
    pub cleanup_requested: bool,
    pub cleanup_confirmed: bool,
    /// When the operator stated that an EdgeQuake workspace no longer holds this text.
    /// It allows the text to be sent again. It is not a deletion receipt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operator_confirmed_absent_at: Option<String>,
    pub remote_history_retained: bool,
    pub created_at: String,
    pub updated_at: String,
    pub last_sequence: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ExternalEvent {
    pub sequence: u64,
    pub at: String,
    pub status: ExternalStatus,
    pub code: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ExternalEvents {
    pub events: Vec<ExternalEvent>,
    pub next_sequence: u64,
}

/// Host-only current source work. Never return or log this object through MCP.
pub struct ExternalWork {
    pub operation: ExternalOperation,
    pub projections: Vec<SourceProjection>,
    pub instruction: Option<String>,
    pub context: Vec<RetrievedContext>,
}

/// One durably claimed command. Calling claim twice does not return the body twice.
pub struct ExternalCommandWork {
    pub operation: ExternalOperation,
    pub command: ExternalCommand,
    pub body: Vec<u8>,
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GeneratedOutput {
    pub text: String,
    pub provider: Option<String>,
    pub model: Option<String>,
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GeneratedResult {
    pub operation_id: String,
    pub profile_version: u64,
    pub authorship: Authorship,
    pub text: String,
    pub provider: Option<String>,
    pub model: Option<String>,
    pub created_at: String,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ObservationStatus {
    Pending,
    Completed,
    Failed,
    Uncertain,
    Deleted,
    Cancelled,
}

/// Trusted adapter receipt. Source-bearing values are kept only if the corpus is current.
pub struct ExternalObservation {
    pub binding: HostBinding,
    pub status: ObservationStatus,
    pub correlations: Vec<RemoteCorrelation>,
    pub result: Option<GeneratedOutput>,
}

#[derive(Clone, Serialize, Deserialize)]
struct StoredProjection {
    source: ProjectedSource,
    text: String,
}

#[derive(Clone, Serialize, Deserialize)]
struct PrivatePayload {
    projections: Vec<StoredProjection>,
    instruction: Option<String>,
    context: Vec<RetrievedContext>,
    command_bodies: BTreeMap<String, Vec<u8>>,
    result: Option<GeneratedResult>,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct ExternalRecord {
    metadata: ExternalOperation,
    payload: Option<PrivatePayload>,
    // Only validated metadata-valued read/cancel/delete bodies may survive revocation.
    reconciliation_bodies: BTreeMap<String, Vec<u8>>,
    events: Vec<ExternalEvent>,
}

const MAX_COMMAND_BYTES: usize = 4 * 1024 * 1024;

impl Store {
    pub fn admit_external(
        &self,
        principal: &Principal,
        profile_id: &str,
        request: &ExternalRequest,
        binding: &HostBinding,
    ) -> Result<ExternalOperation> {
        validate_binding(binding, request.kind)?;
        if request.kind == ExternalKind::UarGenerate {
            bounded(
                request.instruction.as_deref().unwrap_or_default(),
                32_768,
                "Generation instruction is required and bounded",
            )?;
        } else if request.instruction.is_some() {
            return Err(Error::Validation("Only generation accepts an instruction"));
        }
        self.transact(|state| {
            let profile = authorize(state, principal, profile_id)?;
            let version = profile.version;
            if request
                .expected_version
                .is_some_and(|value| value != version)
            {
                return Err(Error::Conflict);
            }
            validate_binding_isolation(state, profile_id, binding)?;
            let projections = project_sources(state, principal, profile_id, request)?;
            if request.kind == ExternalKind::EdgequakeUpload
                && projections
                    .iter()
                    .any(|p| text_may_be_stored(state, binding, "", &p.source.projected_sha256))
            {
                return Err(Error::Conflict);
            }
            let timestamp = now();
            let metadata = ExternalOperation {
                id: Uuid::new_v4().to_string(),
                tenant_id: principal.tenant_id.clone(),
                profile_id: profile_id.into(),
                kind: request.kind,
                source_version: version,
                binding: binding.clone(),
                sources: projections.iter().map(|p| p.source.clone()).collect(),
                instruction_sha256: request
                    .instruction
                    .as_ref()
                    .map(|value| digest(value.as_bytes())),
                result_sha256: None,
                status: ExternalStatus::Admitted,
                commands: Vec::new(),
                correlations: Vec::new(),
                cleanup_receipts: Vec::new(),
                cleanup_requested: false,
                cleanup_confirmed: false,
                operator_confirmed_absent_at: None,
                remote_history_retained: false,
                created_at: timestamp.clone(),
                updated_at: timestamp.clone(),
                last_sequence: 1,
            };
            let record = ExternalRecord {
                metadata: metadata.clone(),
                payload: Some(PrivatePayload {
                    projections,
                    instruction: request.instruction.clone(),
                    context: Vec::new(),
                    command_bodies: BTreeMap::new(),
                    result: None,
                }),
                reconciliation_bodies: BTreeMap::new(),
                events: vec![ExternalEvent {
                    sequence: 1,
                    at: timestamp,
                    status: ExternalStatus::Admitted,
                    code: "operation_admitted".into(),
                }],
            };
            state
                .external_operations
                .insert(metadata.id.clone(), record);
            Ok(metadata)
        })
    }

    pub fn list_external(
        &self,
        principal: &Principal,
        profile_id: &str,
    ) -> Result<Vec<ExternalOperation>> {
        let state = self.state()?;
        authorize(&state, principal, profile_id)?;
        Ok(state
            .external_operations
            .values()
            .filter(|record| {
                record.metadata.profile_id == profile_id
                    && record.metadata.tenant_id == principal.tenant_id
            })
            .map(|record| record.metadata.clone())
            .collect())
    }

    pub fn get_external(
        &self,
        principal: &Principal,
        profile_id: &str,
        operation_id: &str,
    ) -> Result<ExternalOperation> {
        let state = self.state()?;
        Ok(
            authorize_external(&state, principal, profile_id, operation_id)?
                .metadata
                .clone(),
        )
    }

    pub fn external_events(
        &self,
        principal: &Principal,
        profile_id: &str,
        operation_id: &str,
        after: u64,
    ) -> Result<ExternalEvents> {
        let state = self.state()?;
        let record = authorize_external(&state, principal, profile_id, operation_id)?;
        if after > record.metadata.last_sequence {
            return Err(Error::Validation("Event cursor is ahead of this operation"));
        }
        Ok(ExternalEvents {
            events: record
                .events
                .iter()
                .filter(|event| event.sequence > after)
                .cloned()
                .collect(),
            next_sequence: record.metadata.last_sequence,
        })
    }

    pub fn external_work(
        &self,
        principal: &Principal,
        profile_id: &str,
        operation_id: &str,
    ) -> Result<ExternalWork> {
        let state = self.state()?;
        let record = current_external(&state, principal, profile_id, operation_id)?;
        let payload = record.payload.as_ref().ok_or(Error::Conflict)?;
        Ok(ExternalWork {
            operation: record.metadata.clone(),
            projections: payload
                .projections
                .iter()
                .map(|p| SourceProjection {
                    source: p.source.clone(),
                    text: p.text.clone(),
                })
                .collect(),
            instruction: payload.instruction.clone(),
            context: payload.context.clone(),
        })
    }

    pub fn cache_external_context(
        &self,
        principal: &Principal,
        profile_id: &str,
        operation_id: &str,
        context: Vec<RetrievedContext>,
    ) -> Result<ExternalOperation> {
        if context.is_empty() || context.len() > 64 {
            return Err(Error::Validation(
                "Scoped retrieval context is required and bounded",
            ));
        }
        self.transact(|state| {
            let record = current_external(state, principal, profile_id, operation_id)?;
            if record.metadata.kind != ExternalKind::UarGenerate
                || record
                    .metadata
                    .commands
                    .iter()
                    .any(|command| command.spec.action == ExternalAction::AdmitTask)
            {
                return Err(Error::Conflict);
            }
            let payload = record.payload.as_ref().ok_or(Error::Conflict)?;
            for item in &context {
                bounded(
                    &item.text,
                    MAX_COMMAND_BYTES,
                    "Retrieved excerpt is empty or too large",
                )?;
                let projection = payload
                    .projections
                    .iter()
                    .find(|p| p.source.evidence_id == item.evidence_id)
                    .ok_or(Error::Forbidden)?;
                if !projection.text.contains(&item.text) {
                    return Err(Error::Forbidden);
                }
                let mapped = state.external_operations.values().any(|upload| {
                    upload.metadata.kind == ExternalKind::UarUpload
                        && upload.metadata.profile_id == profile_id
                        && upload.metadata.tenant_id == principal.tenant_id
                        && upload.metadata.status == ExternalStatus::Completed
                        && upload.metadata.source_version == record.metadata.source_version
                        && upload.payload.is_some()
                        && upload
                            .metadata
                            .binding
                            .same_knowledge_scope(&record.metadata.binding)
                        && upload
                            .metadata
                            .sources
                            .iter()
                            .any(|source| source == &projection.source)
                        && upload.metadata.correlations.iter().any(|correlation| {
                            correlation.kind == CorrelationKind::Document
                                && correlation.remote_id == item.document_id
                                && correlation.evidence_id.as_deref()
                                    == Some(item.evidence_id.as_str())
                        })
                });
                if !mapped {
                    return Err(Error::Forbidden);
                }
            }
            let record = state
                .external_operations
                .get_mut(operation_id)
                .ok_or(Error::NotFound)?;
            record.payload.as_mut().ok_or(Error::Conflict)?.context = context;
            event(record, "scoped_context_cached")?;
            Ok(record.metadata.clone())
        })
    }

    pub fn prepare_external_command<F>(
        &self,
        principal: &Principal,
        profile_id: &str,
        operation_id: &str,
        spec: &CommandSpec,
        build: F,
    ) -> Result<ExternalCommand>
    where
        F: FnOnce(&str) -> Result<Vec<u8>>,
    {
        identifier(&spec.key)?;
        self.transact(|state| {
            let record = authorize_external(state, principal, profile_id, operation_id)?;
            validate_action(&record.metadata, spec)?;
            if !spec.action.reconciliation() {
                current_external(state, principal, profile_id, operation_id)?;
            }
            if record.metadata.status == ExternalStatus::Uncertain && !spec.action.reconciliation()
            {
                return Err(Error::Conflict);
            }
            if matches!(
                record.metadata.status,
                ExternalStatus::Completed | ExternalStatus::Failed
            ) && !spec.action.reconciliation()
            {
                return Err(Error::Conflict);
            }
            let existing = record
                .metadata
                .commands
                .iter()
                .find(|command| command.spec.key == spec.key)
                .cloned();
            if let Some(command) = &existing {
                if &command.spec != spec || command.status != ExternalCommandStatus::Prepared {
                    return Err(Error::Conflict);
                }
            } else if spec.action.write()
                && record.metadata.commands.iter().any(|command| {
                    command.spec.action == spec.action
                        && command.spec.evidence_id == spec.evidence_id
                })
            {
                return Err(Error::Conflict);
            }
            if record.metadata.commands.len() >= 256 && existing.is_none() {
                return Err(Error::Validation("Operation command limit reached"));
            }
            let id = existing
                .as_ref()
                .map(|command| command.id.clone())
                .unwrap_or_else(|| Uuid::new_v4().to_string());
            let body = build(&id)?;
            if body.len() > MAX_COMMAND_BYTES {
                return Err(Error::Validation(
                    "Command body exceeds the bounded request limit",
                ));
            }
            if spec.action.reconciliation() {
                validate_reconciliation_body(record, &id, spec, &body)?;
            }
            let hash = digest(&body);
            if let Some(command) = existing {
                if command.body_sha256 != hash {
                    return Err(Error::Conflict);
                }
                return Ok(command);
            }
            if matches!(
                spec.action,
                ExternalAction::CreateTask | ExternalAction::AdmitTask
            ) && record
                .payload
                .as_ref()
                .is_none_or(|payload| payload.context.is_empty())
            {
                return Err(Error::Validation(
                    "Generation requires verified mapped KB context",
                ));
            }
            let command = ExternalCommand {
                id: id.clone(),
                spec: spec.clone(),
                body_sha256: hash,
                status: ExternalCommandStatus::Prepared,
                prepared_at: now(),
                last_observation: None,
            };
            let record = state
                .external_operations
                .get_mut(operation_id)
                .ok_or(Error::NotFound)?;
            if spec.action.reconciliation() {
                record.reconciliation_bodies.insert(id, body);
            } else {
                record
                    .payload
                    .as_mut()
                    .ok_or(Error::Conflict)?
                    .command_bodies
                    .insert(id, body);
            }
            record.metadata.commands.push(command.clone());
            event(record, "command_prepared")?;
            Ok(command)
        })
    }

    pub fn claim_external_command(
        &self,
        principal: &Principal,
        profile_id: &str,
        operation_id: &str,
        command_id: &str,
    ) -> Result<ExternalCommandWork> {
        self.transact(|state| {
            let record = authorize_external(state, principal, profile_id, operation_id)?;
            let command = record
                .metadata
                .commands
                .iter()
                .find(|command| command.id == command_id)
                .ok_or(Error::NotFound)?;
            if command.status != ExternalCommandStatus::Prepared {
                return Err(Error::Conflict);
            }
            let reconciliation = command.spec.action.reconciliation();
            if !reconciliation {
                current_external(state, principal, profile_id, operation_id)?;
                if record.metadata.status == ExternalStatus::Uncertain {
                    return Err(Error::Conflict);
                }
            }
            // Another operation may have sent the same text since this one was admitted.
            // Checked here because claiming is what permits the request.
            if command.spec.action == ExternalAction::Upload
                && record.metadata.kind == ExternalKind::EdgequakeUpload
                && record.metadata.sources.iter().any(|source| {
                    Some(&source.evidence_id) == command.spec.evidence_id.as_ref()
                        && text_may_be_stored(
                            state,
                            &record.metadata.binding,
                            operation_id,
                            &source.projected_sha256,
                        )
                })
            {
                return Err(Error::Conflict);
            }
            let record = state
                .external_operations
                .get_mut(operation_id)
                .ok_or(Error::NotFound)?;
            let body = if reconciliation {
                record.reconciliation_bodies.get(command_id)
            } else {
                record
                    .payload
                    .as_ref()
                    .and_then(|payload| payload.command_bodies.get(command_id))
            }
            .cloned()
            .ok_or(Error::Conflict)?;
            let command = record
                .metadata
                .commands
                .iter_mut()
                .find(|command| command.id == command_id)
                .ok_or(Error::NotFound)?;
            command.status = ExternalCommandStatus::Dispatching;
            let command = command.clone();
            record.metadata.remote_history_retained |= matches!(
                command.spec.action,
                ExternalAction::CreateTask | ExternalAction::AdmitTask
            );
            if !matches!(
                record.metadata.status,
                ExternalStatus::Invalidated | ExternalStatus::Cancelled | ExternalStatus::Uncertain
            ) {
                record.metadata.status = ExternalStatus::Dispatching;
            }
            event(record, "command_dispatching")?;
            Ok(ExternalCommandWork {
                operation: record.metadata.clone(),
                command,
                body,
            })
        })
    }

    pub fn observe_external(
        &self,
        principal: &Principal,
        profile_id: &str,
        operation_id: &str,
        command_id: &str,
        observation: &ExternalObservation,
    ) -> Result<ExternalOperation> {
        self.transact(|state| {
            let record = authorize_external(state, principal, profile_id, operation_id)?;
            if observation.binding != record.metadata.binding {
                return Err(Error::Forbidden);
            }
            let command = record
                .metadata
                .commands
                .iter()
                .find(|command| command.id == command_id)
                .ok_or(Error::NotFound)?;
            if !matches!(
                command.status,
                ExternalCommandStatus::Dispatching
                    | ExternalCommandStatus::Uncertain
                    | ExternalCommandStatus::Observed
            ) {
                return Err(Error::Conflict);
            }
            let cleanup_action = command.spec.action.reconciliation();
            let action = command.spec.action;
            let current = record.payload.is_some()
                && authorize(state, principal, profile_id)?.version
                    == record.metadata.source_version;
            if observation.result.is_some()
                && (record.metadata.kind != ExternalKind::UarGenerate
                    || observation.status != ObservationStatus::Completed)
            {
                return Err(Error::Validation("Only completed generation has a result"));
            }
            validate_correlations(&record.metadata, &observation.correlations)?;
            if matches!(
                observation.status,
                ObservationStatus::Deleted | ObservationStatus::Cancelled
            ) && !cleanup_action
            {
                return Err(Error::Conflict);
            }
            if matches!(
                observation.status,
                ObservationStatus::Deleted | ObservationStatus::Cancelled
            ) && observation.correlations.iter().any(|incoming| {
                !record.metadata.correlations.iter().any(|existing| {
                    existing.kind == incoming.kind
                        && existing.remote_id == incoming.remote_id
                        && existing.evidence_id == incoming.evidence_id
                })
            }) {
                return Err(Error::Forbidden);
            }
            let record = state
                .external_operations
                .get_mut(operation_id)
                .ok_or(Error::NotFound)?;
            merge_correlations(&mut record.metadata, &observation.correlations)?;
            // A document seen after the operator's statement disproves it, and an upload
            // that ends after the statement may still have stored the text.
            if (!observation.correlations.is_empty() || !cleanup_action)
                && observation.status != ObservationStatus::Deleted
            {
                record.metadata.operator_confirmed_absent_at = None;
            }
            let command = record
                .metadata
                .commands
                .iter_mut()
                .find(|command| command.id == command_id)
                .ok_or(Error::NotFound)?;
            command.status = if observation.status == ObservationStatus::Uncertain {
                ExternalCommandStatus::Uncertain
            } else {
                ExternalCommandStatus::Observed
            };
            command.last_observation = Some(observation.status);
            if matches!(
                observation.status,
                ObservationStatus::Deleted | ObservationStatus::Cancelled
            ) {
                clear_private(record);
                record.metadata.cleanup_requested = true;
                for correlation in &observation.correlations {
                    if matches!(
                        correlation.kind,
                        CorrelationKind::Document | CorrelationKind::Entity | CorrelationKind::Task
                    ) {
                        let receipt = CleanupReceipt {
                            kind: correlation.kind,
                            remote_id: correlation.remote_id.clone(),
                            status: observation.status,
                        };
                        if !record.metadata.cleanup_receipts.contains(&receipt) {
                            record.metadata.cleanup_receipts.push(receipt);
                        }
                    }
                }
            }
            if current {
                let completed = if observation.status == ObservationStatus::Completed {
                    let ready = completion_ready(
                        &record.metadata,
                        observation.result.is_some()
                            || record
                                .payload
                                .as_ref()
                                .is_some_and(|payload| payload.result.is_some()),
                    );
                    if !ready
                        && (matches!(action, ExternalAction::Upload | ExternalAction::Project)
                            || observation.result.is_some())
                    {
                        return Err(Error::Validation(
                            "Completed receipt lacks bound remote correlations or result",
                        ));
                    }
                    ready
                } else {
                    false
                };
                if observation.result.is_some()
                    && !matches!(action, ExternalAction::AdmitTask | ExternalAction::Poll)
                {
                    return Err(Error::Forbidden);
                }
                if let Some(output) = &observation.result {
                    bounded(
                        &output.text,
                        MAX_COMMAND_BYTES,
                        "Generated result is empty or too large",
                    )?;
                    for value in [&output.provider, &output.model].into_iter().flatten() {
                        bounded(value, 160, "Model provenance is empty or too large")?;
                    }
                    let payload = record.payload.as_mut().ok_or(Error::Conflict)?;
                    if let Some(existing) = &payload.result {
                        if existing.text != output.text
                            || existing.provider != output.provider
                            || existing.model != output.model
                        {
                            return Err(Error::Conflict);
                        }
                    } else {
                        record.metadata.result_sha256 = Some(digest(output.text.as_bytes()));
                        payload.result = Some(GeneratedResult {
                            operation_id: operation_id.into(),
                            profile_version: record.metadata.source_version,
                            authorship: Authorship::AiGenerated,
                            text: output.text.clone(),
                            provider: output.provider.clone(),
                            model: output.model.clone(),
                            created_at: now(),
                        });
                    }
                }
                record.metadata.status = match observation.status {
                    ObservationStatus::Pending => ExternalStatus::Pending,
                    ObservationStatus::Completed => {
                        if completed {
                            ExternalStatus::Completed
                        } else {
                            ExternalStatus::Pending
                        }
                    }
                    ObservationStatus::Failed => ExternalStatus::Failed,
                    ObservationStatus::Uncertain => ExternalStatus::Uncertain,
                    ObservationStatus::Deleted | ObservationStatus::Cancelled => {
                        ExternalStatus::Cancelled
                    }
                };
                if record
                    .metadata
                    .commands
                    .iter()
                    .any(|command| command.status == ExternalCommandStatus::Uncertain)
                {
                    record.metadata.status = ExternalStatus::Uncertain;
                }
            } else if !observation.correlations.is_empty() {
                record.metadata.cleanup_requested = true;
            }
            event(
                record,
                match observation.status {
                    ObservationStatus::Pending => "remote_pending",
                    ObservationStatus::Completed => "remote_completed",
                    ObservationStatus::Failed => "remote_failed",
                    ObservationStatus::Uncertain => "remote_uncertain",
                    ObservationStatus::Deleted => "remote_delete_confirmed",
                    ObservationStatus::Cancelled => "remote_cancel_confirmed",
                },
            )?;
            Ok(record.metadata.clone())
        })
    }

    pub fn request_external_cleanup(
        &self,
        principal: &Principal,
        profile_id: &str,
        operation_id: &str,
    ) -> Result<ExternalOperation> {
        self.transact(|state| {
            authorize_external(state, principal, profile_id, operation_id)?;
            let record = state
                .external_operations
                .get_mut(operation_id)
                .ok_or(Error::NotFound)?;
            clear_private(record);
            record.metadata.status = ExternalStatus::Cancelled;
            record.metadata.cleanup_requested = true;
            event(record, "cleanup_requested")?;
            Ok(record.metadata.clone())
        })
    }

    /// Record the operator's statement that the workspace no longer holds this text, for
    /// uploads whose outcome or removal EdgeQuake cannot prove. Cleanup stays unconfirmed.
    pub fn confirm_external_absent(
        &self,
        principal: &Principal,
        profile_id: &str,
        operation_id: &str,
    ) -> Result<ExternalOperation> {
        self.transact(|state| {
            let record = authorize_external(state, principal, profile_id, operation_id)?;
            if record.metadata.kind != ExternalKind::EdgequakeUpload
                || !record.metadata.cleanup_requested
            {
                return Err(Error::Conflict);
            }
            let record = state
                .external_operations
                .get_mut(operation_id)
                .ok_or(Error::NotFound)?;
            record.metadata.operator_confirmed_absent_at = Some(now());
            event(record, "operator_confirmed_absent")?;
            Ok(record.metadata.clone())
        })
    }

    pub fn external_result(
        &self,
        principal: &Principal,
        profile_id: &str,
        operation_id: &str,
    ) -> Result<GeneratedResult> {
        let state = self.state()?;
        let record = current_external(&state, principal, profile_id, operation_id)?;
        if record.metadata.status != ExternalStatus::Completed
            || !attempt_identity_known(&record.metadata)
        {
            return Err(Error::Conflict);
        }
        record
            .payload
            .as_ref()
            .and_then(|payload| payload.result.clone())
            .ok_or(Error::NotFound)
    }
}

fn bounded(value: &str, maximum: usize, message: &'static str) -> Result<()> {
    if value.trim().is_empty() || value.len() > maximum {
        return Err(Error::Validation(message));
    }
    Ok(())
}

fn identifier(value: &str) -> Result<()> {
    if value.is_empty()
        || value.len() > 256
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.:/".contains(&byte))
    {
        return Err(Error::Validation(
            "External identity must be a bounded identifier",
        ));
    }
    Ok(())
}

fn validate_binding(binding: &HostBinding, kind: ExternalKind) -> Result<()> {
    identifier(&binding.binding_id)?;
    identifier(&binding.endpoint_id)?;
    for value in [
        &binding.owner_id,
        &binding.workspace_id,
        &binding.knowledge_base_id,
        &binding.team_id,
        &binding.namespace,
        &binding.database,
    ]
    .into_iter()
    .flatten()
    {
        identifier(value)?;
    }
    match kind {
        ExternalKind::UarUpload | ExternalKind::UarGenerate => {
            if binding.owner_id.is_none()
                || binding.workspace_id.is_none()
                || binding.knowledge_base_id.is_none()
            {
                return Err(Error::Validation(
                    "UAR requires explicit owner, workspace and knowledge-base bindings",
                ));
            }
            if kind == ExternalKind::UarGenerate && binding.team_id.is_none() {
                return Err(Error::Validation(
                    "Generation requires an existing team binding",
                ));
            }
        }
        ExternalKind::MemoryProject => {
            if binding.namespace.is_none() || binding.database.is_none() {
                return Err(Error::Validation(
                    "Memory projection requires isolated namespace/database binding",
                ));
            }
        }
        ExternalKind::EdgequakeUpload => {
            if binding.workspace_store().is_none() {
                return Err(Error::Validation(
                    "EdgeQuake requires an isolated workspace binding",
                ));
            }
        }
    }
    Ok(())
}

fn validate_binding_isolation(
    state: &State,
    profile_id: &str,
    binding: &HostBinding,
) -> Result<()> {
    for record in state.external_operations.values() {
        let old = &record.metadata.binding;
        if old.binding_id == binding.binding_id && old != binding {
            return Err(Error::Conflict);
        }
        if record.metadata.profile_id == profile_id {
            continue;
        }
        let shared = old.binding_id == binding.binding_id
            || (old.endpoint_id == binding.endpoint_id
                && ((old.knowledge_base_id.is_some()
                    && old.knowledge_base_id == binding.knowledge_base_id)
                    || (old.team_id.is_some() && old.team_id == binding.team_id)
                    || (old.workspace_store().is_some()
                        && old.workspace_store() == binding.workspace_store())
                    || (old.namespace.is_some()
                        && old.database.is_some()
                        && old.namespace == binding.namespace
                        && old.database == binding.database)));
        if shared {
            return Err(Error::Forbidden);
        }
    }
    Ok(())
}

/// EdgeQuake keeps one document per text in a workspace: sending the same text again
/// deletes the earlier document. True while another operation's copy may still exist.
fn text_may_be_stored(
    state: &State,
    binding: &HostBinding,
    operation_id: &str,
    projected_sha256: &str,
) -> bool {
    state
        .external_operations
        .values()
        .map(|record| &record.metadata)
        .filter(|other| {
            other.kind == ExternalKind::EdgequakeUpload
                && other.id != operation_id
                && other.operator_confirmed_absent_at.is_none()
                && other.binding.same_knowledge_scope(binding)
        })
        .any(|other| {
            other
                .sources
                .iter()
                .filter(|source| source.projected_sha256 == projected_sha256)
                .any(|source| {
                    let remains = other.correlations.iter().any(|document| {
                        document.kind == CorrelationKind::Document
                            && document.evidence_id.as_ref() == Some(&source.evidence_id)
                            && !other.cleanup_receipts.iter().any(|receipt| {
                                receipt.kind == document.kind
                                    && receipt.remote_id == document.remote_id
                                    && receipt.status == ObservationStatus::Deleted
                            })
                    });
                    remains
                        || other.commands.iter().any(|command| {
                            command.spec.evidence_id.as_ref() == Some(&source.evidence_id)
                                && !source_write_resolved(other, command)
                        })
                })
        })
}

fn required_uses(kind: ExternalKind) -> &'static [&'static str] {
    match kind {
        ExternalKind::UarUpload | ExternalKind::MemoryProject => {
            &["remote_projection", "remote_embedding"]
        }
        // EdgeQuake also keeps the text and extracts entities with a model provider.
        ExternalKind::EdgequakeUpload => {
            &["remote_projection", "remote_embedding", "remote_retention"]
        }
        ExternalKind::UarGenerate => &["generation", "remote_projection", "remote_retention"],
    }
}

fn project_sources(
    state: &State,
    principal: &Principal,
    profile_id: &str,
    request: &ExternalRequest,
) -> Result<Vec<StoredProjection>> {
    if request.evidence_ids.is_empty() || request.evidence_ids.len() > 64 {
        return Err(Error::Validation(
            "Select between one and 64 evidence records",
        ));
    }
    let selected: BTreeSet<&str> = request.evidence_ids.iter().map(String::as_str).collect();
    if selected.len() != request.evidence_ids.len() {
        return Err(Error::Validation("Duplicate selected evidence IDs"));
    }
    let held_out: BTreeSet<&str> = state
        .evidence
        .values()
        .filter(|e| {
            e.profile_id == profile_id
                && e.tenant_id == principal.tenant_id
                && e.input.split == EvidenceSplit::HeldOut
        })
        .map(|e| e.content_sha256.as_str())
        .collect();
    let mut hashes = BTreeSet::new();
    let mut projected = BTreeSet::new();
    let mut output = Vec::new();
    for id in selected {
        let evidence = state
            .evidence
            .get(id)
            .filter(|e| e.profile_id == profile_id && e.tenant_id == principal.tenant_id)
            .ok_or(Error::NotFound)?;
        let input = &evidence.input;
        if input.split != EvidenceSplit::Training
            || held_out.contains(evidence.content_sha256.as_str())
            || evidence.span_review.is_none()
            || !input.span_review_confirmed
            || !input.permissions.consent_confirmed
            || required_uses(request.kind).iter().any(|purpose| {
                !input
                    .permissions
                    .allowed_uses
                    .iter()
                    .any(|value| value.as_str() == *purpose)
            })
        {
            return Err(Error::Forbidden);
        }
        let mut text = String::new();
        let mut spans = Vec::new();
        for span in input
            .reviewed_spans
            .iter()
            .filter(|span| span.authorship == Authorship::HumanOriginal)
        {
            if !text.is_empty() {
                text.push('\n');
            }
            let start = text.len();
            text.push_str(&input.text[span.start_byte..span.end_byte]);
            spans.push(ProjectionSpan {
                source_start_byte: span.start_byte,
                source_end_byte: span.end_byte,
                projected_start_byte: start,
                projected_end_byte: text.len(),
            });
        }
        if text.trim().is_empty() {
            return Err(Error::Validation(
                "Selected evidence has no reviewed original spans",
            ));
        }
        if !hashes.insert(evidence.content_sha256.clone()) {
            continue;
        }
        // Different records can contain the same reviewed text.
        if request.kind == ExternalKind::EdgequakeUpload
            && !projected.insert(digest(text.as_bytes()))
        {
            continue;
        }
        output.push(StoredProjection {
            source: ProjectedSource {
                evidence_id: id.into(),
                source_sha256: evidence.content_sha256.clone(),
                projected_sha256: digest(text.as_bytes()),
                spans,
            },
            text,
        });
    }
    Ok(output)
}

fn authorize_external<'a>(
    state: &'a State,
    principal: &Principal,
    profile_id: &str,
    operation_id: &str,
) -> Result<&'a ExternalRecord> {
    authorize(state, principal, profile_id)?;
    state
        .external_operations
        .get(operation_id)
        .filter(|record| {
            record.metadata.profile_id == profile_id
                && record.metadata.tenant_id == principal.tenant_id
        })
        .ok_or(Error::NotFound)
}

fn current_external<'a>(
    state: &'a State,
    principal: &Principal,
    profile_id: &str,
    operation_id: &str,
) -> Result<&'a ExternalRecord> {
    let record = authorize_external(state, principal, profile_id, operation_id)?;
    if record.payload.is_none()
        || matches!(
            record.metadata.status,
            ExternalStatus::Invalidated | ExternalStatus::Cancelled
        )
        || authorize(state, principal, profile_id)?.version != record.metadata.source_version
    {
        return Err(Error::Conflict);
    }
    // Do not rely solely on a transport's earlier permission check.
    for source in &record.metadata.sources {
        let evidence = state
            .evidence
            .get(&source.evidence_id)
            .ok_or(Error::Conflict)?;
        if !evidence.input.permissions.consent_confirmed
            || required_uses(record.metadata.kind).iter().any(|purpose| {
                !evidence
                    .input
                    .permissions
                    .allowed_uses
                    .iter()
                    .any(|value| value.as_str() == *purpose)
            })
        {
            return Err(Error::Forbidden);
        }
    }
    Ok(record)
}

fn validate_action(operation: &ExternalOperation, spec: &CommandSpec) -> Result<()> {
    let allowed = match spec.action {
        ExternalAction::Upload => matches!(
            operation.kind,
            ExternalKind::UarUpload | ExternalKind::EdgequakeUpload
        ),
        ExternalAction::Search
        | ExternalAction::CreateTask
        | ExternalAction::AdmitTask
        | ExternalAction::Cancel => operation.kind == ExternalKind::UarGenerate,
        ExternalAction::Project | ExternalAction::VersionProbe => {
            operation.kind == ExternalKind::MemoryProject
        }
        ExternalAction::Read | ExternalAction::Poll | ExternalAction::Delete => true,
    };
    if !allowed {
        return Err(Error::Forbidden);
    }
    if matches!(
        spec.action,
        ExternalAction::Upload | ExternalAction::Project
    ) && spec.evidence_id.is_none()
    {
        return Err(Error::Validation(
            "Source projection command requires an evidence ID",
        ));
    }
    if let Some(id) = &spec.evidence_id
        && !operation
            .sources
            .iter()
            .any(|source| &source.evidence_id == id)
    {
        return Err(Error::Forbidden);
    }
    if spec.action == ExternalAction::Cancel
        && !operation
            .correlations
            .iter()
            .any(|correlation| correlation.kind == CorrelationKind::Task)
    {
        return Err(Error::Conflict);
    }
    if spec.action == ExternalAction::AdmitTask
        && ![CorrelationKind::Team, CorrelationKind::Task]
            .iter()
            .all(|kind| {
                operation
                    .correlations
                    .iter()
                    .any(|correlation| &correlation.kind == kind)
            })
    {
        return Err(Error::Conflict);
    }
    if spec.action == ExternalAction::Delete
        && !operation.correlations.iter().any(|correlation| {
            matches!(
                correlation.kind,
                CorrelationKind::Document | CorrelationKind::Entity
            ) && (spec.evidence_id.is_none() || correlation.evidence_id == spec.evidence_id)
        })
    {
        return Err(Error::Conflict);
    }
    Ok(())
}

fn validate_reconciliation_body(
    record: &ExternalRecord,
    command_id: &str,
    spec: &CommandSpec,
    bytes: &[u8],
) -> Result<()> {
    if bytes.is_empty() {
        return Ok(());
    }
    let value: serde_json::Value = serde_json::from_slice(bytes)
        .map_err(|_| Error::Validation("Reconciliation body must contain metadata JSON only"))?;
    let object = value.as_object().ok_or(Error::Validation(
        "Reconciliation body must be a metadata object",
    ))?;
    let binding = &record.metadata.binding;
    let mut ids: BTreeSet<&str> = [
        record.metadata.id.as_str(),
        command_id,
        binding.binding_id.as_str(),
    ]
    .into_iter()
    .collect();
    for value in [
        &binding.owner_id,
        &binding.workspace_id,
        &binding.knowledge_base_id,
        &binding.team_id,
        &binding.namespace,
        &binding.database,
    ]
    .into_iter()
    .flatten()
    {
        ids.insert(value);
    }
    for correlation in &record.metadata.correlations {
        ids.insert(&correlation.remote_id);
    }
    for (key, value) in object {
        let permitted = match key.as_str() {
            "command_id" | "commandId" | "task_id" | "taskId" | "team_id" | "teamId"
            | "attempt_id" | "attemptId" | "document_id" | "documentId" | "entity_id"
            | "entityId" | "owner_id" | "ownerId" | "workspace_id" | "workspaceId"
            | "namespace" | "database" => value.as_str().is_some_and(|value| ids.contains(value)),
            "expected_revision"
            | "expectedRevision"
            | "expectedTeamRevision"
            | "expectedTaskRevision" => value.as_u64().is_some_and(|value| {
                spec.expected_revision == Some(value)
                    || record
                        .metadata
                        .correlations
                        .iter()
                        .any(|correlation| correlation.revision == Some(value))
            }),
            "reason" => value.as_str() == Some("Evidence authorization revoked"),
            "names" | "ids" => value.as_array().is_some_and(|values| {
                values.len() <= 64
                    && values
                        .iter()
                        .all(|value| value.as_str().is_some_and(|value| ids.contains(value)))
            }),
            _ => false,
        };
        if !permitted {
            return Err(Error::Validation(
                "Reconciliation body contains non-metadata fields or unbound identities",
            ));
        }
    }
    Ok(())
}

fn validate_correlations(
    operation: &ExternalOperation,
    correlations: &[RemoteCorrelation],
) -> Result<()> {
    if correlations.len() > 128 {
        return Err(Error::Validation("Too many remote correlations"));
    }
    for correlation in correlations {
        identifier(&correlation.remote_id)?;
        if correlation.kind != CorrelationKind::Attempt
            && (correlation.member_id.is_some()
                || correlation.run_id.is_some()
                || correlation.accounting_state.is_some())
        {
            return Err(Error::Forbidden);
        }
        for identity in [&correlation.member_id, &correlation.run_id]
            .into_iter()
            .flatten()
        {
            identifier(identity)?;
        }
        if correlation
            .accounting_state
            .as_deref()
            .is_some_and(|value| !matches!(value, "reserved-unknown" | "settled" | "unknown"))
        {
            return Err(Error::Validation(
                "Unsupported accounting state; report unknown explicitly",
            ));
        }
        if matches!(
            correlation.kind,
            CorrelationKind::Document | CorrelationKind::Entity
        ) {
            if !operation
                .sources
                .iter()
                .any(|source| Some(&source.evidence_id) == correlation.evidence_id.as_ref())
            {
                return Err(Error::Forbidden);
            }
        } else if correlation.evidence_id.is_some() {
            return Err(Error::Forbidden);
        }
        if correlation.kind == CorrelationKind::Team
            && operation.binding.team_id.as_deref() != Some(correlation.remote_id.as_str())
        {
            return Err(Error::Forbidden);
        }
        match operation.kind {
            ExternalKind::UarUpload | ExternalKind::EdgequakeUpload
                if correlation.kind != CorrelationKind::Document =>
            {
                return Err(Error::Forbidden);
            }
            ExternalKind::MemoryProject if correlation.kind != CorrelationKind::Entity => {
                return Err(Error::Forbidden);
            }
            ExternalKind::UarGenerate
                if !matches!(
                    correlation.kind,
                    CorrelationKind::Team | CorrelationKind::Task | CorrelationKind::Attempt
                ) =>
            {
                return Err(Error::Forbidden);
            }
            _ => (),
        }
    }
    Ok(())
}

fn merge_correlations(
    operation: &mut ExternalOperation,
    correlations: &[RemoteCorrelation],
) -> Result<()> {
    for incoming in correlations {
        if let Some(existing) = operation.correlations.iter_mut().find(|existing| {
            existing.kind == incoming.kind && existing.evidence_id == incoming.evidence_id
        }) {
            if existing.remote_id != incoming.remote_id
                || (existing.revision.is_some()
                    && incoming.revision.is_some()
                    && incoming.revision < existing.revision)
                || (existing.member_id.is_some()
                    && incoming.member_id.is_some()
                    && existing.member_id != incoming.member_id)
                || (existing.run_id.is_some()
                    && incoming.run_id.is_some()
                    && existing.run_id != incoming.run_id)
            {
                return Err(Error::Conflict);
            }
            if incoming.revision.is_some() {
                existing.revision = incoming.revision;
            }
            if incoming.member_id.is_some() {
                existing.member_id = incoming.member_id.clone();
            }
            if incoming.run_id.is_some() {
                existing.run_id = incoming.run_id.clone();
            }
            if incoming.accounting_state.is_some() {
                existing.accounting_state = incoming.accounting_state.clone();
            }
        } else {
            operation.correlations.push(incoming.clone());
        }
    }
    operation.remote_history_retained |= operation.correlations.iter().any(|correlation| {
        matches!(
            correlation.kind,
            CorrelationKind::Task | CorrelationKind::Attempt
        )
    });
    Ok(())
}

fn completion_ready(operation: &ExternalOperation, has_result: bool) -> bool {
    match operation.kind {
        ExternalKind::UarUpload | ExternalKind::EdgequakeUpload | ExternalKind::MemoryProject => {
            let kind = if operation.kind == ExternalKind::MemoryProject {
                CorrelationKind::Entity
            } else {
                CorrelationKind::Document
            };
            operation.sources.iter().all(|source| {
                operation.correlations.iter().any(|correlation| {
                    correlation.kind == kind
                        && correlation.evidence_id.as_deref() == Some(source.evidence_id.as_str())
                })
            })
        }
        ExternalKind::UarGenerate => {
            has_result
                && attempt_identity_known(operation)
                && [
                    CorrelationKind::Team,
                    CorrelationKind::Task,
                    CorrelationKind::Attempt,
                ]
                .iter()
                .all(|kind| {
                    operation
                        .correlations
                        .iter()
                        .any(|correlation| &correlation.kind == kind)
                })
        }
    }
}

fn attempt_identity_known(operation: &ExternalOperation) -> bool {
    operation.kind != ExternalKind::UarGenerate
        || operation.correlations.iter().any(|correlation| {
            correlation.kind == CorrelationKind::Attempt
                && correlation.member_id.is_some()
                && correlation.run_id.is_some()
        })
}

fn cleanup_complete(operation: &ExternalOperation) -> bool {
    if !operation.cleanup_requested
        || operation
            .commands
            .iter()
            .any(|command| !source_write_resolved(operation, command))
    {
        return false;
    }
    let targets: Vec<_> = operation
        .correlations
        .iter()
        .filter(|correlation| {
            matches!(
                correlation.kind,
                CorrelationKind::Document | CorrelationKind::Entity | CorrelationKind::Task
            )
        })
        .collect();
    !targets.is_empty()
        && targets.iter().all(|target| {
            operation.cleanup_receipts.iter().any(|receipt| {
                receipt.kind == target.kind
                    && receipt.remote_id == target.remote_id
                    && if target.kind == CorrelationKind::Task {
                        receipt.status == ObservationStatus::Cancelled
                    } else {
                        receipt.status == ObservationStatus::Deleted
                    }
            })
        })
}

fn source_write_resolved(operation: &ExternalOperation, command: &ExternalCommand) -> bool {
    if !command.spec.action.write() {
        return true;
    }
    match command.status {
        ExternalCommandStatus::Prepared | ExternalCommandStatus::Invalidated => true,
        ExternalCommandStatus::Dispatching | ExternalCommandStatus::Uncertain => false,
        ExternalCommandStatus::Observed => {
            if command.last_observation == Some(ObservationStatus::Failed) {
                return true;
            }
            if command.last_observation == Some(ObservationStatus::Uncertain) {
                return false;
            }
            match command.spec.action {
                ExternalAction::Upload | ExternalAction::Project => {
                    let kind = if command.spec.action == ExternalAction::Upload {
                        CorrelationKind::Document
                    } else {
                        CorrelationKind::Entity
                    };
                    operation.correlations.iter().any(|correlation| {
                        correlation.kind == kind
                            && correlation.evidence_id == command.spec.evidence_id
                    })
                }
                ExternalAction::CreateTask => operation
                    .correlations
                    .iter()
                    .any(|correlation| correlation.kind == CorrelationKind::Task),
                ExternalAction::AdmitTask => [CorrelationKind::Task, CorrelationKind::Attempt]
                    .iter()
                    .all(|kind| {
                        operation
                            .correlations
                            .iter()
                            .any(|correlation| &correlation.kind == kind)
                    }),
                _ => true,
            }
        }
    }
}

fn event(record: &mut ExternalRecord, code: &'static str) -> Result<()> {
    // Confirmation is derived from all current mappings, receipts and unresolved writes.
    // A late remote identity must reopen cleanup even after an earlier target was deleted.
    record.metadata.cleanup_confirmed = cleanup_complete(&record.metadata);
    record.metadata.last_sequence = record
        .metadata
        .last_sequence
        .checked_add(1)
        .ok_or(Error::Storage)?;
    record.metadata.updated_at = now();
    record.events.push(ExternalEvent {
        sequence: record.metadata.last_sequence,
        at: record.metadata.updated_at.clone(),
        status: record.metadata.status,
        code: code.into(),
    });
    Ok(())
}

fn clear_private(record: &mut ExternalRecord) {
    record.payload = None;
    record.reconciliation_bodies.clear();
    for command in &mut record.metadata.commands {
        match command.status {
            ExternalCommandStatus::Prepared => command.status = ExternalCommandStatus::Invalidated,
            ExternalCommandStatus::Dispatching => command.status = ExternalCommandStatus::Uncertain,
            _ => (),
        }
    }
}

pub(crate) fn invalidate_operations(state: &mut State, profile_id: &str) -> Result<()> {
    for record in state
        .external_operations
        .values_mut()
        .filter(|record| record.metadata.profile_id == profile_id)
    {
        if record.payload.is_none() {
            continue;
        }
        clear_private(record);
        record.metadata.status = ExternalStatus::Invalidated;
        record.metadata.cleanup_requested = !record.metadata.correlations.is_empty()
            || record.metadata.commands.iter().any(|command| {
                matches!(
                    command.status,
                    ExternalCommandStatus::Observed | ExternalCommandStatus::Uncertain
                )
            });
        event(record, "corpus_invalidated")?;
    }
    Ok(())
}

pub(crate) fn recover_operations(state: &mut State) -> Result<bool> {
    let mut changed = false;
    for record in state.external_operations.values_mut() {
        let mut interrupted = false;
        for command in &mut record.metadata.commands {
            if command.status == ExternalCommandStatus::Dispatching {
                command.status = ExternalCommandStatus::Uncertain;
                interrupted = true;
            }
        }
        if interrupted {
            if !matches!(
                record.metadata.status,
                ExternalStatus::Invalidated | ExternalStatus::Cancelled
            ) {
                record.metadata.status = ExternalStatus::Uncertain;
            }
            event(record, "dispatch_interrupted_uncertain")?;
            changed = true;
        } else if record.metadata.cleanup_confirmed != cleanup_complete(&record.metadata) {
            event(record, "cleanup_status_reconciled")?;
            changed = true;
        }
    }
    Ok(changed)
}

pub(crate) fn validate_operations(state: &State) -> Result<()> {
    for (id, record) in &state.external_operations {
        let operation = &record.metadata;
        let profile = state
            .profiles
            .get(&operation.profile_id)
            .ok_or(Error::Storage)?;
        if id != &operation.id
            || profile.tenant_id != operation.tenant_id
            || operation.source_version > profile.version
            || record.events.len() as u64 != operation.last_sequence
            || record
                .events
                .iter()
                .enumerate()
                .any(|(index, event)| event.sequence != index as u64 + 1)
        {
            return Err(Error::Storage);
        }
        validate_binding(&operation.binding, operation.kind).map_err(|_| Error::Storage)?;
        if let Some(payload) = &record.payload {
            if operation.source_version != profile.version
                || matches!(
                    operation.status,
                    ExternalStatus::Invalidated | ExternalStatus::Cancelled
                )
            {
                return Err(Error::Storage);
            }
            for projection in &payload.projections {
                if digest(projection.text.as_bytes()) != projection.source.projected_sha256
                    || !operation.sources.contains(&projection.source)
                {
                    return Err(Error::Storage);
                }
            }
            for (id, body) in &payload.command_bodies {
                if !operation
                    .commands
                    .iter()
                    .any(|command| &command.id == id && command.body_sha256 == digest(body))
                {
                    return Err(Error::Storage);
                }
            }
        }
        for (id, body) in &record.reconciliation_bodies {
            let command = operation
                .commands
                .iter()
                .find(|command| &command.id == id)
                .ok_or(Error::Storage)?;
            if !command.spec.action.reconciliation() || command.body_sha256 != digest(body) {
                return Err(Error::Storage);
            }
            validate_reconciliation_body(record, id, &command.spec, body)
                .map_err(|_| Error::Storage)?;
        }
    }
    Ok(())
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
