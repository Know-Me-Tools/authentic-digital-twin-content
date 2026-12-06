mod article;
mod composition;
mod config;
mod discovery;
mod execution;
mod mcp;
mod persistence;
mod rest;

pub use composition::{CompositionConfig, CompositionGrant};
pub use config::{ServerConfig, TokenPrincipal, sha256};
pub use discovery::{DiscoveryConfig, DiscoveryOperator, DiscoveryOverride};
pub use execution::{ExecutionConfig, ExecutionGrant};

use adt_core::{Principal, Store};
use axum::{
    Router,
    body::Body,
    extract::{DefaultBodyLimit, Request, State},
    http::{StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{any, get},
};
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
};
use serde_json::{Value, json};
use std::{collections::HashMap, io, sync::Arc};
use tower::ServiceExt;

const MAX_BODY: usize = 2 * 1024 * 1024;
type McpService = StreamableHttpService<mcp::TwinMcp, LocalSessionManager>;

struct ScopedMcp {
    service: McpService,
    persistence: Arc<persistence::MetadataStore>,
}

#[derive(Clone)]
pub(crate) struct AppState(Arc<AppInner>);
struct AppInner {
    store: Store,
    external: execution::ExternalHost,
    composition: composition::CompositionHost,
    config: ServerConfig,
    capabilities: Value,
    mcp: HashMap<String, ScopedMcp>,
}

/// Open one explicit data root and build the real HTTP application.
/// Configuration validation never reads credential environments or contacts adapters.
pub async fn application(
    config: ServerConfig,
) -> Result<Router, Box<dyn std::error::Error + Send + Sync>> {
    config.validate().map_err(io::Error::other)?;
    let adapters = config.adapters.validate()?;
    let mut capabilities = serde_json::to_value(adapters.capabilities())?;
    capabilities["version"] = json!(env!("CARGO_PKG_VERSION"));
    let projection_names = capabilities["adapters"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|entry| entry["status"] == "configured_unverified")
        .filter_map(|entry| entry["name"].as_str().map(str::to_owned))
        .collect();
    let store = Store::open_with_projections(&config.data_root, projection_names)?;
    let external = execution::ExternalHost::new(
        store.clone(),
        config.execution.clone(),
        config.adapters.clone(),
    );
    let composition = composition::CompositionHost::new(store.clone(), config.composition.clone());
    capabilities["external_execution"] = json!({"enabled":config.execution.enabled,"authorization":"per_profile_grant","restart":"read_only_reconciliation","result_delivery":"authenticated_rest_only"});
    capabilities["article_workflow"] = json!({
        "status":"local",
        "operations":["prepare","composition_preview","compose","import_draft","evaluate","export"],
        "generation": if config.composition.enabled { "configured_unverified" } else { "disabled" },
        "content_delivery":"authenticated_rest_only",
        "mcp_delivery":"metadata_only",
        "human_voice_verdict":"pending"
    });
    capabilities["generation"]["reason"] = json!(
        "UAR executor is implemented; execution requires explicit profile grants, credentials and runtime identity verification. Configuration alone is not a live connection receipt."
    );
    let mut services = HashMap::new();
    for entry in &config.principals {
        let key = config::scope_key(&entry.principal);
        if services.contains_key(&key) {
            continue;
        }
        let persistence = Arc::new(
            persistence::MetadataStore::open(config.data_root.join("transport").join(&key)).await?,
        );
        let manager =
            Arc::new(LocalSessionManager::default().with_event_store(persistence.clone()));
        let mut transport_config = StreamableHttpServerConfig::default()
            .with_legacy_session_mode(true)
            .with_json_response(false)
            .with_allowed_hosts(config.allowed_hosts.clone())
            .with_allowed_origins(config.allowed_origins.clone())
            .enforce_origin_validation()
            .with_max_request_body_bytes(MAX_BODY);
        transport_config.session_store = Some(persistence.clone());
        let handler = mcp::TwinMcp::new(
            store.clone(),
            entry.principal.clone(),
            capabilities.clone(),
            external.clone(),
        );
        let service =
            StreamableHttpService::new(move || Ok(handler.clone()), manager, transport_config);
        services.insert(
            key,
            ScopedMcp {
                service,
                persistence,
            },
        );
    }
    // Only queued local work with a currently configured authorized principal is resumed.
    // Core marks interrupted running work blocked instead of guessing it completed.
    for entry in &config.principals {
        let store = store.clone();
        let principal = entry.principal.clone();
        tokio::task::spawn_blocking(move || {
            if let Ok(profiles) = store.list_profiles(&principal) {
                for profile in profiles {
                    if let Ok(jobs) = store.list_jobs(&principal, &profile.id) {
                        for job in jobs {
                            if job.status == adt_core::JobStatus::Queued {
                                let _ = store.run_rebuild(&principal, &profile.id, &job.id);
                            }
                        }
                    }
                }
            }
        });
    }
    let state = AppState(Arc::new(AppInner {
        store,
        external,
        composition,
        config,
        capabilities,
        mcp: services,
    }));
    let protected = rest::routes()
        .route("/mcp", any(mcp_endpoint))
        .layer(middleware::from_fn_with_state(state.clone(), authenticate));
    Ok(Router::new()
        .merge(protected)
        .route("/", get(rest::admin_index))
        .route("/admin", get(rest::admin_index))
        .route("/admin/{*path}", get(rest::admin_asset))
        .route("/assets/{*path}", get(rest::asset))
        .layer(DefaultBodyLimit::max(MAX_BODY))
        .layer(middleware::from_fn_with_state(state.clone(), boundary))
        .with_state(state))
}

