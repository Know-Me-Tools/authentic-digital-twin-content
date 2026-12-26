use adt_core::{EvidenceInput, EvidencePermissionUpdateInput, Principal};
use axum::{
    Extension, Json, Router,
    body::Body,
    extract::{Path, Query, State, rejection::JsonRejection},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::{delete, get, post},
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{AppState, core_call, error, start_rebuild};

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .merge(crate::article::routes())
        .merge(crate::composition::routes())
        .route("/api/service-discovery", get(crate::discovery::inspect))
        .route(
            "/api/v1/profiles/{profile}/external-operations",
            get(external_list).post(external_admit),
        )
        .route(
            "/api/v1/profiles/{profile}/external-operations/{operation}",
            get(external_get),
        )
        .route(
            "/api/v1/profiles/{profile}/external-operations/{operation}/events",
            get(external_events),
        )
        .route(
            "/api/v1/profiles/{profile}/external-operations/{operation}/execute",
            post(external_execute),
        )
        .route(
            "/api/v1/profiles/{profile}/external-operations/{operation}/reconcile",
            post(external_reconcile),
        )
        .route(
            "/api/v1/profiles/{profile}/external-operations/{operation}/cleanup",
            post(external_cleanup),
        )
        .route(
            "/api/v1/profiles/{profile}/external-operations/{operation}/confirm-absent",
            post(external_confirm_absent),
        )
        .route(
            "/api/v1/profiles/{profile}/external-operations/{operation}/result",
            get(external_result),
        )
        .route(
            "/api/v1/profiles/{profile}/external-operations/{operation}/graph",
            get(external_graph),
        )
        .route(
            "/api/v1/profiles/{profile}/external-operations/{operation}/query",
            post(external_query),
        )
        .route("/api/v1/capabilities", get(capabilities))
        .route("/api/v1/profiles", get(profiles).post(create_profile))
        .route("/api/v1/profiles/{profile}", get(profile))
        .route(
            "/api/v1/profiles/{profile}/evidence",
            get(evidence).post(add_evidence),
        )
        .route(
            "/api/v1/profiles/{profile}/evidence/{evidence}",
            delete(delete_evidence),
        )
        .route(
            "/api/v1/profiles/{profile}/evidence/{evidence}/permissions",
            post(update_evidence_permissions),
        )
        .route(
            "/api/v1/profiles/{profile}/jobs",
            get(jobs).post(create_job),
        )
        .route("/api/v1/profiles/{profile}/jobs/{job}", get(job))
        .route("/api/v1/profiles/{profile}/jobs/{job}/events", get(events))
}

pub(crate) fn result<T: serde::Serialize>(value: Result<T, adt_core::Error>) -> Response {
    match value {
        Ok(value) => Json(value).into_response(),
        Err(failure) => {
            let status = match failure {
                adt_core::Error::Validation(_) => StatusCode::BAD_REQUEST,
                adt_core::Error::NotFound | adt_core::Error::Forbidden => StatusCode::NOT_FOUND,
                adt_core::Error::Conflict => StatusCode::CONFLICT,
                adt_core::Error::Storage | adt_core::Error::Locked => {
                    StatusCode::SERVICE_UNAVAILABLE
                }
            };
            error(status, failure.code(), failure.message())
        }
    }
}

