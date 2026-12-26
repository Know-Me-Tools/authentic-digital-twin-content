use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
};

use adt_adapters::{
    AdapterConfig, EndpointMode, HttpError, HttpPolicy, MemoryClient, MemoryEntityInput,
    SurrealMemoryBinding, SurrealMemoryConfig,
};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    routing::{delete, get, post},
};
use serde_json::{Value, json};
use tokio::task::JoinHandle;

#[derive(Default)]
struct PeerState {
    version: Mutex<String>,
    entities: Mutex<BTreeMap<String, Value>>,
    search_override: Mutex<Option<Vec<Value>>>,
    graph: Mutex<Value>,
    writes: AtomicUsize,
    requests: AtomicUsize,
    version_requests: AtomicUsize,
    version_saw_authorization: AtomicBool,
    gateway_missing_authorization: AtomicBool,
    lose_create_response: AtomicBool,
    mismatch_create_response: AtomicBool,
    last_query: Mutex<String>,
    last_delete: Mutex<String>,
}

struct Peer {
    endpoint: String,
    state: Arc<PeerState>,
    task: JoinHandle<()>,
}

impl Drop for Peer {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl Peer {
    async fn start() -> Self {
        let state = Arc::new(PeerState {
            version: Mutex::new("surrealdb-4.0.1\n".to_owned()),
            graph: Mutex::new(json!({"entities": [], "relations": []})),
            ..PeerState::default()
        });
        let app = Router::new()
            .route("/version", get(version))
            .route("/api/v1/entities", post(create))
            .route("/api/v1/entities/search", get(search))
            .route("/api/v1/entities/{name}/neighbors", get(neighbors))
            .route("/api/v1/entities/{name}", delete(remove))
            .with_state(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endpoint = format!("http://{}", listener.local_addr().unwrap());
        let task = tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });
        Self {
            endpoint,
            state,
            task,
        }
    }

    fn config(&self) -> AdapterConfig {
        AdapterConfig {
            surreal_memory: Some(SurrealMemoryConfig {
                database_endpoint: format!("{}/rpc", self.endpoint),
                expected_server_version: "4.0.1".to_owned(),
                bindings: vec![SurrealMemoryBinding {
                    tenant_id: "synthetic-tenant".to_owned(),
                    profile_id: "synthetic-profile".to_owned(),
                    memory_endpoint: self.endpoint.clone(),
                    bearer_token_env: "SYNTHETIC_UNUSED_TOKEN_REFERENCE".to_owned(),
                    namespace: "synthetic_namespace".to_owned(),
                    database: "synthetic_profile".to_owned(),
                    database_username_env: "SYNTHETIC_UNUSED_USER_REFERENCE".to_owned(),
                    database_password_env: "SYNTHETIC_UNUSED_PASSWORD_REFERENCE".to_owned(),
                }],
            }),
            ..AdapterConfig::default()
        }
    }

    fn client(&self) -> MemoryClient {
        MemoryClient::new(
            &self.config().validate().unwrap(),
            "synthetic-tenant",
            "synthetic-profile",
            "synthetic-memory-test-token",
            true,
            policy(),
        )
        .unwrap()
    }
}

fn policy() -> HttpPolicy {
    HttpPolicy {
        mode: EndpointMode::SyntheticLoopback,
        timeout_ms: 1_000,
        max_request_bytes: 64 * 1024,
        max_response_bytes: 64 * 1024,
    }
}

fn input(name: &str) -> MemoryEntityInput {
    MemoryEntityInput {
        name: name.to_owned(),
        entity_type: "synthetic-evidence-projection".to_owned(),
        observations: vec!["Only synthetic reviewed words.".to_owned()],
    }
}

fn entity(input: &MemoryEntityInput) -> Value {
    json!({
        "id": null,
        "name": input.name,
        "entity_type": input.entity_type,
        "observations": input.observations,
        "embedding": [0.1, 0.2],
        "created_at": "2026-10-26T00:00:00Z",
        "updated_at": "2026-10-26T00:00:00Z"
    })
}

fn gateway_request(state: &PeerState, headers: &HeaderMap) {
    state.requests.fetch_add(1, Ordering::SeqCst);
    if headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        != Some("Bearer synthetic-memory-test-token")
    {
        state
            .gateway_missing_authorization
            .store(true, Ordering::SeqCst);
    }
}

async fn version(State(state): State<Arc<PeerState>>, headers: HeaderMap) -> String {
    state.version_requests.fetch_add(1, Ordering::SeqCst);
    if headers.contains_key("authorization") {
        state
            .version_saw_authorization
            .store(true, Ordering::SeqCst);
    }
    state.version.lock().unwrap().clone()
}

