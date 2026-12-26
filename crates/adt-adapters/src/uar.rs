//! Executable owner/workspace-scoped UAR client for the inspected 1.1.1, 1.3.0 and 1.4.0-rc API contracts.
//! Document operations need no team; team, task and attempt operations need the team execution capability.
//! Runtime version matching is mandatory; source inspection and local fixtures do not certify a live service.

use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use url::Url;

use crate::http::{BoundedHttpClient, HttpError, HttpPolicy, Method, RequestEffect};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UarClientConfig {
    pub endpoint: String,
    pub expected_version: String,
    pub instance_id: String,
    pub owner_id: String,
    /// Owner on ingestion jobs, which can carry an issuer that `owner_id` lacks.
    pub document_owner_id: String,
    pub workspace_id: String,
    pub team_id: Option<String>,
    pub knowledge_base_id: String,
    pub http: HttpPolicy,
}

/// No Debug: the transport holds an explicitly supplied credential.
#[derive(Clone)]
pub struct UarClient {
    config: UarClientConfig,
    http: BoundedHttpClient,
    dispatch_check: Option<DispatchCheck>,
    attempt_identity: Option<(String, String)>,
}

type DispatchCheck = Arc<dyn Fn() -> Result<(), HttpError> + Send + Sync>;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UarIdentity {
    pub version: String,
    pub instance_id: String,
    pub owner_id: String,
}

