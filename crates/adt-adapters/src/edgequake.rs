//! Workspace-scoped EdgeQuake client for the inspected 0.34.0 MCP contract.
//! Synthetic tests do not certify a live service.

use std::{collections::BTreeSet, sync::Arc};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    ValidatedAdapters,
    config::FOREIGN_EDGEQUAKE_WORKSPACE,
    http::{BoundedHttpClient, HttpError, HttpPolicy, RequestEffect},
};

const MAX_QUERY_BYTES: usize = 8192;
const MAX_DOCUMENTS: usize = 64;
/// The most passages 0.34.0 returns under its largest response budget.
const MAX_RESULTS: usize = 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeQuakeState {
    Processing,
    Indexed,
    Failed,
    Deleting,
    Absent,
}

/// Proof that the server version and the credential's workspace limit were checked.
/// Each upload and query consumes a new one.
pub struct VerifiedWorkspace(());

pub struct EdgeQuakeRetrieval {
    pub hits: Vec<EdgeQuakeHit>,
    /// The server shortened or left out passages.
    pub truncated: bool,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct EdgeQuakeHit {
    pub document_id: String,
    pub text: String,
    pub score: f64,
}

#[derive(Deserialize)]
struct RpcResponse {
    result: Option<Value>,
}

#[derive(Deserialize)]
struct Ingested {
    document_id: String,
    status: String,
}

#[derive(Deserialize)]
struct Documents {
    documents: Vec<DocumentStatus>,
}

#[derive(Deserialize)]
struct DocumentStatus {
    id: String,
    status: String,
}

#[derive(Deserialize)]
struct Deletion {
    document_id: String,
    accepted: bool,
}

#[derive(Deserialize)]
struct Retrieved {
    chunks: Vec<EdgeQuakeHit>,
    #[serde(default)]
    truncation: Value,
}

type DispatchCheck = Arc<dyn Fn() -> Result<(), HttpError> + Send + Sync>;

/// No Debug: the transport holds an explicitly supplied credential.
pub struct EdgeQuakeClient {
    http: BoundedHttpClient,
    workspace_id: String,
    expected_version: String,
    dispatch_check: Option<DispatchCheck>,
}

impl EdgeQuakeClient {
    /// Resolve an exact host-owned binding. The operator confirms that the workspace
    /// holds one profile only; the client cannot see who else uses it.
    pub fn new(
        adapters: &ValidatedAdapters,
        tenant_id: &str,
        profile_id: &str,
        bearer: &str,
        workspace_isolation_confirmed: bool,
        policy: HttpPolicy,
    ) -> Result<Self, HttpError> {
        if !workspace_isolation_confirmed {
            return Err(HttpError::InvalidConfiguration);
        }
        let config = adapters
            .config
            .edgequake
            .as_ref()
            .ok_or(HttpError::InvalidConfiguration)?;
        let binding = config
            .bindings
            .iter()
            .find(|binding| binding.tenant_id == tenant_id && binding.profile_id == profile_id)
            .ok_or(HttpError::IdentityMismatch)?;
        Ok(Self {
            http: BoundedHttpClient::new(&config.mcp_endpoint, Some(bearer), policy)?,
            workspace_id: binding.workspace_id.clone(),
            expected_version: config.expected_server_version.clone(),
            dispatch_check: None,
        })
    }

    /// Recheck host-owned consent and version after the awaited workspace check.
    pub fn with_dispatch_check(mut self, check: DispatchCheck) -> Self {
        self.dispatch_check = Some(check);
        self
    }

    fn check_dispatch(&self) -> Result<(), HttpError> {
        self.dispatch_check.as_ref().map_or(Ok(()), |check| check())
    }

