//! Real ADT child process, real HTTP clients, synthetic upstream TCP peers only.
use adt_core::{Principal, Store};
use axum::{
    Json, Router,
    body::Bytes,
    extract::State,
    http::{HeaderMap, Method, StatusCode, Uri},
    response::{IntoResponse, Response},
    routing::any,
};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex},
    time::Duration,
};
const TOKEN: &str = "synthetic-external-owner";
const ORIGINAL: &str = "Original synthetic cobalt evidence.";
const EXCLUDED: &str = "Excluded synthetic AI wording.";
const GENERATED: &str = "Generated synthetic answer 481029.";
#[derive(Default)]
struct Gate {
    blocked: tokio::sync::Notify,
    release: tokio::sync::Notify,
}
#[derive(Default)]
struct PeerState {
    endpoint: String,
    requests: usize,
    uploads: usize,
    tasks: usize,
    admits: usize,
    deletes: usize,
    upload_bodies: Vec<String>,
    document: String,
    task: Option<Value>,
    task_input: Option<Value>,
    entities: BTreeMap<String, Value>,
    version: String,
    uncertain_upload: bool,
    pending: bool,
    preflight_gate: Option<Arc<Gate>>,
    upload_gate: Option<Arc<Gate>>,
    delayed_upload: usize,
    unexpected_upload_status: Option<u16>,
    member_override: Option<String>,
    run_override: Option<String>,
    instance_override: Option<String>,
    ingestion_pending: bool,
    cancellation_requested: bool,
    cancellation_complete: bool,
    cancel_posts: usize,
    uncertain_entity: bool,
    malformed_output: bool,
    drop_upload_response: bool,
    capability_mode: Option<String>,
    edge_documents: BTreeMap<String, (String, String, &'static str)>,
    edge_ingests: usize,
    edge_unrestricted: bool,
    edge_unavailable: bool,
    edge_refuse_delete: Option<String>,
    edge_foreign_hit: bool,
    uar_without_sign_in: bool,
}
#[derive(Clone)]
struct Peer(Arc<Mutex<PeerState>>);
impl Peer {
    async fn start() -> (Self, tokio::task::JoinHandle<()>) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let peer = Self(Arc::new(Mutex::new(PeerState {
            endpoint: format!("http://{}", listener.local_addr().unwrap()),
            document: "doc-synthetic".into(),
            version: "4.0.1".into(),
            ..Default::default()
        })));
        let router = Router::new()
            .fallback(any(upstream))
            .with_state(peer.clone());
        let task = tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
        (peer, task)
    }
}
fn team(s: &PeerState) -> Value {
    json!({"id":"team-a","ownerId":"owner-a","workspaceId":"workspace-a","revision":if s.task.is_some(){2}else{1},"members":[{"id":"writer-a","role":"writer"}],"tasks":s.task.iter().collect::<Vec<_>>()})
}
fn attempt(s: &PeerState, cancel: bool) -> Value {
    let context = s.task_input.as_ref().unwrap()["context"]
        .as_array()
        .unwrap();
    json!({"id":"attempt-a","runId":s.run_override.as_deref().unwrap_or("run-a"),"ownerId":"owner-a","workspaceId":"workspace-a","teamId":"team-a","taskId":s.task.as_ref().unwrap()["id"],"memberId":s.member_override.as_deref().unwrap_or("writer-a"),"status":if cancel && s.cancellation_requested && !s.cancellation_complete{"cancellation_requested"}else if cancel || s.cancellation_complete{"cancelled"}else if s.pending{"running"}else{"succeeded"},"executionOutcome":if s.pending{Value::Null}else{json!("succeeded")},"effectDisposition":"confirmed","accountingState":if s.pending{"reserved-unknown"}else{"settled"},"output":if s.pending||cancel{Value::Null}else{json!({"text":if s.malformed_output{""}else{GENERATED},"evidence_ids":[context[0]["evidence_id"]],"document_ids":[context[0]["document_id"]],"provider":"spoofed-model-self-report","model":"not-observed"})}})
}
/// Synthetic EdgeQuake 0.34.0: writes go to the credential's workspace, and deletion
/// finishes only when the test says so.
fn edgequake(s: &mut PeerState, body: &[u8]) -> Response {
    let request: Value = serde_json::from_slice(body).unwrap();
    if request["method"] == "initialize" {
        return Json(json!({"jsonrpc":"2.0","id":1,"result":{"serverInfo":{"name":"edgequake-mcp","version":"0.34.0"}}}))
            .into_response();
    }
    let arguments = &request["params"]["arguments"];
    if arguments["workspace_id"] != "11111111-1111-4111-8111-111111111111" && !s.edge_unrestricted {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({"jsonrpc":"2.0","id":1,"error":{"code":-32003,"message":"Forbidden"}})),
        )
            .into_response();
    }
    let id = arguments["document_id"].as_str().unwrap_or_default();
    let missing = || json!({"ok":false,"error":{"code":"eq/not_found","message":format!("Document not found: {id}")}});
    let content = match request["params"]["name"].as_str().unwrap() {
        "eq_document_list" => json!({"ok":true,"items":[],"total":0}),
        "eq_ingest" => {
            s.edge_ingests += 1;
            let id = format!("edge-doc-{}", s.edge_ingests);
            let text = |key: &str| arguments[key].as_str().unwrap().to_owned();
            s.edge_documents
                .insert(id.clone(), (text("title"), text("content"), "processing"));
            json!({"ok":true,"document_id":id,"task_id":"insert-1","status":"pending","ready":false})
        }
        "eq_document_get" if s.edge_unavailable => {
            return StatusCode::SERVICE_UNAVAILABLE.into_response();
        }
        "eq_document_delete" if s.edge_refuse_delete.as_deref() == Some(id) => {
            json!({"ok":false,"error":{"code":"eq/not_found","message":"Conflict: synthetic refusal"}})
        }
        "eq_document_get" => match s.edge_documents.get(id) {
            Some((_, _, status)) => json!({"ok":true,"documents":[{"id":id,"status":status}]}),
            None => missing(),
        },
        "eq_document_delete" => {
            assert_eq!(arguments["confirm"], true);
            s.deletes += 1;
            s.edge_documents.get_mut(id).unwrap().2 = "deleting";
            json!({"ok":true,"document_id":id,"accepted":true,"deleted":false,"status":"accepted","task_id":"delete-1"})
        }
        "eq_retrieve" => {
            let mut chunks = vec![
                json!({"document_id":"edge-doc-1","text":format!("{ORIGINAL}\n"),"score":0.9}),
                json!({"document_id":"edge-doc-1","text":EXCLUDED,"score":0.8}),
            ];
            if s.edge_foreign_hit {
                chunks.push(json!({"document_id":"edge-doc-foreign","text":"Foreign private marker","score":0.99}));
            }
            json!({"ok":true,"chunks":chunks,"truncation":{"truncated":false}})
        }
        other => panic!("unexpected tool {other}"),
    };
    Json(json!({"jsonrpc":"2.0","id":1,"result":{"content":[],"structuredContent":content}}))
        .into_response()
}
async fn upstream(
    State(peer): State<Peer>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let path = uri.path();
    peer.0.lock().unwrap().requests += 1;
    let anonymous = path.starts_with("/api/") && peer.0.lock().unwrap().uar_without_sign_in;
    if anonymous && headers.contains_key("authorization") {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    if path != "/version"
        && !anonymous
        && headers.get("authorization").and_then(|v| v.to_str().ok())
            != Some("Bearer synthetic-upstream-token-only")
    {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    if (path.starts_with("/api/uar/") || path.starts_with("/api/v1/collaboration/"))
        && headers
            .get("x-uar-workspace-id")
            .and_then(|v| v.to_str().ok())
            != Some("workspace-a")
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    if path == "/api/uar/knowledge-bases/kb-a/documents" && method == Method::POST {
        return upload_response(peer, body).await;
    }
    let gate = if path == "/api/uar/capabilities" {
        peer.0.lock().unwrap().preflight_gate.clone()
    } else {
        None
    };
    if let Some(gate) = gate {
        gate.blocked.notify_one();
        gate.release.notified().await;
    }
    let mut s = peer.0.lock().unwrap();
    if path == "/mcp" {
        assert_eq!(headers["accept"], "application/json, text/event-stream");
        return edgequake(&mut s, &body);
    }
    if path == "/version" {
        return format!("surrealdb-{}", s.version).into_response();
    }
    if path == "/api/uar/capabilities" {
        match s.capability_mode.as_deref() {
            Some("redirect") => {
                return (
                    StatusCode::TEMPORARY_REDIRECT,
                    [("location", format!("{}/redirect-target", s.endpoint))],
                )
                    .into_response();
            }
            Some("oversized") => return "x".repeat(2 * 1024 * 1024).into_response(),
            Some("error") => {
                return (
                    StatusCode::UNAUTHORIZED,
                    "synthetic-peer-private-error-marker",
                )
                    .into_response();
            }
            _ => (),
        }
    }
    let no_team = s.capability_mode.as_deref() == Some("no_team");
    if no_team && path.contains("/team-instances/") {
        return StatusCode::NOT_FOUND.into_response();
    }
    if path == "/api/uar/capabilities" || path == "/api/v1/collaboration/capabilities" {
        let capabilities: &[&str] = if no_team {
            &["service_instance_placement_v1"]
        } else {
            &[
                "collaboration_team_execution_v1",
                "service_instance_placement_v1",
            ]
        };
        return Json(json!({"uar_version":"1.3.0","instance":{"id":s.instance_override.as_deref().unwrap_or("instance-a"),"profile":"uar.service-instance/1"},"endpoints":{"runtime":s.endpoint},"authentication":{"principalMode":"token-subject"},"capabilities":capabilities,"bindingOwnerId":"owner-a"})).into_response();
    }
    if path == "/api/v1/collaboration/team-instances/team-a" {
        return Json(team(&s)).into_response();
    }
    if path == "/api/uar/knowledge-bases/kb-a" {
        return Json(json!({"id":"kb-a"})).into_response();
    }
    if path.ends_with("/ingestion") {
        let owner = if s.uar_without_sign_in {
            "issuer-qualified-owner-a"
        } else {
            "owner-a"
        };
        return Json(json!({"owner_id":owner,"document_id":path.split('/').rev().nth(1).unwrap(),"kb_id":"kb-a","generation":"generation-a","state":if s.ingestion_pending{"pending"}else{"indexed"},"attempts":1})).into_response();
    }
    if path == "/api/uar/knowledge-bases/kb-a/search" {
        return Json(json!({"results":[{"content":ORIGINAL,"score":0.9,"document_id":s.document,"metadata":{}},{"content":EXCLUDED,"score":0.99,"document_id":"unknown-cross-profile","metadata":{}}]})).into_response();
    }
    if path == "/api/v1/collaboration/team-instances/team-a/tasks" && method == Method::POST {
        let request: adt_adapters::uar::UarCreateTask = serde_json::from_slice(&body).unwrap();
        assert!(uuid::Uuid::parse_str(&request.command_id).is_ok());
        assert_eq!(request.expected_team_revision, 1);
        assert_eq!(request.role, "writer");
        assert!(request.depends_on.is_empty());
        assert!(request.input.get("knowledge_base_id").is_none());
        assert!(
            request.input["context"]
                .as_array()
                .unwrap()
                .iter()
                .all(|c| c["document_id"] == "doc-synthetic")
        );
        let v: Value = serde_json::from_slice(&body).unwrap();
        s.tasks += 1;
        s.task_input = Some(v["input"].clone());
        s.task = Some(
            json!({"id":v["taskId"],"role":"writer","revision":1,"status":"pending","output":null}),
        );
        return (StatusCode::CREATED, Json(team(&s))).into_response();
    }
    if path.ends_with("/admit") {
        let request: adt_adapters::uar::UarAdmitTask = serde_json::from_slice(&body).unwrap();
        assert!(uuid::Uuid::parse_str(&request.command_id).is_ok());
        assert_eq!(request.expected_team_revision, 2);
        assert_eq!(request.expected_task_revision, 1);
        assert_eq!(request.member_id, "writer-a");
        assert_eq!(request.reservation.tokens, 2048);
        assert_eq!(request.reservation.cost_microunits, 1000);
        assert_eq!(request.reservation.elapsed_seconds, 30);
        assert!(request.context_artifact_ids.is_empty());
        s.admits += 1;
        return Json(attempt(&s, false)).into_response();
    }
    if path.ends_with("/execution") {
        return Json(json!({"attempts":[attempt(&s,false)]})).into_response();
    }
    if path.ends_with("/cancel") {
        s.cancel_posts += 1;
        return Json(attempt(&s, true)).into_response();
    }
    if path.starts_with("/api/v1/collaboration/team-instances/team-a/tasks/") {
        return Json(s.task.clone().unwrap()).into_response();
    }
    if path == "/api/v1/entities" && method == Method::POST {
        let mut value: Value = serde_json::from_slice(&body).unwrap();
        value["created_at"] = json!("2026-10-26T00:00:00Z");
        value["updated_at"] = value["created_at"].clone();
        s.entities
            .insert(value["name"].as_str().unwrap().to_owned(), value.clone());
        if s.uncertain_entity {
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
        return (StatusCode::CREATED, Json(value)).into_response();
    }
    if path == "/api/v1/entities/search" {
        return Json(s.entities.values().collect::<Vec<_>>()).into_response();
    }
    if path.ends_with("/neighbors") {
        let mut entities: Vec<Value> = s.entities.values().cloned().collect();
        entities.push(json!({"name":"foreign-profile","entity_type":"foreign","observations":["Foreign private marker"],"created_at":null,"updated_at":null}));
        return Json(json!({"entities":entities,"relations":[]})).into_response();
    }
    if method == Method::DELETE {
        s.deletes += 1;
        return StatusCode::NO_CONTENT.into_response();
    }
    (StatusCode::NOT_FOUND, Json(json!({"path":path}))).into_response()
}
async fn upload_response(peer: Peer, body: Bytes) -> Response {
    let (response, gate) = {
        let mut s = peer.0.lock().unwrap();
        s.uploads += 1;
        s.upload_bodies
            .push(String::from_utf8_lossy(&body).into_owned());
        let body = String::from_utf8_lossy(&body);
        let filename = body
            .split("filename=\"")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap();
        let projected = body
            .split("\r\n\r\n")
            .nth(1)
            .unwrap()
            .split("\r\n--")
            .next()
            .unwrap();
        assert!(projected == ORIGINAL || projected == format!("{ORIGINAL} Second source."));
        let document = if s.uploads == 1 {
            s.document.clone()
        } else {
            format!("{}-{}", s.document, s.uploads)
        };
        let status = if s.uncertain_upload {
            StatusCode::INTERNAL_SERVER_ERROR
        } else {
            StatusCode::from_u16(s.unexpected_upload_status.unwrap_or(202)).unwrap()
        };
        let response = if s.drop_upload_response {
            (
                StatusCode::ACCEPTED,
                axum::body::Body::from_stream(futures::stream::once(async {
                    Err::<Bytes, _>(std::io::Error::other("synthetic dropped response"))
                })),
            )
                .into_response()
        } else {
            (status,Json(json!({"id":document,"kb_id":"kb-a","filename":filename,"status":"pending","chunk_count":0}))).into_response()
        };
        let gate = if s.uploads == s.delayed_upload {
            s.upload_gate.clone()
        } else {
            None
        };
        (response, gate)
    };
    if let Some(gate) = gate {
        gate.blocked.notify_one();
        gate.release.notified().await;
    }
    response
}
struct App {
    dir: tempfile::TempDir,
    config: PathBuf,
    base: String,
    profile: String,
    evidence: String,
    child: Option<Child>,
    http: reqwest::Client,
}
impl Drop for App {
    fn drop(&mut self) {
        self.stop();
    }
}
impl App {
    async fn new(peer: &Peer, enabled: bool) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        let store = Store::open(&data).unwrap();
        let p = Principal {
            tenant_id: "tenant-a".into(),
            subject: "owner".into(),
            profile_ids: vec!["*".into()],
            can_create_profiles: true,
        };
        let profile = store
            .create_profile(&p, "Synthetic author".into(), None)
            .unwrap()
            .id;
        let input:adt_core::EvidenceInput=serde_json::from_value(json!({"source_id":"synthetic:source","text":format!("{ORIGINAL}{EXCLUDED}"),"authorship":"human_edited_ai","context":{"channel":"synthetic","audience":"tests","occurred_at":null},"permissions":{"consent_confirmed":true,"allowed_uses":["remote_projection","remote_embedding","generation","remote_retention"],"source_authority":"synthetic test fixture"},"split":"training","reviewed_spans":[{"start_byte":0,"end_byte":ORIGINAL.len(),"authorship":"human_original"},{"start_byte":ORIGINAL.len(),"end_byte":ORIGINAL.len()+EXCLUDED.len(),"authorship":"ai_generated"}],"span_review_confirmed":true})).unwrap();
        let evidence = store
            .add_evidence(&p, &profile, &input)
            .unwrap()
            .evidence
            .id;
        drop(store);
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        drop(listener);
        let endpoint = peer.0.lock().unwrap().endpoint.clone();
        let base = format!("http://{address}");
        let config = dir.path().join("config.json");
        let body = json!({"bind":address.to_string(),"data_root":data,"admin_root":null,"allowed_hosts":[address.to_string()],"allowed_origins":[base],"principals":[{"token_sha256":adt_server::sha256(TOKEN.as_bytes()),"principal":p},{"token_sha256":adt_server::sha256(b"synthetic-other-tenant"),"principal":{"tenant_id":"tenant-b","subject":"owner","profile_ids":["*"],"can_create_profiles":true}}],"adapters":{"uar":{"endpoint":endpoint,"bearer_token_env":"ADT_SYNTHETIC_TEST_TOKEN","bindings":[{"tenant_id":"tenant-a","profile_id":profile,"owner_key":"owner-a","workspace_id":"workspace-a","team_instance_id":"team-a","knowledge_base_id":"kb-a"}]},"surreal_memory":{"database_endpoint":endpoint,"expected_server_version":"4.0.1","bindings":[{"tenant_id":"tenant-a","profile_id":profile,"memory_endpoint":endpoint,"bearer_token_env":"ADT_SYNTHETIC_TEST_TOKEN","namespace":"synthetic_ns","database":"synthetic_profile","database_username_env":"UNRESOLVED_TEST_USER","database_password_env":"UNRESOLVED_TEST_PASSWORD"}]},"edgequake":{"mcp_endpoint":format!("{endpoint}/mcp"),"expected_server_version":"0.34.0","bearer_token_env":"ADT_SYNTHETIC_TEST_TOKEN","bindings":[{"tenant_id":"tenant-a","profile_id":profile,"workspace_id":"11111111-1111-4111-8111-111111111111"}]}},"execution":{"enabled":enabled,"http":{"mode":"synthetic_loopback","timeout_ms":2000,"max_request_bytes":1048576,"max_response_bytes":1048576},"grants":[{"tenant_id":"tenant-a","profile_id":profile,"allow_uar_upload":true,"allow_generation":true,"allow_memory_projection":true,"memory_gateway_isolation_confirmed":true,"allow_edgequake_upload":true,"edgequake_workspace_isolation_confirmed":true,"uar_expected_version":"1.3.0","uar_instance_id":"instance-a","uar_member_id":"writer-a","uar_role":"writer","reservation":{"tokens":2048,"costMicrounits":1000,"elapsedSeconds":30}}]}});
        std::fs::write(&config, serde_json::to_vec(&body).unwrap()).unwrap();
        let mut app = Self {
            dir,
            config,
            base,
            profile,
            evidence,
            child: None,
            http: reqwest::Client::builder()
                .no_proxy()
                .timeout(Duration::from_secs(15))
                .build()
                .unwrap(),
        };
        app.start().await;
        app
    }
    async fn start(&mut self) {
        self.child = Some(
            Command::new(env!("CARGO_BIN_EXE_adt-server"))
                .arg("--config")
                .arg(&self.config)
                .env("ADT_SYNTHETIC_TEST_TOKEN", "synthetic-upstream-token-only")
                .env("HTTP_PROXY", "http://127.0.0.1:9")
                .env("HTTPS_PROXY", "http://127.0.0.1:9")
                .env("ALL_PROXY", "http://127.0.0.1:9")
                .env("NO_PROXY", "")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::inherit())
                .spawn()
                .unwrap(),
        );
        for _ in 0..100 {
            if let Some(status) = self.child.as_mut().unwrap().try_wait().unwrap() {
                panic!("server exited {status}");
            }
            if self
                .http
                .get(format!("{}/api/v1/capabilities", self.base))
                .bearer_auth(TOKEN)
                .send()
                .await
                .is_ok_and(|r| r.status().is_success())
            {
                return;
            }
            tokio::time::sleep(Duration::from_millis(30)).await;
        }
        panic!("server not ready");
    }
    fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            child.wait().unwrap();
        }
    }
    fn op_url(&self, id: &str, suffix: &str) -> String {
        format!(
            "{}/api/v1/profiles/{}/external-operations/{id}{suffix}",
            self.base, self.profile
        )
    }
    async fn admit(&self, kind: &str) -> Value {
        let r=self.http.post(format!("{}/api/v1/profiles/{}/external-operations",self.base,self.profile)).bearer_auth(TOKEN).json(&json!({"kind":kind,"evidence_ids":[self.evidence],"instruction":if kind=="uar_generate"{json!("Explain this synthetic example")}else{Value::Null}})).send().await.unwrap();
        assert!(r.status().is_success(), "admit {}", r.text().await.unwrap());
        r.json().await.unwrap()
    }
    async fn post(&self, id: &str, suffix: &str) -> Value {
        let r = self
            .http
            .post(self.op_url(id, suffix))
            .bearer_auth(TOKEN)
            .send()
            .await
            .unwrap();
        let status = r.status();
        let body = r.text().await.unwrap();
        assert!(status.is_success(), "{suffix}: {status} {body}");
        serde_json::from_str(&body).unwrap()
    }
    async fn get(&self, id: &str, suffix: &str) -> Value {
        let r = self
            .http
            .get(self.op_url(id, suffix))
            .bearer_auth(TOKEN)
            .send()
            .await
            .unwrap();
        assert!(r.status().is_success());
        r.json().await.unwrap()
    }
    async fn send(&self, id: &str, suffix: &str, body: &Value) -> (StatusCode, String) {
        let r = self
            .http
            .post(self.op_url(id, suffix))
            .bearer_auth(TOKEN)
            .json(body)
            .send()
            .await
            .unwrap();
        (r.status(), r.text().await.unwrap())
    }
    async fn upload(&self) -> String {
        let op = self.admit("uar_upload").await;
        let id = op["id"].as_str().unwrap().to_owned();
        assert_eq!(self.post(&id, "/execute").await["status"], "completed");
        id
    }
    async fn mcp(&self, name: &str, arguments: Value) -> String {
        let response=self.http.post(format!("{}/mcp",self.base)).bearer_auth(TOKEN)
            .header("accept","application/json, text/event-stream").header("mcp-protocol-version","2026-07-28").header("mcp-method","tools/call").header("mcp-name",name)
            .json(&json!({"jsonrpc":"2.0","id":99,"method":"tools/call","params":{"name":name,"arguments":arguments,"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientInfo":{"name":"external-acceptance","version":"1"},"io.modelcontextprotocol/clientCapabilities":{}}}})).send().await.unwrap();
        assert!(response.status().is_success());
        response.text().await.unwrap()
    }
    async fn revoke(&self) {
        let r = self
            .http
            .delete(format!(
                "{}/api/v1/profiles/{}/evidence/{}",
                self.base, self.profile, self.evidence
            ))
            .bearer_auth(TOKEN)
            .send()
            .await
            .unwrap();
        assert!(r.status().is_success());
    }
}