pub(crate) fn body<T>(input: Result<Json<T>, JsonRejection>) -> Result<T, Box<Response>> {
    input.map(|Json(value)| value).map_err(|_| {
        Box::new(error(
            StatusCode::BAD_REQUEST,
            "invalid_json",
            "Request body does not match the operation schema",
        ))
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CreateProfile {
    name: String,
    description: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CreateJob {
    kind: String,
    expected_version: Option<u64>,
}
#[derive(Deserialize, Default)]
struct Cursor {
    #[serde(default)]
    after: u64,
}

async fn capabilities(State(state): State<AppState>) -> Json<Value> {
    Json(state.0.capabilities.clone())
}
async fn profiles(State(state): State<AppState>, Extension(p): Extension<Principal>) -> Response {
    result(
        core_call(move || {
            state
                .0
                .store
                .list_profiles(&p)
                .map(|profiles| json!({"profiles":profiles}))
        })
        .await,
    )
}
async fn create_profile(
    State(state): State<AppState>,
    Extension(p): Extension<Principal>,
    input: Result<Json<CreateProfile>, JsonRejection>,
) -> Response {
    let input = match body(input) {
        Ok(value) => value,
        Err(response) => return *response,
    };
    result(
        core_call(move || {
            state
                .0
                .store
                .create_profile(&p, input.name, input.description)
        })
        .await,
    )
}
async fn profile(
    State(state): State<AppState>,
    Extension(p): Extension<Principal>,
    Path(id): Path<String>,
) -> Response {
    result(core_call(move || state.0.store.get_profile(&p, &id)).await)
}
async fn evidence(
    State(state): State<AppState>,
    Extension(p): Extension<Principal>,
    Path(id): Path<String>,
) -> Response {
    result(core_call(move || state.0.store.evidence_snapshot(&p, &id)).await)
}
async fn add_evidence(
    State(state): State<AppState>,
    Extension(p): Extension<Principal>,
    Path(id): Path<String>,
    input: Result<Json<EvidenceInput>, JsonRejection>,
) -> Response {
    let input = match body(input) {
        Ok(value) => value,
        Err(response) => return *response,
    };
    result(core_call(move || state.0.store.add_evidence(&p, &id, &input)).await)
}
async fn delete_evidence(
    State(state): State<AppState>,
    Extension(p): Extension<Principal>,
    Path((profile, evidence)): Path<(String, String)>,
) -> Response {
    result(core_call(move || state.0.store.delete_evidence(&p, &profile, &evidence)).await)
}
async fn update_evidence_permissions(
    State(state): State<AppState>,
    Extension(p): Extension<Principal>,
    Path((profile, evidence)): Path<(String, String)>,
    input: Result<Json<EvidencePermissionUpdateInput>, JsonRejection>,
) -> Response {
    let input = match body(input) {
        Ok(value) => value,
        Err(response) => return *response,
    };
    result(
        core_call(move || {
            state
                .0
                .store
                .update_evidence_permissions(&p, &profile, &evidence, &input)
        })
        .await,
    )
}
async fn jobs(
    State(state): State<AppState>,
    Extension(p): Extension<Principal>,
    Path(id): Path<String>,
) -> Response {
    result(
        core_call(move || {
            state
                .0
                .store
                .list_jobs(&p, &id)
                .map(|jobs| json!({"jobs":jobs}))
        })
        .await,
    )
}
async fn create_job(
    State(state): State<AppState>,
    Extension(p): Extension<Principal>,
    Path(id): Path<String>,
    input: Result<Json<CreateJob>, JsonRejection>,
) -> Response {
    let input = match body(input) {
        Ok(value) => value,
        Err(response) => return *response,
    };
    if input.kind != "rebuild" {
        return error(
            StatusCode::BAD_REQUEST,
            "validation",
            "Only the local rebuild job is available",
        );
    }
    let store = state.0.store.clone();
    let principal = p.clone();
    let profile = id.clone();
    let accepted =
        core_call(move || store.enqueue_rebuild(&principal, &profile, input.expected_version))
            .await;
    if let Ok(job) = &accepted {
        start_rebuild(state.0.store.clone(), p, id, job.id.clone());
    }
    result(accepted)
}
async fn job(
    State(state): State<AppState>,
    Extension(p): Extension<Principal>,
    Path((profile, job)): Path<(String, String)>,
) -> Response {
    result(core_call(move || state.0.store.get_job(&p, &profile, &job)).await)
}
async fn events(
    State(state): State<AppState>,
    Extension(p): Extension<Principal>,
    Path((profile, job)): Path<(String, String)>,
    cursor: Result<Query<Cursor>, axum::extract::rejection::QueryRejection>,
) -> Response {
    let after = match cursor {
        Ok(Query(cursor)) => cursor.after,
        Err(_) => {
            return error(
                StatusCode::BAD_REQUEST,
                "validation",
                "Invalid event cursor",
            );
        }
    };
    result(core_call(move || state.0.store.job_events(&p, &profile, &job, after)).await)
}

pub(crate) async fn admin_index(State(state): State<AppState>) -> Response {
    serve_asset(&state, "index.html").await
}
pub(crate) async fn admin_asset(
    State(state): State<AppState>,
    Path(path): Path<String>,
) -> Response {
    serve_asset(&state, &path).await
}
pub(crate) async fn asset(State(state): State<AppState>, Path(path): Path<String>) -> Response {
    serve_asset(&state, &format!("assets/{path}")).await
}

async fn serve_asset(state: &AppState, path: &str) -> Response {
    let Some(root) = &state.0.config.admin_root else {
        return error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Admin assets are not configured",
        );
    };
    // Static asset paths are a real filesystem trust boundary, including symlinks.
    if path.split('/').any(|part| {
        part.is_empty() || part == "." || part == ".." || part.contains('\\') || part.contains(':')
    }) {
        return error(StatusCode::NOT_FOUND, "not_found", "Asset is unavailable");
    }
    let (Ok(root), Ok(file)) = (
        tokio::fs::canonicalize(root).await,
        tokio::fs::canonicalize(root.join(path)).await,
    ) else {
        return error(StatusCode::NOT_FOUND, "not_found", "Asset is unavailable");
    };
    if !file.starts_with(&root) {
        return error(StatusCode::NOT_FOUND, "not_found", "Asset is unavailable");
    }
    let content_type = match file.extension().and_then(|s| s.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("ico") => "image/x-icon",
        Some("woff2") => "font/woff2",
        _ => return error(StatusCode::NOT_FOUND, "not_found", "Asset is unavailable"),
    };
    match tokio::fs::read(file).await {
        Ok(bytes) => ([(header::CONTENT_TYPE, content_type), (header::CONTENT_SECURITY_POLICY, "default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; connect-src 'self'; frame-ancestors 'none'; base-uri 'self'")], Body::from(bytes)).into_response(),
        Err(_) => error(StatusCode::NOT_FOUND, "not_found", "Asset is unavailable"),
    }
}

async fn external_list(
    State(state): State<AppState>,
    Extension(p): Extension<Principal>,
    Path(profile): Path<String>,
) -> Response {
    result(
        core_call(move || {
            state
                .0
                .store
                .list_external(&p, &profile)
                .map(|operations| json!({"operations":operations}))
        })
        .await,
    )
}
async fn external_get(
    State(state): State<AppState>,
    Extension(p): Extension<Principal>,
    Path((profile, id)): Path<(String, String)>,
) -> Response {
    result(core_call(move || state.0.store.get_external(&p, &profile, &id)).await)
}
async fn external_admit(
    State(state): State<AppState>,
    Extension(p): Extension<Principal>,
    Path(profile): Path<String>,
    input: Result<Json<adt_core::ExternalRequest>, JsonRejection>,
) -> Response {
    let input = match body(input) {
        Ok(v) => v,
        Err(r) => return *r,
    };
    result(core_call(move || state.0.external.admit(&p, &profile, &input)).await)
}
async fn external_events(
    State(state): State<AppState>,
    Extension(p): Extension<Principal>,
    Path((profile, id)): Path<(String, String)>,
    cursor: Result<Query<Cursor>, axum::extract::rejection::QueryRejection>,
) -> Response {
    let after = match cursor {
        Ok(Query(c)) => c.after,
        Err(_) => {
            return error(
                StatusCode::BAD_REQUEST,
                "validation",
                "Invalid event cursor",
            );
        }
    };
    result(core_call(move || state.0.store.external_events(&p, &profile, &id, after)).await)
}
async fn external_execute(
    State(state): State<AppState>,
    Extension(p): Extension<Principal>,
    Path((profile, id)): Path<(String, String)>,
) -> Response {
    result(state.0.external.execute(&p, &profile, &id).await)
}
async fn external_reconcile(
    State(state): State<AppState>,
    Extension(p): Extension<Principal>,
    Path((profile, id)): Path<(String, String)>,
) -> Response {
    result(state.0.external.reconcile(&p, &profile, &id).await)
}
async fn external_cleanup(
    State(state): State<AppState>,
    Extension(p): Extension<Principal>,
    Path((profile, id)): Path<(String, String)>,
) -> Response {
    result(state.0.external.cleanup(&p, &profile, &id).await)
}
async fn external_confirm_absent(
    State(state): State<AppState>,
    Extension(p): Extension<Principal>,
    Path((profile, id)): Path<(String, String)>,
) -> Response {
    result(core_call(move || state.0.store.confirm_external_absent(&p, &profile, &id)).await)
}
async fn external_result(
    State(state): State<AppState>,
    Extension(p): Extension<Principal>,
    Path((profile, id)): Path<(String, String)>,
) -> Response {
    result(core_call(move || state.0.store.external_result(&p, &profile, &id)).await)
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ExternalQuery {
    query: String,
}
async fn external_query(
    State(state): State<AppState>,
    Extension(p): Extension<Principal>,
    Path((profile, id)): Path<(String, String)>,
    input: Result<Json<ExternalQuery>, JsonRejection>,
) -> Response {
    let input = match body(input) {
        Ok(v) => v,
        Err(r) => return *r,
    };
    result(
        state
            .0
            .external
            .edgequake_query(&p, &profile, &id, &input.query)
            .await,
    )
}
async fn external_graph(
    State(state): State<AppState>,
    Extension(p): Extension<Principal>,
    Path((profile, id)): Path<(String, String)>,
) -> Response {
    result(state.0.external.graph(&p, &profile, &id).await)
}