    async fn rpc(
        &self,
        method: &str,
        params: Value,
        effect: RequestEffect,
    ) -> Result<Value, HttpError> {
        let response: RpcResponse = self
            .http
            .json_rpc(
                &json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}),
                effect,
            )
            .await?;
        response.result.ok_or_else(|| invalid(effect))
    }

    async fn call(
        &self,
        tool: &str,
        workspace_id: &str,
        mut arguments: Value,
        effect: RequestEffect,
    ) -> Result<Value, HttpError> {
        arguments["workspace_id"] = json!(workspace_id);
        let result = self
            .rpc(
                "tools/call",
                json!({"name": tool, "arguments": arguments}),
                effect,
            )
            .await?;
        result
            .get("structuredContent")
            .cloned()
            .ok_or_else(|| invalid(effect))
    }

    /// Return a successful tool result as a typed value.
    async fn tool<T: serde::de::DeserializeOwned>(
        &self,
        tool: &str,
        arguments: Value,
        effect: RequestEffect,
    ) -> Result<T, HttpError> {
        let content = self
            .call(tool, &self.workspace_id, arguments, effect)
            .await?;
        if content["ok"] != true {
            return Err(invalid(effect));
        }
        serde_json::from_value(content).map_err(|_| invalid(effect))
    }

    /// Prove that the server limits this credential to the bound workspace.
    /// EdgeQuake writes to the credential's workspace, not the one named in the call.
    /// The refusal proves this only for the release that was checked, so match it first.
    pub async fn verify(&self) -> Result<VerifiedWorkspace, HttpError> {
        let server = self
            .rpc(
                "initialize",
                json!({
                    "protocolVersion": "2025-06-18",
                    "capabilities": {},
                    "clientInfo": {"name": "authentic-digital-twin", "version": env!("CARGO_PKG_VERSION")},
                }),
                RequestEffect::Read,
            )
            .await?;
        if server["serverInfo"]["version"] != self.expected_version.as_str() {
            return Err(HttpError::VersionMismatch);
        }
        let _: Value = self
            .tool("eq_document_list", json!({"limit": 1}), RequestEffect::Read)
            .await?;
        match self
            .call(
                "eq_document_list",
                FOREIGN_EDGEQUAKE_WORKSPACE,
                json!({"limit": 1}),
                RequestEffect::Read,
            )
            .await
        {
            Err(HttpError::UnexpectedStatus { status: 403, .. }) => Ok(VerifiedWorkspace(())),
            Err(error) => Err(error),
            Ok(_) => Err(HttpError::IdentityMismatch),
        }
    }

    /// Send text once. A lost or malformed response stays uncertain.
    pub async fn ingest(
        &self,
        _verified: VerifiedWorkspace,
        title: &str,
        text: &str,
    ) -> Result<String, HttpError> {
        if title.is_empty() || title.len() > 512 || text.trim().is_empty() {
            return Err(HttpError::InvalidRequest);
        }
        self.check_dispatch()?;
        let accepted: Ingested = self
            .tool(
                "eq_ingest",
                json!({"title": title, "content": text}),
                RequestEffect::Write,
            )
            .await?;
        if !valid_id(&accepted.document_id) {
            return Err(invalid(RequestEffect::Write));
        }
        // `duplicate_processing` means that this text is already there under a document
        // that this operation does not own, so the outcome stays uncertain.
        if accepted.status != "pending" {
            return Err(invalid(RequestEffect::Write));
        }
        Ok(accepted.document_id)
    }

    pub async fn document(
        &self,
        _verified: &VerifiedWorkspace,
        document_id: &str,
    ) -> Result<EdgeQuakeState, HttpError> {
        if !valid_id(document_id) {
            return Err(HttpError::InvalidRequest);
        }
        let content = self
            .call(
                "eq_document_get",
                &self.workspace_id,
                json!({"document_id": document_id}),
                RequestEffect::Read,
            )
            .await?;
        if content["ok"] != true {
            // 0.34.0 labels every failed call eq/not_found, so the code proves nothing.
            // Only this exact message means that the document is missing.
            let missing = content["error"]["code"] == "eq/not_found"
                && content["error"]["message"] == format!("Document not found: {document_id}");
            return if missing {
                Ok(EdgeQuakeState::Absent)
            } else {
                Err(invalid(RequestEffect::Read))
            };
        }
        let found: Documents =
            serde_json::from_value(content).map_err(|_| invalid(RequestEffect::Read))?;
        let [document] = found.documents.as_slice() else {
            return Err(invalid(RequestEffect::Read));
        };
        if document.id != document_id {
            return Err(HttpError::IdentityMismatch);
        }
        Ok(match document.status.as_str() {
            "indexed" | "completed" => EdgeQuakeState::Indexed,
            "failed" | "cancelled" | "partial_failure" | "delete_failed" => EdgeQuakeState::Failed,
            "deleting" => EdgeQuakeState::Deleting,
            _ => EdgeQuakeState::Processing,
        })
    }

    /// Request deletion. Acceptance is not completion: read the document again later.
    pub async fn delete_document(
        &self,
        _verified: &VerifiedWorkspace,
        document_id: &str,
    ) -> Result<(), HttpError> {
        if !valid_id(document_id) {
            return Err(HttpError::InvalidRequest);
        }
        let receipt: Deletion = self
            .tool(
                "eq_document_delete",
                json!({"document_id": document_id, "confirm": true}),
                RequestEffect::Write,
            )
            .await?;
        if receipt.document_id != document_id || !receipt.accepted {
            return Err(invalid(RequestEffect::Write));
        }
        Ok(())
    }

    /// Search only the named documents. A result from any other document means that the
    /// server ignored that limit, so the whole response is refused.
    pub async fn retrieve(
        &self,
        _verified: VerifiedWorkspace,
        query: &str,
        document_ids: &BTreeSet<String>,
    ) -> Result<EdgeQuakeRetrieval, HttpError> {
        if query.trim().is_empty()
            || query.len() > MAX_QUERY_BYTES
            || document_ids.is_empty()
            || document_ids.len() > MAX_DOCUMENTS
            || document_ids.iter().any(|id| !valid_id(id))
        {
            return Err(HttpError::InvalidRequest);
        }
        self.check_dispatch()?;
        let found: Retrieved = self
            .tool(
                "eq_retrieve",
                json!({
                    "query": query,
                    "mode": "naive",
                    "document_ids": document_ids,
                    "limit": MAX_RESULTS,
                    "budget": "deep",
                }),
                RequestEffect::Read,
            )
            .await?;
        if found
            .chunks
            .iter()
            .any(|hit| !document_ids.contains(&hit.document_id))
        {
            return Err(HttpError::IdentityMismatch);
        }
        Ok(EdgeQuakeRetrieval {
            hits: found.chunks,
            // An envelope without the flag is not evidence of a complete answer.
            truncated: found.truncation["truncated"] != false,
        })
    }
}

fn invalid(effect: RequestEffect) -> HttpError {
    HttpError::InvalidResponse {
        uncertain: effect == RequestEffect::Write,
    }
}

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 256
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.:".contains(&byte))
}