async fn create(
    State(state): State<Arc<PeerState>>,
    headers: HeaderMap,
    Json(input): Json<MemoryEntityInput>,
) -> (StatusCode, Json<Value>) {
    gateway_request(&state, &headers);
    state.writes.fetch_add(1, Ordering::SeqCst);
    let mut value = entity(&input);
    state
        .entities
        .lock()
        .unwrap()
        .insert(input.name, value.clone());
    if state.lose_create_response.load(Ordering::SeqCst) {
        return (
            StatusCode::BAD_GATEWAY,
            Json(json!({"error": "synthetic-upstream-secret-and-source"})),
        );
    }
    if state.mismatch_create_response.load(Ordering::SeqCst) {
        value["name"] = json!("foreign-synthetic-name");
    }
    (StatusCode::CREATED, Json(value))
}

async fn search(
    State(state): State<Arc<PeerState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Json<Vec<Value>> {
    gateway_request(&state, &headers);
    let name = query.get("q").cloned().unwrap_or_default();
    *state.last_query.lock().unwrap() = name.clone();
    if let Some(values) = state.search_override.lock().unwrap().clone() {
        return Json(values);
    }
    Json(
        state
            .entities
            .lock()
            .unwrap()
            .get(&name)
            .cloned()
            .into_iter()
            .collect(),
    )
}

async fn neighbors(
    State(state): State<Arc<PeerState>>,
    headers: HeaderMap,
    Path(_name): Path<String>,
    Query(_query): Query<HashMap<String, String>>,
) -> Json<Value> {
    gateway_request(&state, &headers);
    Json(state.graph.lock().unwrap().clone())
}

async fn remove(
    State(state): State<Arc<PeerState>>,
    headers: HeaderMap,
    Path(name): Path<String>,
) -> StatusCode {
    gateway_request(&state, &headers);
    state.writes.fetch_add(1, Ordering::SeqCst);
    state.entities.lock().unwrap().remove(&name);
    *state.last_delete.lock().unwrap() = name;
    StatusCode::NO_CONTENT
}

#[tokio::test]
async fn real_memory_client_version_create_reconcile_graph_and_delete_are_scoped() {
    let peer = Peer::start().await;
    let client = peer.client();
    let source = input("projection/a%?& b");
    let created = client.create_entity(&source).await.unwrap();
    assert_eq!(created.name, source.name);
    assert_eq!(created.observations, source.observations);
    assert!(client.reconcile_entity(&source).await.unwrap().is_some());
    assert_eq!(*peer.state.last_query.lock().unwrap(), source.name);
    let own_neighbor = input("own-neighbor");
    let foreign = input("foreign-tenant-node");
    *peer.state.graph.lock().unwrap() = json!({
        "entities": [entity(&source), entity(&own_neighbor), entity(&foreign)],
        "relations": [
            {"id":null,"from":source.name,"to":own_neighbor.name,"relation_type":"SUPPORTS","created_at":"2026-10-26T00:00:00Z"},
            {"id":null,"from":source.name,"to":foreign.name,"relation_type":"PRIVATE","created_at":"2026-10-26T00:00:00Z"}
        ]
    });
    let mapped = BTreeSet::from([source.name.clone(), own_neighbor.name.clone()]);
    let graph = client
        .neighborhood(&source.name, &mapped, 2, 50)
        .await
        .unwrap();
    assert_eq!(graph.entities.len(), 2);
    assert_eq!(graph.relations.len(), 1);
    assert!(
        !serde_json::to_string(&graph)
            .unwrap()
            .contains("foreign-tenant-node")
    );
    assert!(!serde_json::to_string(&graph).unwrap().contains("embedding"));
    let deleted = client.delete_entity(&source.name, &mapped).await.unwrap();
    assert!(deleted.entity_and_relations_deleted);
    assert!(!deleted.erased_everywhere);
    assert_eq!(*peer.state.last_delete.lock().unwrap(), source.name);
    assert!(client.reconcile_entity(&source).await.unwrap().is_none());
    assert!(!peer.state.version_saw_authorization.load(Ordering::SeqCst));
    assert!(
        !peer
            .state
            .gateway_missing_authorization
            .load(Ordering::SeqCst)
    );
}

#[tokio::test]
async fn wrong_observed_database_version_prevents_gateway_writes() {
    let peer = Peer::start().await;
    for refused in ["3.3.0", "4.0.0", "4.1.0-beta", "5.0.0"] {
        *peer.state.version.lock().unwrap() = format!("surrealdb-{refused}");
        let error = peer
            .client()
            .create_entity(&input("own-name"))
            .await
            .unwrap_err();
        assert_eq!(error, HttpError::VersionMismatch, "{refused}");
    }
    assert_eq!(peer.state.writes.load(Ordering::SeqCst), 0);
    assert_eq!(peer.state.requests.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn lost_create_response_stays_uncertain_and_reconciles_without_second_post() {
    let peer = Peer::start().await;
    peer.state
        .lose_create_response
        .store(true, Ordering::SeqCst);
    let client = peer.client();
    let input = input("uncertain-owned-name");
    let error = client.create_entity(&input).await.unwrap_err();
    assert!(error.uncertain());
    assert!(
        !error
            .to_string()
            .contains("synthetic-upstream-secret-and-source")
    );
    assert!(client.reconcile_entity(&input).await.unwrap().is_some());
    assert_eq!(peer.state.writes.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn exact_reconciliation_rejects_conflicts_duplicates_and_substring_only_matches() {
    let peer = Peer::start().await;
    let client = peer.client();
    let expected = input("owned-name");
    let mut conflicting = entity(&expected);
    conflicting["observations"] = json!(["different synthetic content"]);
    *peer.state.search_override.lock().unwrap() = Some(vec![conflicting]);
    assert_eq!(
        client.reconcile_entity(&expected).await.unwrap_err(),
        HttpError::IdentityMismatch
    );
    *peer.state.search_override.lock().unwrap() = Some(vec![entity(&expected), entity(&expected)]);
    assert_eq!(
        client.reconcile_entity(&expected).await.unwrap_err(),
        HttpError::IdentityMismatch
    );
    *peer.state.search_override.lock().unwrap() = Some(vec![entity(&input("prefix-owned-name"))]);
    assert!(client.reconcile_entity(&expected).await.unwrap().is_none());
    assert_eq!(peer.state.writes.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn mismatched_create_response_is_uncertain_and_not_accepted_as_own_entity() {
    let peer = Peer::start().await;
    peer.state
        .mismatch_create_response
        .store(true, Ordering::SeqCst);
    let error = peer
        .client()
        .create_entity(&input("own-name"))
        .await
        .unwrap_err();
    assert!(error.uncertain());
    assert_eq!(peer.state.writes.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn missing_isolation_wrong_scope_and_unmapped_delete_make_no_requests() {
    let peer = Peer::start().await;
    let adapters = peer.config().validate().unwrap();
    assert!(
        MemoryClient::new(
            &adapters,
            "synthetic-tenant",
            "synthetic-profile",
            "synthetic-memory-test-token",
            false,
            policy()
        )
        .is_err()
    );
    assert!(
        MemoryClient::new(
            &adapters,
            "other-tenant",
            "synthetic-profile",
            "synthetic-memory-test-token",
            true,
            policy()
        )
        .is_err()
    );
    assert!(
        MemoryClient::new(
            &adapters,
            "synthetic-tenant",
            "synthetic-profile",
            "synthetic-memory-test-token",
            true,
            HttpPolicy::default()
        )
        .is_err()
    );
    let client = peer.client();
    assert_eq!(
        client
            .delete_entity("foreign", &BTreeSet::new())
            .await
            .unwrap_err(),
        HttpError::IdentityMismatch
    );
    assert_eq!(
        client
            .neighborhood("foreign", &BTreeSet::new(), 2, 50)
            .await
            .unwrap_err(),
        HttpError::IdentityMismatch
    );
    assert_eq!(peer.state.version_requests.load(Ordering::SeqCst), 0);
    assert_eq!(peer.state.requests.load(Ordering::SeqCst), 0);
    assert_eq!(peer.state.writes.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn websocket_rpc_endpoint_probes_http_root_version_without_gateway_credentials() {
    let peer = Peer::start().await;
    let mut config = peer.config();
    config.surreal_memory.as_mut().unwrap().database_endpoint =
        format!("{}/rpc/", peer.endpoint.replacen("http://", "ws://", 1));
    let client = MemoryClient::new(
        &config.validate().unwrap(),
        "synthetic-tenant",
        "synthetic-profile",
        "synthetic-memory-test-token",
        true,
        policy(),
    )
    .unwrap();
    assert_eq!(
        client
            .verify_version()
            .await
            .unwrap()
            .observed_server_version,
        "4.0.1"
    );
    assert_eq!(peer.state.version_requests.load(Ordering::SeqCst), 1);
    assert_eq!(peer.state.requests.load(Ordering::SeqCst), 0);
    assert!(!peer.state.version_saw_authorization.load(Ordering::SeqCst));
}

#[tokio::test]
async fn unsupported_database_proxy_prefix_is_rejected_without_network_guessing() {
    let peer = Peer::start().await;
    let mut config = peer.config();
    config.surreal_memory.as_mut().unwrap().database_endpoint =
        format!("{}/database-proxy/rpc", peer.endpoint);
    assert!(
        MemoryClient::new(
            &config.validate().unwrap(),
            "synthetic-tenant",
            "synthetic-profile",
            "synthetic-memory-test-token",
            true,
            policy(),
        )
        .is_err()
    );
    assert_eq!(peer.state.version_requests.load(Ordering::SeqCst), 0);
    assert_eq!(peer.state.requests.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn revoked_host_dispatch_check_blocks_post_after_version_probe() {
    let peer = Peer::start().await;
    let state = peer.state.clone();
    let client = peer.client().with_dispatch_check(Arc::new(move || {
        assert_eq!(state.version_requests.load(Ordering::SeqCst), 1);
        Err(HttpError::InvalidRequest)
    }));
    assert_eq!(
        client
            .create_entity(&input("revoked-name"))
            .await
            .unwrap_err(),
        HttpError::InvalidRequest
    );
    assert_eq!(peer.state.version_requests.load(Ordering::SeqCst), 1);
    assert_eq!(peer.state.requests.load(Ordering::SeqCst), 0);
    assert_eq!(peer.state.writes.load(Ordering::SeqCst), 0);
}
