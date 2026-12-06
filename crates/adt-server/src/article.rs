//! Authenticated article views share the canonical Store; this module never generates prose.
use adt_core::{ArticleDraftInput, ArticlePrepareInput, Principal};
use axum::{
    Extension, Json, Router,
    extract::{Path, State, rejection::JsonRejection},
    response::Response,
    routing::{get, post},
};
use serde_json::json;

use crate::{
    AppState, core_call,
    rest::{body, result},
};

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/profiles/{profile}/articles",
            get(list).post(prepare),
        )
        .route("/api/v1/profiles/{profile}/articles/{article}", get(packet))
        .route(
            "/api/v1/profiles/{profile}/articles/{article}/draft",
            post(submit_draft),
        )
        .route(
            "/api/v1/profiles/{profile}/articles/{article}/evaluation",
            get(evaluation),
        )
        .route(
            "/api/v1/profiles/{profile}/articles/{article}/export",
            get(export),
        )
}

async fn list(
    State(state): State<AppState>,
    Extension(principal): Extension<Principal>,
    Path(profile): Path<String>,
) -> Response {
    result(
        core_call(move || {
            state
                .0
                .store
                .list_articles(&principal, &profile)
                .map(|articles| json!({"articles": articles}))
        })
        .await,
    )
}

async fn prepare(
    State(state): State<AppState>,
    Extension(principal): Extension<Principal>,
    Path(profile): Path<String>,
    input: Result<Json<ArticlePrepareInput>, JsonRejection>,
) -> Response {
    let input = match body(input) {
        Ok(input) => input,
        Err(response) => return *response,
    };
    result(core_call(move || state.0.store.prepare_article(&principal, &profile, &input)).await)
}

async fn packet(
    State(state): State<AppState>,
    Extension(principal): Extension<Principal>,
    Path((profile, article)): Path<(String, String)>,
) -> Response {
    result(core_call(move || state.0.store.article_packet(&principal, &profile, &article)).await)
}

async fn submit_draft(
    State(state): State<AppState>,
    Extension(principal): Extension<Principal>,
    Path((profile, article)): Path<(String, String)>,
    input: Result<Json<ArticleDraftInput>, JsonRejection>,
) -> Response {
    let input = match body(input) {
        Ok(input) => input,
        Err(response) => return *response,
    };
    result(
        core_call(move || {
            state
                .0
                .store
                .submit_article_draft(&principal, &profile, &article, &input)
        })
        .await,
    )
}

async fn evaluation(
    State(state): State<AppState>,
    Extension(principal): Extension<Principal>,
    Path((profile, article)): Path<(String, String)>,
) -> Response {
    result(
        core_call(move || {
            state
                .0
                .store
                .article_evaluation(&principal, &profile, &article)
        })
        .await,
    )
}

async fn export(
    State(state): State<AppState>,
    Extension(principal): Extension<Principal>,
    Path((profile, article)): Path<(String, String)>,
) -> Response {
    result(core_call(move || state.0.store.export_article(&principal, &profile, &article)).await)
}