#[derive(Deserialize)]
struct Capabilities {
    uar_version: String,
    instance: Instance,
    endpoints: Endpoints,
    authentication: Authentication,
    capabilities: Vec<String>,
    #[serde(rename = "bindingOwnerId")]
    binding_owner_id: Option<String>,
}
#[derive(Deserialize)]
struct Instance {
    id: String,
    profile: String,
}
#[derive(Deserialize)]
struct Endpoints {
    runtime: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Authentication {
    principal_mode: String,
}
#[derive(Deserialize)]
struct KnowledgeBase {
    id: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct UarDocument {
    pub id: String,
    pub kb_id: String,
    pub filename: String,
    pub status: String,
    pub chunk_count: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UarIngestion {
    pub owner_id: String,
    pub document_id: String,
    pub kb_id: String,
    pub generation: String,
    pub state: String,
    pub attempts: u32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct UarSearchResult {
    pub content: String,
    pub score: f32,
    pub metadata: Value,
    pub document_id: Option<String>,
}
#[derive(Deserialize)]
struct SearchResponse {
    results: Vec<UarSearchResult>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UarTeam {
    pub id: String,
    pub owner_id: String,
    pub workspace_id: String,
    pub revision: u64,
    pub members: Vec<UarMember>,
    pub tasks: Vec<UarTask>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UarMember {
    pub id: String,
    pub role: String,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UarTask {
    pub id: String,
    pub role: String,
    pub revision: u64,
    pub status: String,
    pub output: Option<Value>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UarAttempt {
    pub id: String,
    pub run_id: String,
    pub owner_id: String,
    pub workspace_id: String,
    pub team_id: String,
    pub task_id: String,
    pub member_id: String,
    pub status: String,
    pub execution_outcome: Option<String>,
    pub effect_disposition: String,
    pub accounting_state: String,
    pub output: Option<Value>,
}

impl UarAttempt {
    /// The host must additionally validate its output schema/citations and current corpus version.
    pub fn confirmed_output(&self) -> Option<&Value> {
        (self.status == "succeeded"
            && self.execution_outcome.as_deref() == Some("succeeded")
            && self.effect_disposition == "confirmed")
            .then_some(self.output.as_ref())
            .flatten()
    }
}

#[derive(Deserialize)]
struct ExecutionSummary {
    attempts: Vec<UarAttempt>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UarArtifact {
    pub id: String,
    pub owner_id: String,
    pub workspace_id: String,
    pub team_id: String,
    pub task_id: String,
    pub member_id: String,
    pub attempt_id: String,
    pub content: Value,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UarCreateTask {
    pub command_id: String,
    pub task_id: String,
    pub expected_team_revision: u64,
    pub title: String,
    pub role: String,
    pub input: Value,
    pub output_contract: Value,
    #[serde(default)]
    pub depends_on: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UarReservation {
    pub tokens: u64,
    pub cost_microunits: u64,
    pub elapsed_seconds: u64,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UarAdmitTask {
    pub command_id: String,
    pub expected_team_revision: u64,
    pub expected_task_revision: u64,
    pub member_id: String,
    pub reservation: UarReservation,
    #[serde(default)]
    pub context_artifact_ids: Vec<String>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UarControl {
    pub command_id: String,
    pub expected_team_revision: u64,
    pub reason: String,
}

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 512
        && value.trim() == value
        && !value.chars().any(char::is_control)
        && !matches!(value, "." | "..")
}

fn require_capability(value: &Capabilities, required: &str) -> Result<(), HttpError> {
    if value.capabilities.iter().any(|name| name == required) {
        Ok(())
    } else {
        Err(HttpError::UnsupportedStatus)
    }
}

fn canonical_endpoint(value: &str) -> Result<String, HttpError> {
    let parsed = Url::parse(value).map_err(|_| HttpError::IdentityMismatch)?;
    if !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.query().is_some()
        || parsed.fragment().is_some()
    {
        return Err(HttpError::IdentityMismatch);
    }
    Ok(parsed.as_str().trim_end_matches('/').to_owned())
}

impl UarClient {
    pub fn new(config: UarClientConfig, bearer: Option<&str>) -> Result<Self, HttpError> {
        if [
            &config.expected_version,
            &config.instance_id,
            &config.owner_id,
            &config.document_owner_id,
            &config.workspace_id,
            &config.knowledge_base_id,
        ]
        .into_iter()
        .chain(&config.team_id)
        .any(|value| !valid_id(value))
        {
            return Err(HttpError::InvalidConfiguration);
        }
        let http = BoundedHttpClient::new(&config.endpoint, bearer, config.http.clone())?;
        Ok(Self {
            config,
            http,
            dispatch_check: None,
            attempt_identity: None,
        })
    }

    /// Rechecks host-owned consent/version after awaited preflight, before source-bearing dispatch.
    pub fn with_dispatch_check(
        mut self,
        check: Arc<dyn Fn() -> Result<(), HttpError> + Send + Sync>,
    ) -> Self {
        self.dispatch_check = Some(check);
        self
    }

    /// Pins the admitted member and run for subsequent attempt and cleanup receipts.
    pub fn with_attempt_identity(mut self, member_id: String, run_id: String) -> Self {
        self.attempt_identity = Some((member_id, run_id));
        self
    }

    fn check_dispatch(&self) -> Result<(), HttpError> {
        if let Some(check) = &self.dispatch_check {
            check()?;
        }
        Ok(())
    }

    fn headers(&self) -> [(&str, &str); 1] {
        [("x-uar-workspace-id", self.config.workspace_id.as_str())]
    }

    fn team_id(&self) -> Result<&str, HttpError> {
        self.config
            .team_id
            .as_deref()
            .ok_or(HttpError::InvalidConfiguration)
    }

    fn check_capabilities(&self, value: &Capabilities) -> Result<(), HttpError> {
        if value.uar_version != self.config.expected_version {
            return Err(HttpError::VersionMismatch);
        }
        if value.instance.id != self.config.instance_id
            || value.instance.profile != "uar.service-instance/1"
            || value.authentication.principal_mode != "token-subject"
            || canonical_endpoint(&value.endpoints.runtime)?
                != canonical_endpoint(&self.config.endpoint)?
        {
            return Err(HttpError::IdentityMismatch);
        }
        require_capability(value, "service_instance_placement_v1")
    }

    fn check_team(&self, team: &UarTeam) -> Result<(), HttpError> {
        if team.id != self.team_id()?
            || team.owner_id != self.config.owner_id
            || team.workspace_id != self.config.workspace_id
        {
            return Err(HttpError::IdentityMismatch);
        }
        if team.members.len() > 1024 || team.tasks.len() > 10_000 {
            return Err(HttpError::InvalidResponse { uncertain: false });
        }
        Ok(())
    }

    async fn bound_team(&self) -> Result<UarTeam, HttpError> {
        let team: UarTeam = self
            .http
            .json(
                Method::GET,
                &[
                    "api",
                    "v1",
                    "collaboration",
                    "team-instances",
                    self.team_id()?,
                ],
                &self.headers(),
                None,
                200,
                RequestEffect::Read,
            )
            .await?;
        self.check_team(&team)?;
        Ok(team)
    }

    /// Check the bound instance, owner and knowledge base for document operations.
    pub async fn verify_documents(&self) -> Result<UarIdentity, HttpError> {
        let (runtime, _) = self.verify_instance().await?;
        self.verify_knowledge_base().await?;
        Ok(self.identity(runtime))
    }

    /// Check everything document operations need, plus team execution and the bound team.
    pub async fn verify(&self) -> Result<UarIdentity, HttpError> {
        self.team_id()?;
        let (runtime, collaboration) = self.verify_instance().await?;
        for value in [&runtime, &collaboration] {
            require_capability(value, "collaboration_team_execution_v1")?;
        }
        self.bound_team().await?;
        self.verify_knowledge_base().await?;
        Ok(self.identity(runtime))
    }

    fn identity(&self, capabilities: Capabilities) -> UarIdentity {
        UarIdentity {
            version: capabilities.uar_version,
            instance_id: capabilities.instance.id,
            owner_id: self.config.owner_id.clone(),
        }
    }

    async fn verify_instance(&self) -> Result<(Capabilities, Capabilities), HttpError> {
        let capabilities: Capabilities = self
            .http
            .json(
                Method::GET,
                &["api", "uar", "capabilities"],
                &self.headers(),
                None,
                200,
                RequestEffect::Read,
            )
            .await?;
        self.check_capabilities(&capabilities)?;
        let collaboration: Capabilities = self
            .http
            .json(
                Method::GET,
                &["api", "v1", "collaboration", "capabilities"],
                &self.headers(),
                None,
                200,
                RequestEffect::Read,
            )
            .await?;
        self.check_capabilities(&collaboration)?;
        if collaboration.binding_owner_id.as_deref() != Some(self.config.owner_id.as_str()) {
            return Err(HttpError::IdentityMismatch);
        }
        Ok((capabilities, collaboration))
    }

    async fn verify_knowledge_base(&self) -> Result<(), HttpError> {
        let kb: KnowledgeBase = self
            .http
            .json(
                Method::GET,
                &[
                    "api",
                    "uar",
                    "knowledge-bases",
                    &self.config.knowledge_base_id,
                ],
                &self.headers(),
                None,
                200,
                RequestEffect::Read,
            )
            .await?;
        if kb.id != self.config.knowledge_base_id {
            return Err(HttpError::IdentityMismatch);
        }
        Ok(())
    }

    pub async fn team(&self) -> Result<UarTeam, HttpError> {
        self.verify().await?;
        self.bound_team().await
    }

    pub async fn task(&self, task_id: &str) -> Result<UarTask, HttpError> {
        if !valid_id(task_id) {
            return Err(HttpError::InvalidRequest);
        }
        self.verify().await?;
        let task: UarTask = self
            .http
            .json(
                Method::GET,
                &[
                    "api",
                    "v1",
                    "collaboration",
                    "team-instances",
                    self.team_id()?,
                    "tasks",
                    task_id,
                ],
                &self.headers(),
                None,
                200,
                RequestEffect::Read,
            )
            .await?;
        if task.id != task_id {
            return Err(HttpError::IdentityMismatch);
        }
        Ok(task)
    }

    pub async fn upload(&self, filename: &str, bytes: &[u8]) -> Result<UarDocument, HttpError> {
        self.verify_documents().await?;
        self.check_dispatch()?;
        let document: UarDocument = self
            .http
            .multipart_file(
                &[
                    "api",
                    "uar",
                    "knowledge-bases",
                    &self.config.knowledge_base_id,
                    "documents",
                ],
                &self.headers(),
                filename,
                bytes,
            )
            .await?;
        if !valid_id(&document.id)
            || document.kb_id != self.config.knowledge_base_id
            || document.filename != filename
            || !matches!(
                document.status.as_str(),
                "pending" | "processing" | "indexed" | "failed"
            )
        {
            return Err(HttpError::InvalidResponse { uncertain: true });
        }
        Ok(document)
    }

    pub async fn ingestion(&self, document_id: &str) -> Result<UarIngestion, HttpError> {
        if !valid_id(document_id) {
            return Err(HttpError::InvalidRequest);
        }
        self.verify_documents().await?;
        let job: UarIngestion = self
            .http
            .json(
                Method::GET,
                &[
                    "api",
                    "uar",
                    "knowledge-bases",
                    &self.config.knowledge_base_id,
                    "documents",
                    document_id,
                    "ingestion",
                ],
                &self.headers(),
                None,
                200,
                RequestEffect::Read,
            )
            .await?;
        if job.owner_id != self.config.document_owner_id
            || job.document_id != document_id
            || job.kb_id != self.config.knowledge_base_id
            || !valid_id(&job.generation)
        {
            return Err(HttpError::IdentityMismatch);
        }
        if !matches!(
            job.state.as_str(),
            "pending" | "processing" | "retryable" | "failed" | "indexed"
        ) {
            return Err(HttpError::UnsupportedStatus);
        }
        Ok(job)
    }

    pub async fn search(
        &self,
        query: &str,
        limit: usize,
        min_score: f32,
    ) -> Result<Vec<UarSearchResult>, HttpError> {
        if query.is_empty()
            || query.len() > 8192
            || limit == 0
            || limit > 100
            || !min_score.is_finite()
            || !(0.0..=1.0).contains(&min_score)
        {
            return Err(HttpError::InvalidRequest);
        }
        self.verify_documents().await?;
        self.check_dispatch()?;
        let response: SearchResponse = self
            .http
            .json(
                Method::POST,
                &[
                    "api",
                    "uar",
                    "knowledge-bases",
                    &self.config.knowledge_base_id,
                    "search",
                ],
                &self.headers(),
                Some(&json!({"query":query,"limit":limit,"min_score":min_score})),
                200,
                RequestEffect::Read,
            )
            .await?;
        if response.results.len() > limit
            || response
                .results
                .iter()
                .any(|result| !result.score.is_finite())
        {
            return Err(HttpError::InvalidResponse { uncertain: false });
        }
        // Document eligibility and corpus-version checks belong to the canonical host.
        Ok(response.results)
    }

    pub async fn delete_document(&self, document_id: &str) -> Result<(), HttpError> {
        if !valid_id(document_id) {
            return Err(HttpError::InvalidRequest);
        }
        self.verify_documents().await?;
        self.http
            .empty(
                Method::DELETE,
                &[
                    "api",
                    "uar",
                    "knowledge-bases",
                    &self.config.knowledge_base_id,
                    "documents",
                    document_id,
                ],
                &self.headers(),
                None,
                204,
                RequestEffect::Write,
            )
            .await
    }

    /// Sends the exact immutable JSON bytes committed by the host.
    pub async fn create_task(&self, body: &[u8]) -> Result<UarTeam, HttpError> {
        if body.len() > self.config.http.max_request_bytes {
            return Err(HttpError::InvalidRequest);
        }
        let request: UarCreateTask =
            serde_json::from_slice(body).map_err(|_| HttpError::InvalidRequest)?;
        if !valid_id(&request.command_id)
            || !valid_id(&request.task_id)
            || !valid_id(&request.role)
            || request.title.trim().is_empty()
            || request.title.len() > 4096
            || request.depends_on.len() > 100
            || request.depends_on.iter().any(|id| !valid_id(id))
        {
            return Err(HttpError::InvalidRequest);
        }
        self.verify().await?;
        self.check_dispatch()?;
        let team: UarTeam = self
            .http
            .json_bytes(
                Method::POST,
                &[
                    "api",
                    "v1",
                    "collaboration",
                    "team-instances",
                    self.team_id()?,
                    "tasks",
                ],
                &self.headers(),
                Some(body),
                201,
                RequestEffect::Write,
            )
            .await?;
        if self.check_team(&team).is_err()
            || team
                .tasks
                .iter()
                .filter(|task| task.id == request.task_id && task.role == request.role)
                .count()
                != 1
        {
            return Err(HttpError::InvalidResponse { uncertain: true });
        }
        Ok(team)
    }

    pub async fn admit_task(&self, task_id: &str, body: &[u8]) -> Result<UarAttempt, HttpError> {
        if body.len() > self.config.http.max_request_bytes {
            return Err(HttpError::InvalidRequest);
        }
        let request: UarAdmitTask =
            serde_json::from_slice(body).map_err(|_| HttpError::InvalidRequest)?;
        if !valid_id(task_id)
            || !valid_id(&request.command_id)
            || !valid_id(&request.member_id)
            || request.reservation.tokens == 0
            || request.reservation.elapsed_seconds == 0
            || request.context_artifact_ids.len() > 100
            || request.context_artifact_ids.iter().any(|id| !valid_id(id))
        {
            return Err(HttpError::InvalidRequest);
        }
        self.verify().await?;
        self.check_dispatch()?;
        let attempt: UarAttempt = self
            .http
            .json_bytes(
                Method::POST,
                &[
                    "api",
                    "v1",
                    "collaboration",
                    "team-instances",
                    self.team_id()?,
                    "tasks",
                    task_id,
                    "admit",
                ],
                &self.headers(),
                Some(body),
                200,
                RequestEffect::Write,
            )
            .await?;
        if self.check_attempt(&attempt, task_id, None).is_err()
            || attempt.member_id != request.member_id
        {
            return Err(HttpError::InvalidResponse { uncertain: true });
        }
        Ok(attempt)
    }

    fn check_attempt(
        &self,
        attempt: &UarAttempt,
        task_id: &str,
        attempt_id: Option<&str>,
    ) -> Result<(), HttpError> {
        if attempt.owner_id != self.config.owner_id
            || attempt.workspace_id != self.config.workspace_id
            || attempt.team_id != self.team_id()?
            || attempt.task_id != task_id
            || attempt_id.is_some_and(|id| id != attempt.id)
            || !valid_id(&attempt.id)
            || !valid_id(&attempt.run_id)
            || !valid_id(&attempt.member_id)
            || self
                .attempt_identity
                .as_ref()
                .is_some_and(|(member_id, run_id)| {
                    attempt.member_id != *member_id || attempt.run_id != *run_id
                })
        {
            return Err(HttpError::IdentityMismatch);
        }
        if !matches!(
            attempt.status.as_str(),
            "queued"
                | "running"
                | "cancellation_requested"
                | "succeeded"
                | "failed"
                | "cancelled"
                | "uncertain"
                | "yielded"
                | "waiting"
                | "blocked"
        ) {
            return Err(HttpError::UnsupportedStatus);
        }
        Ok(())
    }

    pub async fn attempt(&self, task_id: &str, attempt_id: &str) -> Result<UarAttempt, HttpError> {
        if !valid_id(task_id) || !valid_id(attempt_id) {
            return Err(HttpError::InvalidRequest);
        }
        self.verify().await?;
        let summary: ExecutionSummary = self
            .http
            .json(
                Method::GET,
                &[
                    "api",
                    "v1",
                    "collaboration",
                    "team-instances",
                    self.team_id()?,
                    "execution",
                ],
                &self.headers(),
                None,
                200,
                RequestEffect::Read,
            )
            .await?;
        let mut matches = summary
            .attempts
            .into_iter()
            .filter(|attempt| attempt.id == attempt_id);
        let attempt = matches
            .next()
            .ok_or(HttpError::InvalidResponse { uncertain: false })?;
        if matches.next().is_some() {
            return Err(HttpError::InvalidResponse { uncertain: false });
        }
        self.check_attempt(&attempt, task_id, Some(attempt_id))?;
        Ok(attempt)
    }

    pub async fn cancel_attempt(
        &self,
        task_id: &str,
        attempt_id: &str,
        body: &[u8],
    ) -> Result<UarAttempt, HttpError> {
        if body.len() > self.config.http.max_request_bytes {
            return Err(HttpError::InvalidRequest);
        }
        let request: UarControl =
            serde_json::from_slice(body).map_err(|_| HttpError::InvalidRequest)?;
        if !valid_id(task_id)
            || !valid_id(attempt_id)
            || !valid_id(&request.command_id)
            || request.reason.trim().is_empty()
            || request.reason.len() > 4096
        {
            return Err(HttpError::InvalidRequest);
        }
        self.verify().await?;
        let attempt: UarAttempt = self
            .http
            .json_bytes(
                Method::POST,
                &[
                    "api",
                    "v1",
                    "collaboration",
                    "team-instances",
                    self.team_id()?,
                    "attempts",
                    attempt_id,
                    "cancel",
                ],
                &self.headers(),
                Some(body),
                200,
                RequestEffect::Write,
            )
            .await?;
        if self
            .check_attempt(&attempt, task_id, Some(attempt_id))
            .is_err()
        {
            return Err(HttpError::InvalidResponse { uncertain: true });
        }
        Ok(attempt)
    }

    pub async fn artifacts(
        &self,
        task_id: &str,
        attempt_id: &str,
    ) -> Result<Vec<UarArtifact>, HttpError> {
        let attempt = self.attempt(task_id, attempt_id).await?;
        let artifacts: Vec<UarArtifact> = self
            .http
            .json(
                Method::GET,
                &[
                    "api",
                    "v1",
                    "collaboration",
                    "team-instances",
                    self.team_id()?,
                    "artifacts",
                ],
                &self.headers(),
                None,
                200,
                RequestEffect::Read,
            )
            .await?;
        let selected: Vec<_> = artifacts
            .into_iter()
            .filter(|artifact| artifact.attempt_id == attempt_id)
            .collect();
        if selected.iter().any(|artifact| {
            artifact.owner_id != self.config.owner_id
                || artifact.workspace_id != self.config.workspace_id
                || Some(&artifact.team_id) != self.config.team_id.as_ref()
                || artifact.task_id != task_id
                || artifact.member_id != attempt.member_id
        }) {
            return Err(HttpError::IdentityMismatch);
        }
        Ok(selected)
    }
}
