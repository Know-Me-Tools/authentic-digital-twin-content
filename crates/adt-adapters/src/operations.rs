use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::{AdapterError, AdapterKind, ValidatedAdapters, config::identifier};

/// Constructed only by the trusted host after bearer verification and profile ACL
/// resolution. It deliberately cannot be deserialized from a request body.
#[derive(Clone, Debug)]
pub struct OperationAuthorization {
    tenant_id: String,
    subject_id: String,
    profile_ids: BTreeSet<String>,
    remote_operations: RemotePermission,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemotePermission {
    Denied,
    ExplicitlyAuthorized,
}

impl OperationAuthorization {
    pub fn from_verified_principal(
        tenant_id: String,
        subject_id: String,
        profile_ids: BTreeSet<String>,
        remote_operations: RemotePermission,
    ) -> Result<Self, AdapterError> {
        identifier(&tenant_id)?;
        identifier(&subject_id)?;
        for profile in &profile_ids {
            identifier(profile)?;
        }
        Ok(Self {
            tenant_id,
            subject_id,
            profile_ids,
            remote_operations,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectionAction {
    Ingest,
    Delete,
    Rebuild,
    RunAgent,
}

/// Host-supplied current canonical metadata; no source text is held in an outbox.
/// The host must obtain remote object IDs from its own scoped correlation ledger.
#[derive(Clone, Debug)]
pub struct ProjectionRequest {
    pub operation_id: String,
    pub profile_id: String,
    pub evidence_id: String,
    pub content_sha256: String,
    pub source_version: u64,
    pub current_version: u64,
    pub consent_confirmed: bool,
    pub remote_projection_allowed: bool,
    pub revoked: bool,
    pub remote_object_id: Option<String>,
    pub remote_expected_revision: Option<u64>,
    pub action: ProjectionAction,
    pub adapter: AdapterKind,
}

/// Resolved from server-owned configuration, never an arbitrary caller endpoint.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "adapter", rename_all = "snake_case")]
pub enum RemoteTarget {
    Uar {
        owner_key: String,
        workspace_id: String,
        team_instance_id: Option<String>,
        knowledge_base_id: String,
    },
    SurrealMemory {
        namespace: String,
        database: String,
        expected_server_version: String,
    },
    Edgequake {
        workspace_id: String,
    },
}

/// An immutable metadata-only plan for a future explicitly authorized executor.
/// Preparing this record neither sends a request nor establishes durable storage;
/// the application host must commit the record to its outbox before admission.
#[derive(Clone, Debug, Serialize)]
pub struct PreparedOperation {
    pub operation_id: String,
    pub tenant_id: String,
    pub subject_id: String,
    pub profile_id: String,
    pub evidence_id: String,
    pub content_sha256: String,
    pub source_version: u64,
    pub action: ProjectionAction,
    pub target: RemoteTarget,
    pub remote_object_id: Option<String>,
    pub remote_expected_revision: Option<u64>,
    pub receipt: PendingProjectionReceipt,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProjectionReceiptStatus {
    Pending,
}

/// No constructor or observation in this slice can certify remote completion.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PendingProjectionReceipt {
    pub status: ProjectionReceiptStatus,
    pub remote_request_sent: bool,
    pub erased_everywhere: bool,
    pub reason: String,
}

impl PendingProjectionReceipt {
    pub fn not_executed() -> Self {
        Self {
            status: ProjectionReceiptStatus::Pending,
            remote_request_sent: false,
            erased_everywhere: false,
            reason: "Prepared locally only. No remote request or response exists; downstream cleanup/indexing is not confirmed.".to_string(),
        }
    }
}

impl ValidatedAdapters {
    pub fn prepare_operation(
        &self,
        authorization: &OperationAuthorization,
        request: &ProjectionRequest,
    ) -> Result<PreparedOperation, AdapterError> {
        if authorization.remote_operations != RemotePermission::ExplicitlyAuthorized
            || !authorization.profile_ids.contains(&request.profile_id)
        {
            return Err(AdapterError::Unauthorized);
        }
        for id in [
            &request.operation_id,
            &request.profile_id,
            &request.evidence_id,
        ] {
            identifier(id).map_err(|_| AdapterError::InvalidOperation)?;
        }
        if request.content_sha256.len() != 64
            || !request
                .content_sha256
                .bytes()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
        {
            return Err(AdapterError::InvalidOperation);
        }
        if request.source_version != request.current_version {
            return Err(AdapterError::StaleVersion);
        }
        if let Some(id) = &request.remote_object_id {
            identifier(id).map_err(|_| AdapterError::InvalidOperation)?;
        }
        if request.action == ProjectionAction::Delete {
            // Consent withdrawal must block retrieval before remote purge work.
            if !request.revoked || request.remote_object_id.is_none() {
                return Err(AdapterError::InvalidOperation);
            }
        } else if request.revoked
            || !request.consent_confirmed
            || !request.remote_projection_allowed
        {
            return Err(AdapterError::Unauthorized);
        }
        if request.action == ProjectionAction::Rebuild {
            // None of the inspected backend APIs establishes an ADT-wide rebuild.
            return Err(AdapterError::UnsupportedOperation);
        }
        let target = match request.adapter {
            AdapterKind::Uar => {
                let config = self.config.uar.as_ref().ok_or(AdapterError::Disabled)?;
                let binding = config
                    .bindings
                    .iter()
                    .find(|b| {
                        b.tenant_id == authorization.tenant_id && b.profile_id == request.profile_id
                    })
                    .ok_or(AdapterError::MissingBinding)?;
                if request.action == ProjectionAction::RunAgent
                    && (request.remote_object_id.is_none()
                        || request.remote_expected_revision.is_none())
                {
                    return Err(AdapterError::InvalidOperation);
                }
                if request.action == ProjectionAction::RunAgent
                    && binding.team_instance_id.is_none()
                {
                    return Err(AdapterError::MissingBinding);
                }
                RemoteTarget::Uar {
                    owner_key: binding.owner_key.clone(),
                    workspace_id: binding.workspace_id.clone(),
                    team_instance_id: binding.team_instance_id.clone(),
                    knowledge_base_id: binding.knowledge_base_id.clone(),
                }
            }
            AdapterKind::SurrealMemory => {
                if request.action == ProjectionAction::RunAgent {
                    return Err(AdapterError::UnsupportedOperation);
                }
                let config = self
                    .config
                    .surreal_memory
                    .as_ref()
                    .ok_or(AdapterError::Disabled)?;
                let binding = config
                    .bindings
                    .iter()
                    .find(|b| {
                        b.tenant_id == authorization.tenant_id && b.profile_id == request.profile_id
                    })
                    .ok_or(AdapterError::MissingBinding)?;
                RemoteTarget::SurrealMemory {
                    namespace: binding.namespace.clone(),
                    database: binding.database.clone(),
                    expected_server_version: config.expected_server_version.clone(),
                }
            }
            AdapterKind::Edgequake => {
                if request.action == ProjectionAction::RunAgent {
                    return Err(AdapterError::UnsupportedOperation);
                }
                let config = self
                    .config
                    .edgequake
                    .as_ref()
                    .ok_or(AdapterError::Disabled)?;
                let binding = config
                    .bindings
                    .iter()
                    .find(|b| {
                        b.tenant_id == authorization.tenant_id && b.profile_id == request.profile_id
                    })
                    .ok_or(AdapterError::MissingBinding)?;
                RemoteTarget::Edgequake {
                    workspace_id: binding.workspace_id.clone(),
                }
            }
        };
        Ok(PreparedOperation {
            operation_id: request.operation_id.clone(),
            tenant_id: authorization.tenant_id.clone(),
            subject_id: authorization.subject_id.clone(),
            profile_id: request.profile_id.clone(),
            evidence_id: request.evidence_id.clone(),
            content_sha256: request.content_sha256.clone(),
            source_version: request.source_version,
            action: request.action,
            target,
            remote_object_id: request.remote_object_id.clone(),
            remote_expected_revision: request.remote_expected_revision,
            receipt: PendingProjectionReceipt::not_executed(),
        })
    }
}
