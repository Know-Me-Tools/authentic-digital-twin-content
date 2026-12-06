//! Read-only installed-service inventory behind explicit host-operator authorization.
use crate::{AppState, error};
use adt_core::Principal;
use axum::{
    Extension, Json,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{path::PathBuf, process::Stdio, time::Duration};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DiscoveryOperator {
    pub tenant_id: String,
    pub subject: String,
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DiscoveryOverride {
    pub kind: String,
    pub endpoint: String,
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiscoveryConfig {
    pub node_executable: PathBuf,
    pub helper_path: PathBuf,
    #[serde(default)]
    pub allowed_operators: Vec<DiscoveryOperator>,
    #[serde(default)]
    pub overrides: Vec<DiscoveryOverride>,
}
impl DiscoveryConfig {
    pub fn validate(&self) -> Result<(), &'static str> {
        if !self.node_executable.is_absolute()
            || !self.helper_path.is_absolute()
            || self.allowed_operators.len() > 128
            || self.overrides.len() > 5
            || self
                .allowed_operators
                .iter()
                .any(|o| o.tenant_id.is_empty() || o.subject.is_empty())
        {
            return Err(
                "Discovery requires absolute executable/helper paths and explicit bounded operators",
            );
        }
        Ok(())
    }
}

pub(crate) async fn inspect(
    State(state): State<AppState>,
    Extension(p): Extension<Principal>,
) -> Response {
    let Some(config) = &state.0.config.discovery else {
        return error(
            StatusCode::SERVICE_UNAVAILABLE,
            "discovery_unconfigured",
            "Read-only service discovery is not configured",
        );
    };
    if !config
        .allowed_operators
        .iter()
        .any(|o| o.tenant_id == p.tenant_id && o.subject == p.subject)
    {
        return error(
            StatusCode::FORBIDDEN,
            "discovery_forbidden",
            "Explicit host discovery permission is required",
        );
    }
    match inventory(config).await {
        Ok(value) => Json(value).into_response(),
        Err(()) => error(
            StatusCode::SERVICE_UNAVAILABLE,
            "inspection_unavailable",
            "Service inventory did not return a bounded valid receipt",
        ),
    }
}

async fn inventory(config: &DiscoveryConfig) -> Result<Value, ()> {
    // Only the fixed read-only helper can be executed; neither path nor args come from a request.
    let mut child = tokio::process::Command::new(&config.node_executable)
        .arg(&config.helper_path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(|_| ())?;
    let input = serde_json::to_vec(&json!({"overrides":config.overrides})).map_err(|_| ())?;
    let operation = async {
        let mut stdin = child.stdin.take().ok_or(())?;
        stdin.write_all(&input).await.map_err(|_| ())?;
        drop(stdin);
        let mut bytes = Vec::new();
        child
            .stdout
            .take()
            .ok_or(())?
            .take(262145)
            .read_to_end(&mut bytes)
            .await
            .map_err(|_| ())?;
        if bytes.len() > 262144 {
            return Err(());
        }
        let status = child.wait().await.map_err(|_| ())?;
        if !status.success() {
            return Err(());
        }
        let value: Value = serde_json::from_slice(&bytes).map_err(|_| ())?;
        if value["schema_version"] != 1
            || !value["candidates"].is_array()
            || !value["resolutions"].is_array()
        {
            return Err(());
        }
        Ok(value)
    };
    tokio::time::timeout(Duration::from_secs(10), operation)
        .await
        .map_err(|_| ())?
}
