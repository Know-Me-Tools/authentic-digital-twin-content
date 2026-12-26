//! Real client against a synthetic EdgeQuake peer that copies 0.34.0 response shapes.
use std::{
    collections::BTreeSet,
    sync::{Arc, Mutex},
};

use adt_adapters::{
    AdapterConfig, EdgeQuakeClient, EdgeQuakeState, EndpointMode, HttpError, HttpPolicy,
};
use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::post,
};
use serde_json::{Value, json};
use tokio::task::JoinHandle;

const WORKSPACE: &str = "11111111-1111-4111-8111-111111111111";

/// The reply to each tool other than the workspace check, and every call received.
#[derive(Default)]
struct PeerState {
    reply: Value,
    unrestricted: bool,
    version: &'static str,
    foreign_status: Option<u16>,
    calls: Vec<Value>,
}

struct Peer {
    endpoint: String,
    state: Arc<Mutex<PeerState>>,
    task: JoinHandle<()>,
}

impl Drop for Peer {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn mcp(State(state): State<Arc<Mutex<PeerState>>>, Json(request): Json<Value>) -> Response {
    let mut state = state.lock().unwrap();
    if request["method"] == "initialize" {
        return Json(
            json!({"result":{"serverInfo":{"name":"edgequake-mcp","version":state.version}}}),
        )
        .into_response();
    }
    let params = request["params"].clone();
    if params["arguments"]["workspace_id"] != WORKSPACE && !state.unrestricted {
        if let Some(status) = state.foreign_status {
            return StatusCode::from_u16(status).unwrap().into_response();
        }
        return StatusCode::FORBIDDEN.into_response();
    }
    if params["name"] == "eq_document_list" {
        return Json(json!({"result":{"structuredContent":{"ok":true,"items":[]}}}))
            .into_response();
    }
    state.calls.push(params);
    Json(json!({"result":{"structuredContent":state.reply}})).into_response()
}

impl Peer {
    async fn start(reply: Value) -> Self {
        let state = Arc::new(Mutex::new(PeerState {
            reply,
            version: "0.34.0",
            ..PeerState::default()
        }));
        let app = Router::new()
            .route("/mcp", post(mcp))
            .with_state(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endpoint = format!("http://{}/mcp", listener.local_addr().unwrap());
        let task = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        Self {
            endpoint,
            state,
            task,
        }
    }

    fn connect(&self, confirmed: bool) -> Result<EdgeQuakeClient, HttpError> {
        let config: AdapterConfig = serde_json::from_value(json!({"edgequake":{
            "mcp_endpoint": self.endpoint, "expected_server_version": "0.34.0", "bearer_token_env": "SYNTHETIC_UNUSED_REFERENCE",
            "bindings": [{"tenant_id":"tenant","profile_id":"profile","workspace_id":WORKSPACE}]
        }}))
        .unwrap();
        EdgeQuakeClient::new(
            &config.validate().unwrap(),
            "tenant",
            "profile",
            "synthetic-token",
            confirmed,
            HttpPolicy {
                mode: EndpointMode::LocalLoopback,
                timeout_ms: 1_000,
                max_request_bytes: 64 * 1024,
                max_response_bytes: 64 * 1024,
            },
        )
    }

    fn calls(&self) -> usize {
        self.state.lock().unwrap().calls.len()
    }
}

fn not_found(message: &str) -> Value {
    json!({"ok":false,"error":{"code":"eq/not_found","message":message}})
}

#[tokio::test]
async fn only_the_exact_missing_document_message_reads_as_absent() {
    let peer = Peer::start(not_found("Document not found: doc-1")).await;
    let client = peer.connect(true).unwrap();
    let verified = client.verify().await.unwrap();
    assert_eq!(
        client.document(&verified, "doc-1").await.unwrap(),
        EdgeQuakeState::Absent
    );
    for message in [
        "Internal error: database unavailable",
        "Document not found: doc-10",
        "Conflict: document is processing",
    ] {
        peer.state.lock().unwrap().reply = not_found(message);
        assert!(
            client.document(&verified, "doc-1").await.is_err(),
            "{message}"
        );
    }
}

#[tokio::test]
async fn another_release_or_a_transient_failure_is_not_a_verified_workspace() {
    let peer = Peer::start(Value::Null).await;
    let client = peer.connect(true).unwrap();
    peer.state.lock().unwrap().version = "0.35.0";
    assert_eq!(
        client.verify().await.err(),
        Some(HttpError::VersionMismatch)
    );
    peer.state.lock().unwrap().version = "0.34.0";
    peer.state.lock().unwrap().foreign_status = Some(503);
    assert_eq!(
        client.verify().await.err(),
        Some(HttpError::UnexpectedStatus {
            status: 503,
            uncertain: false
        })
    );
    assert_eq!(peer.calls(), 0);
}

#[tokio::test]
async fn retrieval_reports_truncation_and_refuses_other_documents() {
    let hit = |id: &str| json!({"document_id":id,"text":"Synthetic","score":0.5});
    let peer = Peer::start(Value::Null).await;
    let client = peer.connect(true).unwrap();
    let ids = BTreeSet::from(["doc-1".to_owned()]);
    for (truncation, expected) in [
        (json!({"truncated":false}), false),
        (json!({"truncated":true}), true),
        (Value::Null, true),
    ] {
        peer.state.lock().unwrap().reply =
            json!({"ok":true,"chunks":[hit("doc-1")],"truncation":truncation});
        let found = client
            .retrieve(client.verify().await.unwrap(), "query", &ids)
            .await
            .unwrap();
        assert_eq!((found.hits.len(), found.truncated), (1, expected));
    }
    {
        let state = peer.state.lock().unwrap();
        let arguments = &state.calls[0]["arguments"];
        assert_eq!(arguments["budget"], "deep");
        assert_eq!(arguments["limit"], 30);
    }
    peer.state.lock().unwrap().reply =
        json!({"ok":true,"chunks":[hit("doc-1"),hit("doc-2")],"truncation":{"truncated":false}});
    assert_eq!(
        client
            .retrieve(client.verify().await.unwrap(), "query", &ids)
            .await
            .err(),
        Some(HttpError::IdentityMismatch)
    );
}

#[tokio::test]
async fn unknown_and_failed_states_never_read_as_indexed() {
    let peer = Peer::start(Value::Null).await;
    let client = peer.connect(true).unwrap();
    let verified = client.verify().await.unwrap();
    for (status, expected) in [
        ("indexed", EdgeQuakeState::Indexed),
        ("completed", EdgeQuakeState::Indexed),
        ("extracting", EdgeQuakeState::Processing),
        ("partial_failure", EdgeQuakeState::Failed),
        ("delete_failed", EdgeQuakeState::Failed),
    ] {
        peer.state.lock().unwrap().reply =
            json!({"ok":true,"documents":[{"id":"doc-1","status":status}]});
        assert_eq!(client.document(&verified, "doc-1").await.unwrap(), expected);
    }
    assert_eq!(
        client.document(&verified, "doc-2").await.unwrap_err(),
        HttpError::IdentityMismatch
    );
}

#[tokio::test]
async fn a_credential_that_reaches_another_workspace_sends_no_text() {
    let peer = Peer::start(json!({"ok":true,"document_id":"doc-1","status":"pending"})).await;
    assert!(peer.connect(false).is_err());
    peer.state.lock().unwrap().unrestricted = true;
    let client = peer.connect(true).unwrap();
    assert_eq!(
        client.verify().await.err(),
        Some(HttpError::IdentityMismatch)
    );
    assert_eq!(peer.calls(), 0);
}

#[tokio::test]
async fn rejected_or_duplicate_ingest_stays_uncertain() {
    let peer = Peer::start(not_found("Internal error")).await;
    let client = peer.connect(true).unwrap();
    let verified = client.verify().await.unwrap();
    let error = client
        .ingest(verified, "title", "Synthetic text.")
        .await
        .unwrap_err();
    assert!(error.uncertain());
    peer.state.lock().unwrap().reply =
        json!({"ok":true,"document_id":"doc-1","task_id":null,"status":"duplicate_processing"});
    let verified = client.verify().await.unwrap();
    let error = client
        .ingest(verified, "title", "Synthetic text.")
        .await
        .unwrap_err();
    assert!(error.uncertain());
}

#[tokio::test]
async fn revoked_consent_blocks_text_after_the_workspace_check() {
    let peer = Peer::start(json!({"ok":true,"document_id":"doc-1","status":"pending"})).await;
    let client = peer
        .connect(true)
        .unwrap()
        .with_dispatch_check(Arc::new(|| Err(HttpError::InvalidRequest)));
    let verified = client.verify().await.unwrap();
    assert!(
        client
            .ingest(verified, "title", "Synthetic text.")
            .await
            .is_err()
    );
    let verified = client.verify().await.unwrap();
    assert!(
        client
            .retrieve(verified, "query", &BTreeSet::from(["doc-1".to_owned()]))
            .await
            .is_err()
    );
    assert_eq!(peer.calls(), 0);
}