#[tokio::test]
async fn ax01_projection_and_ax02_generation_use_real_scoped_http_and_metadata_replay() {
    let (peer, server) = Peer::start().await;
    let app = App::new(&peer, true).await;
    let upload = app.upload().await;
    let op = app.admit("uar_generate").await;
    let id = op["id"].as_str().unwrap();
    let mcp_mutation = app
        .mcp(
            "external_execute",
            json!({"profile_id":app.profile,"operation_id":id}),
        )
        .await;
    assert!(mcp_mutation.contains("completed"));
    assert!(!mcp_mutation.contains(GENERATED));
    assert!(!mcp_mutation.contains(ORIGINAL));
    let done = app.get(id, "").await;
    assert_eq!(done["status"], "completed");
    assert!(!done.to_string().contains(GENERATED));
    assert!(!done.to_string().contains(ORIGINAL));
    let result = app.get(id, "/result").await;
    assert_eq!(result["text"], GENERATED);
    assert_eq!(result["authorship"], "ai_generated");
    assert!(result["provider"].is_null());
    assert!(result["model"].is_null());
    {
        let state = peer.0.lock().unwrap();
        assert_eq!(state.uploads, 1);
        assert_eq!(state.tasks, 1);
        assert_eq!(state.admits, 1);
        assert!(state.upload_bodies[0].contains(ORIGINAL));
        assert!(!state.upload_bodies[0].contains(EXCLUDED));
        assert!(
            !state
                .task_input
                .as_ref()
                .unwrap()
                .to_string()
                .contains(EXCLUDED)
        );
    }
    let cross = app
        .http
        .get(app.op_url(&upload, ""))
        .bearer_auth("synthetic-other-tenant")
        .send()
        .await
        .unwrap();
    assert_eq!(cross.status(), StatusCode::NOT_FOUND);
    let mcp=app.http.post(format!("{}/mcp",app.base)).bearer_auth(TOKEN)
        .header("accept","application/json, text/event-stream").header("mcp-protocol-version","2026-07-28")
        .header("mcp-method","tools/call").header("mcp-name","external_get")
        .json(&json!({"jsonrpc":"2.0","id":91,"method":"tools/call","params":{"name":"external_get","arguments":{"profile_id":app.profile,"operation_id":id},"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientInfo":{"name":"external-acceptance","version":"1"},"io.modelcontextprotocol/clientCapabilities":{}}}}))
        .send().await.unwrap();
    assert!(mcp.status().is_success());
    let mcp_body = mcp.text().await.unwrap();
    assert!(mcp_body.contains(id));
    assert!(!mcp_body.contains(ORIGINAL));
    assert!(!mcp_body.contains(GENERATED));
    let events = app.get(id, "/events").await.to_string();
    assert!(!events.contains(ORIGINAL));
    assert!(!events.contains(GENERATED));
    server.abort();
}
#[tokio::test]
async fn ax03_uncertain_upload_survives_restart_without_repost() {
    let (peer, server) = Peer::start().await;
    peer.0.lock().unwrap().uncertain_upload = true;
    let mut app = App::new(&peer, true).await;
    let op = app.admit("uar_upload").await;
    let id = op["id"].as_str().unwrap();
    assert_eq!(app.post(id, "/execute").await["status"], "uncertain");
    app.stop();
    app.start().await;
    assert_eq!(app.post(id, "/reconcile").await["status"], "uncertain");
    let retry = app
        .http
        .post(app.op_url(id, "/execute"))
        .bearer_auth(TOKEN)
        .send()
        .await
        .unwrap();
    assert_eq!(retry.status(), StatusCode::CONFLICT);
    assert_eq!(peer.0.lock().unwrap().uploads, 1);
    server.abort();
}
#[tokio::test]
async fn ax03_known_attempt_restart_polls_and_ax04_revocation_removes_result_payload() {
    let (peer, server) = Peer::start().await;
    peer.0.lock().unwrap().pending = true;
    let mut app = App::new(&peer, true).await;
    let upload = app.upload().await;
    let op = app.admit("uar_generate").await;
    let id = op["id"].as_str().unwrap();
    assert_eq!(app.post(id, "/execute").await["status"], "pending");
    app.stop();
    app.start().await;
    peer.0.lock().unwrap().pending = false;
    assert_eq!(app.post(id, "/reconcile").await["status"], "completed");
    assert_eq!(peer.0.lock().unwrap().admits, 1);
    app.revoke().await;
    let result = app
        .http
        .get(app.op_url(id, "/result"))
        .bearer_auth(TOKEN)
        .send()
        .await
        .unwrap();
    assert_eq!(result.status(), StatusCode::CONFLICT);
    assert_eq!(
        app.post(&upload, "/cleanup").await["cleanup_confirmed"],
        true
    );
    let cleanup = app.post(id, "/cleanup").await;
    assert_eq!(cleanup["cleanup_confirmed"], true);
    assert_eq!(cleanup["remote_history_retained"], true);
    app.stop();
    app.start().await;
    let replay = app
        .mcp(
            "external_get",
            json!({"profile_id":app.profile,"operation_id":id}),
        )
        .await;
    assert!(!replay.contains(ORIGINAL));
    assert!(!replay.contains(GENERATED));
    assert_private_absent(&app.dir.path().join("data"));
    let persisted = std::fs::read_to_string(app.dir.path().join("data/state.json")).unwrap();
    assert!(!persisted.contains(GENERATED));
    assert!(!persisted.contains(ORIGINAL));
    server.abort();
}
#[tokio::test]
async fn ax05_memory_version_graph_filter_and_entity_cleanup() {
    let (peer, server) = Peer::start().await;
    let app = App::new(&peer, true).await;
    let op = app.admit("memory_project").await;
    let id = op["id"].as_str().unwrap();
    assert_eq!(app.post(id, "/execute").await["status"], "completed");
    let graph = app.get(id, "/graph").await;
    assert_eq!(graph["entities"].as_array().unwrap().len(), 1);
    assert!(!graph.to_string().contains("foreign-profile"));
    app.revoke().await;
    assert_eq!(app.post(id, "/cleanup").await["cleanup_confirmed"], true);
    assert_eq!(peer.0.lock().unwrap().deletes, 1);
    server.abort();
}
#[tokio::test]
async fn ax06_edgequake_upload_query_and_deletion_report_only_observed_state() {
    let (peer, server) = Peer::start().await;
    let app = App::new(&peer, true).await;
    let op = app.admit("edgequake_upload").await;
    let id = op["id"].as_str().unwrap();
    assert_eq!(app.post(id, "/execute").await["status"], "pending");
    {
        let mut s = peer.0.lock().unwrap();
        let (title, text, status) = s.edge_documents.get_mut("edge-doc-1").unwrap();
        assert_eq!(*title, format!("adt-{id}-{}", app.evidence));
        assert_eq!(text, ORIGINAL);
        *status = "indexed";
    }
    let done = app.post(id, "/reconcile").await;
    assert_eq!(done["status"], "completed");
    assert!(!done.to_string().contains(ORIGINAL));

    // A failed read is not evidence about the document.
    peer.0.lock().unwrap().edge_unavailable = true;
    let (status, _) = app.send(id, "/reconcile", &Value::Null).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(app.get(id, "").await["status"], "completed");
    peer.0.lock().unwrap().edge_unavailable = false;

    let question = json!({"query":"cobalt"});
    let (status, body) = app.send(id, "/query", &question).await;
    assert!(status.is_success());
    let found: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(found["truncated"], false);
    assert_eq!(found["hits"].as_array().unwrap().len(), 1);
    assert_eq!(found["hits"][0]["text"], ORIGINAL);
    assert_eq!(found["hits"][0]["evidence_id"], app.evidence);
    assert_eq!(found["withheld"], 1);
    peer.0.lock().unwrap().edge_foreign_hit = true;
    let (status, body) = app.send(id, "/query", &question).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(!body.contains("Foreign private marker"));

    app.revoke().await;
    assert!(!app.send(id, "/query", &question).await.0.is_success());
    // Waiting for the deletion reuses one command, however often it is checked.
    let mut commands = Vec::new();
    for _ in 0..3 {
        let waiting = app.post(id, "/cleanup").await;
        assert_eq!(waiting["cleanup_confirmed"], false);
        commands.push(waiting["commands"].as_array().unwrap().len());
    }
    assert_eq!(commands, [3, 3, 3]);
    peer.0.lock().unwrap().edge_documents.clear();
    assert_eq!(app.post(id, "/cleanup").await["cleanup_confirmed"], true);
    let s = peer.0.lock().unwrap();
    assert_eq!((s.edge_ingests, s.deletes), (1, 1));
    server.abort();
}
#[tokio::test]
async fn ax06_edgequake_credential_with_wider_access_sends_no_source() {
    let (peer, server) = Peer::start().await;
    peer.0.lock().unwrap().edge_unrestricted = true;
    let app = App::new(&peer, true).await;
    let op = app.admit("edgequake_upload").await;
    let id = op["id"].as_str().unwrap();
    let (status, _) = app.send(id, "/execute", &Value::Null).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(peer.0.lock().unwrap().edge_ingests, 0);
    // Nothing was claimed, so a corrected credential can still run the operation.
    peer.0.lock().unwrap().edge_unrestricted = false;
    assert_eq!(app.post(id, "/execute").await["status"], "pending");
    assert_eq!(peer.0.lock().unwrap().edge_ingests, 1);
    server.abort();
}
#[tokio::test]
async fn ax06_one_refused_deletion_does_not_strand_the_other_documents() {
    let (peer, server) = Peer::start().await;
    let app = App::new(&peer, true).await;
    let text = "Second synthetic source.";
    let second: Value = app
        .http
        .post(format!("{}/api/v1/profiles/{}/evidence", app.base, app.profile))
        .bearer_auth(TOKEN)
        .json(&json!({"source_id":"synthetic:second","text":text,"authorship":"human_original","context":{"channel":"synthetic","audience":"tests","occurred_at":null},"permissions":{"consent_confirmed":true,"allowed_uses":["remote_projection","remote_embedding","remote_retention"],"source_authority":"synthetic test fixture"},"split":"training","reviewed_spans":[{"start_byte":0,"end_byte":text.len(),"authorship":"human_original"}],"span_review_confirmed":true}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let admitted: Value = app
        .http
        .post(format!(
            "{}/api/v1/profiles/{}/external-operations",
            app.base, app.profile
        ))
        .bearer_auth(TOKEN)
        .json(&json!({"kind":"edgequake_upload","evidence_ids":[app.evidence, second["id"]]}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let id = admitted["id"].as_str().unwrap();
    app.post(id, "/execute").await;
    peer.0.lock().unwrap().edge_refuse_delete = Some("edge-doc-1".into());
    let (status, _) = app.send(id, "/cleanup", &Value::Null).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    {
        let mut s = peer.0.lock().unwrap();
        assert_eq!(s.edge_documents["edge-doc-1"].2, "processing");
        assert_eq!(s.edge_documents["edge-doc-2"].2, "deleting");
        s.edge_documents.remove("edge-doc-2");
        s.edge_refuse_delete = None;
    }
    assert_eq!(app.post(id, "/cleanup").await["cleanup_confirmed"], false);
    peer.0.lock().unwrap().edge_documents.clear();
    assert_eq!(app.post(id, "/cleanup").await["cleanup_confirmed"], true);
    server.abort();
}
#[tokio::test]
async fn ax06_a_document_missing_before_any_deletion_is_not_confirmed_as_deleted() {
    let (peer, server) = Peer::start().await;
    let app = App::new(&peer, true).await;
    let op = app.admit("edgequake_upload").await;
    let id = op["id"].as_str().unwrap();
    app.post(id, "/execute").await;
    peer.0.lock().unwrap().edge_documents.clear();
    for _ in 0..2 {
        let (status, _) = app.send(id, "/cleanup", &Value::Null).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(app.get(id, "").await["cleanup_confirmed"], false);
    }
    // The operator's own check releases the text without claiming a confirmed deletion.
    let stated = app.post(id, "/confirm-absent").await;
    assert!(stated["operator_confirmed_absent_at"].is_string());
    assert_eq!(stated["cleanup_confirmed"], false);
    let again = app.admit("edgequake_upload").await;
    app.post(again["id"].as_str().unwrap(), "/execute").await;
    assert_eq!(peer.0.lock().unwrap().edge_ingests, 2);
    server.abort();
}
#[tokio::test]
async fn ax06_a_document_seen_by_cleanup_withdraws_the_absence_statement() {
    let (peer, server) = Peer::start().await;
    let app = App::new(&peer, true).await;
    let op = app.admit("edgequake_upload").await;
    let id = op["id"].as_str().unwrap();
    app.post(id, "/execute").await;
    peer.0.lock().unwrap().edge_refuse_delete = Some("edge-doc-1".into());
    let (status, _) = app.send(id, "/cleanup", &Value::Null).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let stated = app.post(id, "/confirm-absent").await;
    assert!(stated["operator_confirmed_absent_at"].is_string());
    let (status, _) = app.send(id, "/cleanup", &Value::Null).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(app.get(id, "").await["operator_confirmed_absent_at"].is_null());
    server.abort();
}
#[tokio::test]
async fn ax07_uar_without_sign_in_and_earlier_team_bound_upload_can_be_cleaned_up() {
    let (peer, server) = Peer::start().await;
    let mut app = App::new(&peer, true).await;
    app.stop();
    let mut config: Value = serde_json::from_slice(&std::fs::read(&app.config).unwrap()).unwrap();
    config["adapters"]["uar"]
        .as_object_mut()
        .unwrap()
        .remove("bearer_token_env");
    config["adapters"]["uar"]["bindings"][0]["document_owner_key"] =
        json!("issuer-qualified-owner-a");
    std::fs::write(&app.config, serde_json::to_vec(&config).unwrap()).unwrap();
    let endpoint = {
        let mut s = peer.0.lock().unwrap();
        s.uar_without_sign_in = true;
        s.endpoint.clone()
    };
    // Recreate the record that the previous release wrote, with a team in the binding.
    let id = {
        let store = Store::open(app.dir.path().join("data")).unwrap();
        let p: Principal =
            serde_json::from_value(config["principals"][0]["principal"].clone()).unwrap();
        let binding: adt_core::HostBinding = serde_json::from_value(json!({"binding_id":"earlier-release","endpoint_id":adt_server::sha256(endpoint.as_bytes()),"owner_id":"owner-a","workspace_id":"workspace-a","knowledge_base_id":"kb-a","team_id":"team-a","namespace":null,"database":null})).unwrap();
        let request =
            serde_json::from_value(json!({"kind":"uar_upload","evidence_ids":[app.evidence]}))
                .unwrap();
        store
            .admit_external(&p, &app.profile, &request, &binding)
            .unwrap()
            .id
    };
    app.start().await;
    assert_eq!(app.post(&id, "/execute").await["status"], "completed");
    assert_eq!(app.post(&id, "/cleanup").await["cleanup_confirmed"], true);
    assert_eq!(peer.0.lock().unwrap().deletes, 1);
    server.abort();
}
#[tokio::test]
async fn ax07_uar_without_team_execution_accepts_uploads_but_not_generation() {
    let (peer, server) = Peer::start().await;
    peer.0.lock().unwrap().capability_mode = Some("no_team".into());
    let app = App::new(&peer, true).await;
    app.upload().await;
    let op = app.admit("uar_generate").await;
    let id = op["id"].as_str().unwrap();
    let refused = app
        .http
        .post(app.op_url(id, "/execute"))
        .bearer_auth(TOKEN)
        .send()
        .await
        .unwrap();
    assert_eq!(refused.status(), StatusCode::BAD_REQUEST);
    assert_eq!(peer.0.lock().unwrap().tasks, 0);
    // The refusal came before the instruction was sent as a search.
    assert_eq!(app.get(id, "").await["commands"], json!([]));
    server.abort();
}
#[tokio::test]
async fn disabled_execution_and_wrong_database_version_never_write() {
    let (peer, server) = Peer::start().await;
    let app = App::new(&peer, false).await;
    let denied = app
        .http
        .post(format!(
            "{}/api/v1/profiles/{}/external-operations",
            app.base, app.profile
        ))
        .bearer_auth(TOKEN)
        .json(&json!({"kind":"uar_upload","evidence_ids":[app.evidence]}))
        .send()
        .await
        .unwrap();
    assert_eq!(denied.status(), StatusCode::BAD_REQUEST);
    assert_eq!(peer.0.lock().unwrap().uploads, 0);
    assert_eq!(peer.0.lock().unwrap().requests, 0);
    drop(app);
    peer.0.lock().unwrap().version = "3.3.0".into();
    let app = App::new(&peer, true).await;
    let op = app.admit("memory_project").await;
    let id = op["id"].as_str().unwrap();
    assert_eq!(app.post(id, "/execute").await["status"], "failed");
    assert!(peer.0.lock().unwrap().entities.is_empty());
    server.abort();
}

#[tokio::test]
async fn ax04_revocation_during_identity_preflight_blocks_source_dispatch() {
    let (peer, server) = Peer::start().await;
    let app = App::new(&peer, true).await;
    let op = app.admit("uar_upload").await;
    let id = op["id"].as_str().unwrap();
    let gate = Arc::new(Gate::default());
    peer.0.lock().unwrap().preflight_gate = Some(gate.clone());
    let client = app.http.clone();
    let url = app.op_url(id, "/execute");
    let executing = tokio::spawn(async move {
        client
            .post(url)
            .bearer_auth(TOKEN)
            .send()
            .await
            .unwrap()
            .json::<Value>()
            .await
            .unwrap()
    });
    tokio::time::timeout(Duration::from_secs(5), gate.blocked.notified())
        .await
        .unwrap();
    app.revoke().await;
    peer.0.lock().unwrap().preflight_gate = None;
    gate.release.notify_one();
    let outcome = executing.await.unwrap();
    assert_eq!(outcome["status"], "invalidated");
    assert_eq!(peer.0.lock().unwrap().uploads, 0);
    assert!(
        !std::fs::read_to_string(app.dir.path().join("data/state.json"))
            .unwrap()
            .contains(ORIGINAL)
    );
    server.abort();
}

#[tokio::test]
async fn ax02_restart_rejects_changed_admitted_member_or_run() {
    for field in ["member", "run"] {
        let (peer, server) = Peer::start().await;
        peer.0.lock().unwrap().pending = true;
        let mut app = App::new(&peer, true).await;
        app.upload().await;
        let op = app.admit("uar_generate").await;
        let id = op["id"].as_str().unwrap();
        let pending = app.post(id, "/execute").await;
        let identity = pending["correlations"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["kind"] == "attempt")
            .unwrap();
        assert_eq!(identity["member_id"], "writer-a");
        assert_eq!(identity["run_id"], "run-a");
        assert_eq!(identity["accounting_state"], "reserved-unknown");
        app.stop();
        app.start().await;
        {
            let mut state = peer.0.lock().unwrap();
            state.pending = false;
            if field == "member" {
                state.member_override = Some("different-member".into());
            } else {
                state.run_override = Some("different-run".into());
            }
        }
        assert_eq!(app.post(id, "/reconcile").await["status"], "failed");
        assert_eq!(
            app.http
                .get(app.op_url(id, "/result"))
                .bearer_auth(TOKEN)
                .send()
                .await
                .unwrap()
                .status(),
            StatusCode::CONFLICT
        );
        let cleanup = app.post(id, "/cleanup").await;
        assert_eq!(cleanup["cleanup_confirmed"], false);
        assert_eq!(peer.0.lock().unwrap().admits, 1);
        server.abort();
    }
}

#[tokio::test]
async fn ax03_async_cancellation_reconciles_after_restart_without_reposting() {
    let (peer, server) = Peer::start().await;
    {
        let mut state = peer.0.lock().unwrap();
        state.pending = true;
        state.cancellation_requested = true;
    }
    let mut app = App::new(&peer, true).await;
    app.upload().await;
    let op = app.admit("uar_generate").await;
    let id = op["id"].as_str().unwrap();
    app.post(id, "/execute").await;
    let cleanup = app.post(id, "/cleanup").await;
    assert_eq!(cleanup["cleanup_confirmed"], false);
    assert_eq!(peer.0.lock().unwrap().cancel_posts, 1);
    app.stop();
    app.start().await;
    peer.0.lock().unwrap().cancellation_complete = true;
    assert_eq!(app.post(id, "/reconcile").await["cleanup_confirmed"], true);
    assert_eq!(app.post(id, "/cleanup").await["cleanup_confirmed"], true);
    assert_eq!(peer.0.lock().unwrap().cancel_posts, 1);
    server.abort();
}

#[tokio::test]
async fn ax03_late_second_upload_invalidates_cleanup_until_its_delete_receipt() {
    let (peer, server) = Peer::start().await;
    let mut app = App::new(&peer, true).await;
    let extra = format!("{ORIGINAL} Second source.");
    let response=app.http.post(format!("{}/api/v1/profiles/{}/evidence",app.base,app.profile)).bearer_auth(TOKEN).json(&json!({"source_id":"synthetic:second","text":extra,"authorship":"human_original","context":{"channel":"synthetic","audience":"tests"},"permissions":{"consent_confirmed":true,"allowed_uses":["remote_projection","remote_embedding","generation","remote_retention"],"source_authority":"synthetic"},"split":"training","reviewed_spans":[{"start_byte":0,"end_byte":extra.len(),"authorship":"human_original"}],"span_review_confirmed":true})).send().await.unwrap();
    assert!(response.status().is_success());
    let second = response.json::<Value>().await.unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let response = app
        .http
        .post(format!(
            "{}/api/v1/profiles/{}/external-operations",
            app.base, app.profile
        ))
        .bearer_auth(TOKEN)
        .json(&json!({"kind":"uar_upload","evidence_ids":[app.evidence,second]}))
        .send()
        .await
        .unwrap();
    assert!(response.status().is_success());
    let op = response.json::<Value>().await.unwrap();
    let id = op["id"].as_str().unwrap();
    let gate = Arc::new(Gate::default());
    {
        let mut state = peer.0.lock().unwrap();
        state.delayed_upload = 2;
        state.upload_gate = Some(gate.clone());
    }
    let client = app.http.clone();
    let url = app.op_url(id, "/execute");
    let running =
        tokio::spawn(async move { client.post(url).bearer_auth(TOKEN).send().await.unwrap() });
    tokio::time::timeout(Duration::from_secs(5), gate.blocked.notified())
        .await
        .unwrap();
    let first = app.post(id, "/cleanup").await;
    assert_eq!(first["cleanup_confirmed"], false);
    assert_eq!(peer.0.lock().unwrap().deletes, 1);
    gate.release.notify_one();
    assert!(running.await.unwrap().status().is_success());
    assert_eq!(app.get(id, "").await["cleanup_confirmed"], false);
    app.stop();
    app.start().await;
    assert_eq!(app.get(id, "").await["cleanup_confirmed"], false);
    assert_eq!(app.post(id, "/cleanup").await["cleanup_confirmed"], true);
    assert_eq!(peer.0.lock().unwrap().deletes, 2);
    assert_eq!(app.post(id, "/cleanup").await["cleanup_confirmed"], true);
    assert_eq!(peer.0.lock().unwrap().deletes, 2);
    server.abort();
}

#[tokio::test]
async fn ax05_accepted_unexpected_success_remains_uncertain_with_one_dispatch() {
    let (peer, server) = Peer::start().await;
    peer.0.lock().unwrap().unexpected_upload_status = Some(201);
    let mut app = App::new(&peer, true).await;
    let op = app.admit("uar_upload").await;
    let id = op["id"].as_str().unwrap();
    assert_eq!(app.post(id, "/execute").await["status"], "uncertain");
    app.stop();
    app.start().await;
    assert_eq!(app.post(id, "/reconcile").await["status"], "uncertain");
    assert_eq!(
        app.http
            .post(app.op_url(id, "/execute"))
            .bearer_auth(TOKEN)
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::CONFLICT
    );
    assert_eq!(peer.0.lock().unwrap().uploads, 1);
    server.abort();
}

#[tokio::test]
async fn ax01_pending_ingestion_restarts_and_ax03_denied_execution_has_zero_outbound() {
    let (peer, server) = Peer::start().await;
    peer.0.lock().unwrap().ingestion_pending = true;
    let mut app = App::new(&peer, true).await;
    let op = app.admit("uar_upload").await;
    let id = op["id"].as_str().unwrap();
    let before = peer.0.lock().unwrap().requests;
    let denied = app
        .http
        .post(app.op_url(id, "/execute"))
        .bearer_auth("synthetic-other-tenant")
        .send()
        .await
        .unwrap();
    assert_eq!(denied.status(), StatusCode::NOT_FOUND);
    assert_eq!(peer.0.lock().unwrap().requests, before);
    let pending = app.post(id, "/execute").await;
    assert_eq!(pending["status"], "pending");
    let hash = pending["commands"][0]["body_sha256"].clone();
    app.stop();
    app.start().await;
    peer.0.lock().unwrap().ingestion_pending = false;
    let done = app.post(id, "/reconcile").await;
    assert_eq!(done["status"], "completed");
    assert_eq!(done["commands"][0]["body_sha256"], hash);
    assert_eq!(peer.0.lock().unwrap().uploads, 1);
    server.abort();
}

#[tokio::test]
async fn ax04_uncertain_memory_create_reconciles_exact_entity_without_repost() {
    let (peer, server) = Peer::start().await;
    peer.0.lock().unwrap().uncertain_entity = true;
    let mut app = App::new(&peer, true).await;
    let op = app.admit("memory_project").await;
    let id = op["id"].as_str().unwrap();
    assert_eq!(app.post(id, "/execute").await["status"], "uncertain");
    app.stop();
    app.start().await;
    assert_eq!(app.post(id, "/reconcile").await["status"], "completed");
    assert_eq!(peer.0.lock().unwrap().entities.len(), 1);
    app.revoke().await;
    assert_eq!(app.post(id, "/cleanup").await["cleanup_confirmed"], true);
    app.stop();
    app.start().await;
    assert_eq!(app.post(id, "/cleanup").await["cleanup_confirmed"], true);
    assert_eq!(peer.0.lock().unwrap().deletes, 1);
    server.abort();
}

fn assert_private_absent(root: &std::path::Path) {
    fn decoded(value: &Value, out: &mut Vec<String>) {
        match value {
            Value::String(s) => out.push(s.clone()),
            Value::Array(values) => {
                if values.iter().all(|v| v.as_u64().is_some_and(|n| n <= 255)) {
                    out.push(
                        String::from_utf8_lossy(
                            &values
                                .iter()
                                .map(|v| v.as_u64().unwrap() as u8)
                                .collect::<Vec<_>>(),
                        )
                        .into_owned(),
                    );
                }
                for v in values {
                    decoded(v, out);
                }
            }
            Value::Object(values) => {
                for v in values.values() {
                    decoded(v, out)
                }
            }
            _ => (),
        }
    }
    for item in std::fs::read_dir(root).unwrap() {
        let path = item.unwrap().path();
        if path.is_dir() {
            assert_private_absent(&path);
            continue;
        }
        let bytes = std::fs::read(&path).unwrap();
        let raw = String::from_utf8_lossy(&bytes);
        let mut texts = vec![raw.into_owned()];
        if let Ok(v) = serde_json::from_slice::<Value>(&bytes) {
            decoded(&v, &mut texts);
        }
        for text in texts {
            for marker in [ORIGINAL, GENERATED, "Explain this synthetic example"] {
                assert!(
                    !text.contains(marker),
                    "private marker retained in {}",
                    path.display()
                );
            }
        }
    }
}

#[tokio::test]
async fn ax05_dropped_upload_response_never_reposts_after_restart() {
    let (peer, server) = Peer::start().await;
    peer.0.lock().unwrap().drop_upload_response = true;
    let mut app = App::new(&peer, true).await;
    let op = app.admit("uar_upload").await;
    let id = op["id"].as_str().unwrap();
    assert_eq!(app.post(id, "/execute").await["status"], "uncertain");
    app.stop();
    app.start().await;
    assert_eq!(app.post(id, "/reconcile").await["status"], "uncertain");
    assert_eq!(peer.0.lock().unwrap().uploads, 1);
    server.abort();
}

#[tokio::test]
async fn ax05_redirect_oversize_and_error_body_fail_without_followup_or_source_write() {
    for mode in ["redirect", "oversized", "error"] {
        let (peer, server) = Peer::start().await;
        peer.0.lock().unwrap().capability_mode = Some(mode.into());
        let app = App::new(&peer, true).await;
        let op = app.admit("uar_upload").await;
        let outcome = app.post(op["id"].as_str().unwrap(), "/execute").await;
        assert_eq!(outcome["status"], "failed");
        assert!(
            !outcome
                .to_string()
                .contains("synthetic-peer-private-error-marker")
        );
        assert_eq!(peer.0.lock().unwrap().requests, 1);
        assert_eq!(peer.0.lock().unwrap().uploads, 0);
        assert!(
            !std::fs::read_to_string(app.dir.path().join("data/state.json"))
                .unwrap()
                .contains("synthetic-peer-private-error-marker")
        );
        server.abort();
    }
}

#[tokio::test]
async fn ax02_wrong_instance_and_malformed_output_never_publish() {
    let (peer, server) = Peer::start().await;
    let app = App::new(&peer, true).await;
    peer.0.lock().unwrap().instance_override = Some("wrong-instance".into());
    let op = app.admit("uar_upload").await;
    assert_eq!(
        app.post(op["id"].as_str().unwrap(), "/execute").await["status"],
        "failed"
    );
    assert_eq!(peer.0.lock().unwrap().uploads, 0);
    peer.0.lock().unwrap().instance_override = None;
    app.upload().await;
    peer.0.lock().unwrap().malformed_output = true;
    let op = app.admit("uar_generate").await;
    let id = op["id"].as_str().unwrap();
    assert_eq!(app.post(id, "/execute").await["status"], "failed");
    assert_eq!(
        app.http
            .get(app.op_url(id, "/result"))
            .bearer_auth(TOKEN)
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::CONFLICT
    );
    server.abort();
}

#[tokio::test]
async fn ax02_held_out_duplicate_and_revoked_mapping_cannot_reach_generation() {
    let (peer, server) = Peer::start().await;
    let app = App::new(&peer, true).await;
    app.upload().await;
    let held=app.http.post(format!("{}/api/v1/profiles/{}/evidence",app.base,app.profile)).bearer_auth(TOKEN).json(&json!({"source_id":"synthetic:heldout","text":format!("{ORIGINAL}{EXCLUDED}"),"authorship":"human_edited_ai","context":{"channel":"synthetic","audience":"evaluation"},"permissions":{"consent_confirmed":true,"allowed_uses":["remote_projection","remote_embedding","generation","remote_retention"],"source_authority":"synthetic"},"split":"held_out","reviewed_spans":[{"start_byte":0,"end_byte":ORIGINAL.len(),"authorship":"human_original"},{"start_byte":ORIGINAL.len(),"end_byte":ORIGINAL.len()+EXCLUDED.len(),"authorship":"ai_generated"}],"span_review_confirmed":true})).send().await.unwrap();
    assert!(held.status().is_success());
    let before = peer.0.lock().unwrap().requests;
    let response=app.http.post(format!("{}/api/v1/profiles/{}/external-operations",app.base,app.profile)).bearer_auth(TOKEN).json(&json!({"kind":"uar_generate","evidence_ids":[app.evidence],"instruction":"Forbidden held-out use"})).send().await.unwrap();
    assert!(!response.status().is_success());
    assert_eq!(peer.0.lock().unwrap().requests, before);
    app.revoke().await;
    let response=app.http.post(format!("{}/api/v1/profiles/{}/external-operations",app.base,app.profile)).bearer_auth(TOKEN).json(&json!({"kind":"uar_generate","evidence_ids":[app.evidence],"instruction":"Forbidden revoked use"})).send().await.unwrap();
    assert!(!response.status().is_success());
    assert_eq!(peer.0.lock().unwrap().requests, before);
    server.abort();
}

#[tokio::test]
async fn ax04_graph_rejects_modified_mapped_content_and_forbidden_profile_reads() {
    let (peer, server) = Peer::start().await;
    let app = App::new(&peer, true).await;
    let op = app.admit("memory_project").await;
    let id = op["id"].as_str().unwrap();
    app.post(id, "/execute").await;
    let before = peer.0.lock().unwrap().requests;
    let denied = app
        .http
        .get(app.op_url(id, "/graph"))
        .bearer_auth("synthetic-other-tenant")
        .send()
        .await
        .unwrap();
    assert_eq!(denied.status(), StatusCode::NOT_FOUND);
    assert_eq!(peer.0.lock().unwrap().requests, before);
    for entity in peer.0.lock().unwrap().entities.values_mut() {
        entity["observations"] = json!(["foreign unexpected content"]);
    }
    let rejected = app
        .http
        .get(app.op_url(id, "/graph"))
        .bearer_auth(TOKEN)
        .send()
        .await
        .unwrap();
    assert_eq!(rejected.status(), StatusCode::BAD_REQUEST);
    assert!(
        !rejected
            .text()
            .await
            .unwrap()
            .contains("foreign unexpected content")
    );
    server.abort();
}