pub(crate) fn error(status: StatusCode, code: &str, message: &str) -> Response {
    (
        status,
        axum::Json(json!({"error":{"code":code,"message":message}})),
    )
        .into_response()
}

async fn boundary(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let host = request
        .headers()
        .get(header::HOST)
        .and_then(|s| s.to_str().ok());
    if !host.is_some_and(|host| {
        state
            .0
            .config
            .allowed_hosts
            .iter()
            .any(|allowed| allowed == host)
    }) {
        return error(
            StatusCode::FORBIDDEN,
            "untrusted_host",
            "Host is not allowed",
        );
    }
    if let Some(origin) = request.headers().get(header::ORIGIN)
        && !origin.to_str().ok().is_some_and(|origin| {
            state
                .0
                .config
                .allowed_origins
                .iter()
                .any(|allowed| allowed == origin)
        })
    {
        return error(
            StatusCode::FORBIDDEN,
            "untrusted_origin",
            "Origin is not allowed",
        );
    }
    let mut response = next.run(request).await;
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        header::HeaderValue::from_static("no-store"),
    );
    response.headers_mut().insert(
        header::X_CONTENT_TYPE_OPTIONS,
        header::HeaderValue::from_static("nosniff"),
    );
    response
}

async fn authenticate(State(state): State<AppState>, mut request: Request, next: Next) -> Response {
    let principal = config::authenticate(
        &state.0.config.principals,
        request
            .headers()
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok()),
    );
    let Some(principal) = principal else {
        return error(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "A valid bearer credential is required",
        );
    };
    request.extensions_mut().insert(principal);
    next.run(request).await
}

async fn mcp_endpoint(State(state): State<AppState>, request: Request) -> Response {
    let Some(principal) = request.extensions().get::<Principal>() else {
        return error(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "A valid bearer credential is required",
        );
    };
    let Some(scoped) = state.0.mcp.get(&config::scope_key(principal)) else {
        return error(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "Credential scope is unavailable",
        );
    };
    // Check durable ownership before the SDK can restore or replay anything.
    if let Some(id) = request.headers().get("mcp-session-id") {
        let owned = match id.to_str() {
            Ok(id) => scoped.persistence.owns_session(id).await,
            Err(_) => false,
        };
        if !owned {
            return error(StatusCode::NOT_FOUND, "not_found", "Session is unavailable");
        }
    }
    if let Some(id) = request.headers().get("last-event-id") {
        let owned = match id.to_str() {
            Ok(id) => scoped.persistence.owns_event(id).await,
            Err(_) => false,
        };
        if !owned {
            return error(
                StatusCode::NOT_FOUND,
                "not_found",
                "Event cursor is unavailable",
            );
        }
    }
    match scoped.service.clone().oneshot(request).await {
        Ok(response) => response.map(Body::new),
        Err(never) => match never {},
    }
}

pub(crate) async fn core_call<T: Send + 'static>(
    operation: impl FnOnce() -> Result<T, adt_core::Error> + Send + 'static,
) -> Result<T, adt_core::Error> {
    tokio::task::spawn_blocking(operation)
        .await
        .map_err(|_| adt_core::Error::Storage)?
}

pub(crate) fn start_rebuild(
    store: Store,
    principal: Principal,
    profile_id: String,
    job_id: String,
) {
    tokio::task::spawn_blocking(move || {
        // Core persists transitions and reconciles interrupted work on reopen.
        // Failure details are retrieved from the durable job, not an ephemeral stream.
        let _ = store.run_rebuild(&principal, &profile_id, &job_id);
    });
}
