//! Real application/process/filesystem and HTTP composition boundary.
//! The peer is a deterministic synthetic HTTP fixture, never a language model.
use axum::{Json, Router, extract::State, response::IntoResponse, routing::post};
use reqwest::{Client, Response, StatusCode};
use serde_json::{Value, json};
use std::{
    net::TcpListener,
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::sync::Notify;

const OWNER: &str = "synthetic-composition-owner";
const PEER: &str = "synthetic-composition-peer";
const FOREIGN: &str = "synthetic-composition-foreign";
const MISSING_CREDENTIAL: &str = "ADT_SYNTHETIC_COMPOSITION_MISSING_CREDENTIAL";
const ORIGINAL: &str = "SYNTHETIC_SELECTED_7341. A useful result needs observable evidence before a person can rely on it.";
const HELD_OUT: &str =
    "SYNTHETIC_HELDOUT_9571. Explain the result plainly and keep the uncertainty visible.";
const UNSELECTED: &str = "SYNTHETIC_UNSELECTED_3942. This source was not selected for composition.";
const FOREIGN_SOURCE: &str =
    "SYNTHETIC_FOREIGN_5842. Another profile has unrelated private sources.";

#[derive(Clone)]
struct PeerState {
    requests: Arc<Mutex<Vec<Value>>>,
    mode: Arc<Mutex<String>>,
    release: Arc<Notify>,
}

struct Peer {
    endpoint: String,
    state: PeerState,
    task: tokio::task::JoinHandle<()>,
}

impl Drop for Peer {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl Peer {
    async fn new() -> Self {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endpoint = format!("http://{}/v1", listener.local_addr().unwrap());
        let state = PeerState {
            requests: Arc::new(Mutex::new(Vec::new())),
            mode: Arc::new(Mutex::new("good".into())),
            release: Arc::new(Notify::new()),
        };
        let router = Router::new()
            .route("/v1/chat/completions", post(completion))
            .with_state(state.clone());
        let task = tokio::spawn(async move {
            axum::serve(listener, router).await.unwrap();
        });
        Self {
            endpoint,
            state,
            task,
        }
    }

    fn count(&self) -> usize {
        self.state.requests.lock().unwrap().len()
    }
    fn mode(&self, value: &str) {
        *self.state.mode.lock().unwrap() = value.into();
    }

    async fn wait_for(&self, count: usize) {
        for _ in 0..100 {
            if self.count() >= count {
                return;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        panic!("synthetic peer did not receive expected request");
    }
}

async fn completion(
    State(state): State<PeerState>,
    Json(request): Json<Value>,
) -> axum::response::Response {
    state.requests.lock().unwrap().push(request.clone());
    let mode = state.mode.lock().unwrap().clone();
    if mode == "redirect" {
        return (
            StatusCode::TEMPORARY_REDIRECT,
            [("location", "/v1/chat/completions")],
            "",
        )
            .into_response();
    }
    if mode == "response_large" {
        return "x".repeat(2048).into_response();
    }
    if mode == "drop" {
        return (
            StatusCode::OK,
            axum::body::Body::from_stream(futures::stream::once(async {
                Err::<axum::body::Bytes, _>(std::io::Error::other(
                    "synthetic dropped composition response",
                ))
            })),
        )
            .into_response();
    }
    if mode == "held" {
        state.release.notified().await;
    }
    if mode == "timeout" {
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
    let input: Value =
        serde_json::from_str(request["messages"][1]["content"].as_str().unwrap()).unwrap();
    let source = &input["excerpts"][0];
    let claim = "A useful result needs observable evidence before a person can rely on it.";
    let mut candidate = json!({
        "opening":format!("A teammate says the change is finished, but you still cannot tell what worked. {claim}"),
        "mechanism":"Write down the outcome and the conditions that matter. Compare each observation with the outcome it can actually support.",
        "conclusion":"Use the worksheet for one pending task. Leave missing observations unverified rather than treating a confident report as evidence.",
        "citations":[{"section":"opening","claim":claim,"evidence_id":source["evidence_id"],"content_sha256":source["content_sha256"],"start_byte":source["start_byte"],"end_byte":source["end_byte"]}],
        "artifact":{"description":"An editable completion worksheet","content":"| Required outcome | Observation | State |\n|---|---|---|\n| Read after restart | Not observed | unverified |","use_instructions":"Copy the worksheet and replace its row with a real task and observation.","expected_result":"Each required result has evidence or an explicit unverified state."}
    });
    if mode == "bad_citation" {
        candidate["citations"][0]["evidence_id"] = json!("foreign-evidence");
    }
    if mode == "fabricated_verification" {
        candidate["artifact"]["verification"] = json!({"status":"pass"});
    }
    let mut response = json!({"id":"synthetic-completion","model":"synthetic-resolved-model","choices":[{"index":0,"finish_reason":"stop","message":{"role":"assistant","content":serde_json::to_string(&candidate).unwrap()}}]});
    match mode.as_str() {
        "tools" => {
            response["choices"][0]["message"]["tool_calls"] = json!([{"id":"synthetic-tool","type":"function","function":{"name":"write_file","arguments":"{}"}}])
        }
        "refusal" => response["choices"][0]["message"]["refusal"] = json!("Synthetic refusal"),
        "length" => response["choices"][0]["finish_reason"] = json!("length"),
        "invalid_json" => {
            response["choices"][0]["message"]["content"] = json!("not a JSON candidate")
        }
        _ => (),
    }
    Json(response).into_response()
}

struct Server {
    directory: tempfile::TempDir,
    config_path: PathBuf,
    config: Value,
    base: String,
    child: Option<Child>,
    http: Client,
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop();
    }
}

impl Server {
    async fn new() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        drop(listener);
        let base = format!("http://{address}");
        let principals: Vec<Value> = [(OWNER,"composition-tenant","owner"),(PEER,"composition-tenant","peer"),(FOREIGN,"other-tenant","foreign")].into_iter().map(|(token,tenant,subject)| json!({
            "token_sha256":adt_server::sha256(token.as_bytes()),
            "principal":{"tenant_id":tenant,"subject":subject,"profile_ids":["*"],"can_create_profiles":true}
        })).collect();
        let config = json!({"bind":address.to_string(),"data_root":directory.path().join("data"),"admin_root":null,"allowed_hosts":[address.to_string()],"allowed_origins":[base],"principals":principals,"adapters":{}});
        let config_path = directory.path().join("config.json");
        let mut server = Self {
            directory,
            config_path,
            config,
            base,
            child: None,
            http: Client::builder()
                .no_proxy()
                .redirect(reqwest::redirect::Policy::none())
                .timeout(Duration::from_secs(10))
                .build()
                .unwrap(),
        };
        server.start().await;
        server
    }

    async fn start(&mut self) {
        std::fs::write(&self.config_path, serde_json::to_vec(&self.config).unwrap()).unwrap();
        self.child = Some(
            Command::new(env!("CARGO_BIN_EXE_adt-server"))
                .arg("--config")
                .arg(&self.config_path)
                .env_remove(MISSING_CREDENTIAL)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::inherit())
                .spawn()
                .unwrap(),
        );
        for _ in 0..100 {
            if let Some(status) = self.child.as_mut().unwrap().try_wait().unwrap() {
                panic!("composition server exited: {status}");
            }
            if self
                .http
                .get(format!("{}/api/v1/capabilities", self.base))
                .bearer_auth(OWNER)
                .send()
                .await
                .is_ok_and(|r| r.status().is_success())
            {
                return;
            }
            tokio::time::sleep(Duration::from_millis(40)).await;
        }
        panic!("composition server did not become ready");
    }

    fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            child.wait().unwrap();
        }
    }

    async fn restart(&mut self) {
        self.stop();
        self.start().await;
    }

    async fn enable(&mut self, profile: &str, peer: &Peer, timeout_ms: u64) {
        self.config["composition"] = json!({"enabled":true,"grants":[{
            "tenant_id":"composition-tenant","subject":"owner","profile_id":profile,
            "endpoint":peer.endpoint,"provider":"synthetic-peer","model":"synthetic-request-model","credential_env":null,
            "qualification_receipt":"Local deterministic HTTP fixture; no live provider",
            "authorization_receipt":"Synthetic fixtures only","retention_scope":"In-memory test capture only",
            "max_completion_tokens":4096,
            "http":{"mode":"synthetic_loopback","timeout_ms":timeout_ms,"max_request_bytes":1048576,"max_response_bytes":1048576}
        }]});
        self.restart().await;
    }

    async fn get(&self, route: &str, token: &str) -> Response {
        self.http
            .get(format!("{}{route}", self.base))
            .bearer_auth(token)
            .send()
            .await
            .unwrap()
    }
    async fn post(&self, route: &str, token: &str, value: &Value) -> Response {
        self.http
            .post(format!("{}{route}", self.base))
            .bearer_auth(token)
            .json(value)
            .send()
            .await
            .unwrap()
    }
    async fn profile(&self) -> String {
        ok(self
            .post(
                "/api/v1/profiles",
                OWNER,
                &json!({"name":"Synthetic composition author"}),
            )
            .await)
        .await["id"]
            .as_str()
            .unwrap()
            .into()
    }
    async fn add(
        &self,
        profile: &str,
        source: &str,
        text: &str,
        split: &str,
        permission: bool,
    ) -> Value {
        let uses = if split == "held_out" {
            vec!["evaluation"]
        } else if permission {
            vec![
                "voice_analysis",
                "generation",
                "external_generation",
                "remote_retention",
            ]
        } else {
            vec!["voice_analysis", "generation"]
        };
        ok(self.post(&format!("/api/v1/profiles/{profile}/evidence"),OWNER,&json!({"source_id":source,"text":text,"authorship":"human_original","context":{"channel":"article","audience":"software builders","occurred_at":null},"permissions":{"consent_confirmed":true,"allowed_uses":uses,"source_authority":"Synthetic test fixture"},"split":split,"reviewed_spans":[{"start_byte":0,"end_byte":text.len(),"authorship":"human_original"}],"span_review_confirmed":true})).await).await
    }
    async fn prepare(&self, profile: &str, evidence: &str) -> Value {
        let p = ok(self
            .get(&format!("/api/v1/profiles/{profile}"), OWNER)
            .await)
        .await;
        ok(self.post(&format!("/api/v1/profiles/{profile}/articles"),OWNER,&json!({"expected_version":p["version"],"evidence_ids":[evidence],"brief":{"title":"What can you rely on after an agent finishes?","reader_problem":"A confident report leaves the actual result unclear.","reader_stakes":"Someone needs to decide whether the change is safe to rely on.","audience":"software builders","channel":"article","purpose":"Explain a practical evidence worksheet.","mechanism":"Compare observations with a bounded promised outcome.","desired_artifact":"An editable completion worksheet."}})).await).await
    }
}

async fn ok(response: Response) -> Value {
    let status = response.status();
    let headers = response.headers().clone();
    let body = response.text().await.unwrap();
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(headers["cache-control"], "no-store");
    serde_json::from_str(&body).unwrap()
}

fn route(profile: &str, packet: &Value) -> String {
    format!(
        "/api/v1/profiles/{profile}/articles/{}",
        packet["metadata"]["id"].as_str().unwrap()
    )
}
fn input(preview: &Value, id: &str) -> Value {
    json!({"expected_version":preview["expected_version"],"expected_revision":preview["expected_revision"],"request_sha256":preview["request_sha256"],"request_id":id})
}
fn absent(value: &Value, markers: &[&str]) {
    let s = serde_json::to_string(value).unwrap();
    for marker in markers {
        assert!(!s.contains(marker), "leaked {marker}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn selected_composition_evaluation_export_and_exact_replay_survive_restart() {
    let peer = Peer::new().await;
    let mut server = Server::new().await;
    let profile = server.profile().await;
    let selected = server
        .add(&profile, "selected", ORIGINAL, "training", true)
        .await;
    server
        .add(&profile, "heldout", HELD_OUT, "held_out", false)
        .await;
    server
        .add(&profile, "unselected", UNSELECTED, "training", true)
        .await;
    let foreign = server.profile().await;
    server
        .add(&foreign, "foreign", FOREIGN_SOURCE, "training", true)
        .await;
    let packet = server
        .prepare(&profile, selected["id"].as_str().unwrap())
        .await;
    let route = route(&profile, &packet);
    let disabled = ok(server.get(&format!("{route}/composition"), OWNER).await).await;
    assert_eq!(disabled["available"], false);
    assert_eq!(disabled["request"], Value::Null);
    assert!(
        !server
            .post(
                &format!("{route}/compose"),
                OWNER,
                &input(&disabled, "disabled")
            )
            .await
            .status()
            .is_success()
    );
    assert_eq!(peer.count(), 0);
    server.enable(&profile, &peer, 10_000).await;
    let ungranted = ok(server.get(&format!("{route}/composition"), PEER).await).await;
    assert_eq!(ungranted["available"], false);
    assert_eq!(ungranted["destination"], Value::Null);
    assert_eq!(
        server
            .get(&format!("{route}/composition"), FOREIGN)
            .await
            .status(),
        StatusCode::NOT_FOUND
    );
    let preview = ok(server.get(&format!("{route}/composition"), OWNER).await).await;
    assert_eq!(preview["available"], true);
    let mut stale = input(&preview, "stale-request");
    stale["request_sha256"] = json!("0".repeat(64));
    assert_eq!(
        server
            .post(&format!("{route}/compose"), OWNER, &stale)
            .await
            .status(),
        StatusCode::CONFLICT
    );
    assert_eq!(peer.count(), 0);
    for (token, id) in [(PEER, "ungranted-subject"), (FOREIGN, "foreign-tenant")] {
        assert!(
            !server
                .post(&format!("{route}/compose"), token, &input(&preview, id))
                .await
                .status()
                .is_success(),
            "{id} must not compose"
        );
    }
    assert_eq!(peer.count(), 0);
    let request = input(&preview, "first-composition");
    let draft = ok(server
        .post(&format!("{route}/compose"), OWNER, &request)
        .await)
    .await;
    assert_eq!(peer.count(), 1);
    assert_eq!(draft["composition_attempt"]["status"], "succeeded");
    assert_eq!(
        draft["draft"]["input"]["provenance"]["authorship"],
        "ai_generated"
    );
    assert_eq!(
        draft["draft"]["input"]["provenance"]["model"],
        "synthetic-resolved-model"
    );
    assert_eq!(
        draft["draft"]["input"]["artifact"]["verification"]["status"],
        "not_run"
    );
    let captured = peer.state.requests.lock().unwrap()[0].clone();
    assert_eq!(captured, preview["request"]);
    assert_eq!(captured["tool_choice"], "none");
    assert_eq!(captured["n"], 1);
    assert_eq!(captured["stream"], false);
    assert_eq!(captured["store"], false);
    assert_eq!(captured["max_completion_tokens"], 4096);
    assert_eq!(captured["response_format"], json!({"type":"json_object"}));
    let mut fields: Vec<&str> = captured
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    fields.sort_unstable();
    assert_eq!(
        fields,
        [
            "max_completion_tokens",
            "messages",
            "model",
            "n",
            "response_format",
            "store",
            "stream",
            "tool_choice"
        ]
    );
    let messages = captured["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 2);
    assert_eq!(messages[0]["role"], "system");
    assert_eq!(messages[1]["role"], "user");
    for key in [
        "tools",
        "session_id",
        "agent_id",
        "memory",
        "knowledge_base",
        "attachments",
    ] {
        assert!(captured.get(key).is_none());
    }
    absent(&captured, &[HELD_OUT, UNSELECTED, FOREIGN_SOURCE]);
    let data: Value =
        serde_json::from_str(captured["messages"][1]["content"].as_str().unwrap()).unwrap();
    assert_eq!(data["excerpts"].as_array().unwrap().len(), 1);
    assert_eq!(data["excerpts"][0]["text"], ORIGINAL);
    assert_eq!(data.as_object().unwrap().len(), 3);
    let evaluation = ok(server.get(&format!("{route}/evaluation"), OWNER).await).await;
    assert_eq!(evaluation["human_voice_verdict"], "pending");
    assert_eq!(evaluation["held_out"].as_array().unwrap().len(), 1);
    let exported = ok(server.get(&format!("{route}/export"), OWNER).await).await;
    assert_eq!(
        exported["manifest"]["composition_attempt"]["status"],
        "succeeded"
    );
    absent(&exported, &[HELD_OUT, UNSELECTED, FOREIGN_SOURCE]);
    server.restart().await;
    assert_eq!(
        ok(server.get(&format!("{route}/export"), OWNER).await).await,
        exported
    );
    let replay = ok(server
        .post(&format!("{route}/compose"), OWNER, &request)
        .await)
    .await;
    assert_eq!(replay["draft"]["sha256"], draft["draft"]["sha256"]);
    assert_eq!(peer.count(), 1, "replay must not regenerate");
    assert!(server.directory.path().join("data").is_dir());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn missing_permission_and_changed_binding_do_not_dispatch() {
    let peer = Peer::new().await;
    let mut server = Server::new().await;
    let profile = server.profile().await;
    let local = server
        .add(&profile, "local-only", ORIGINAL, "training", false)
        .await;
    let packet = server
        .prepare(&profile, local["id"].as_str().unwrap())
        .await;
    let local_route = route(&profile, &packet);
    server.enable(&profile, &peer, 10_000).await;
    let blocked = ok(server
        .get(&format!("{local_route}/composition"), OWNER)
        .await)
    .await;
    assert_eq!(blocked["available"], false);
    assert_eq!(blocked["request"], Value::Null);
    assert!(!server.post(&format!("{local_route}/compose"),OWNER,&json!({"expected_version":packet["metadata"]["profile_version"],"expected_revision":0,"request_sha256":"0".repeat(64),"request_id":"no-permission"})).await.status().is_success());
    let permitted = server
        .add(
            &profile,
            "permitted",
            "Synthetic independently permitted source with a usable result.",
            "training",
            true,
        )
        .await;
    let packet = server
        .prepare(&profile, permitted["id"].as_str().unwrap())
        .await;
    let route = route(&profile, &packet);
    let preview = ok(server.get(&format!("{route}/composition"), OWNER).await).await;
    server.config["composition"]["grants"][0]["http"]["timeout_ms"] = json!(9000);
    server.restart().await;
    assert_eq!(
        server
            .post(
                &format!("{route}/compose"),
                OWNER,
                &input(&preview, "stale-binding")
            )
            .await
            .status(),
        StatusCode::CONFLICT
    );
    assert_eq!(peer.count(), 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn incomplete_tool_refusal_and_invalid_results_block_redispatch_after_restart() {
    let peer = Peer::new().await;
    let mut server = Server::new().await;
    let profile = server.profile().await;
    let selected = server
        .add(&profile, "selected", ORIGINAL, "training", true)
        .await;
    server.enable(&profile, &peer, 10_000).await;
    for mode in [
        "tools",
        "refusal",
        "length",
        "invalid_json",
        "fabricated_verification",
        "bad_citation",
    ] {
        peer.mode(mode);
        let packet = server
            .prepare(&profile, selected["id"].as_str().unwrap())
            .await;
        let route = route(&profile, &packet);
        let preview = ok(server.get(&format!("{route}/composition"), OWNER).await).await;
        let request = input(&preview, mode);
        let count = peer.count();
        assert!(
            !server
                .post(&format!("{route}/compose"), OWNER, &request)
                .await
                .status()
                .is_success()
        );
        assert_eq!(peer.count(), count + 1);
        let blocked = ok(server.get(&format!("{route}/composition"), OWNER).await).await;
        assert_eq!(blocked["available"], false);
        assert_eq!(blocked["attempt"]["status"], "uncertain");
        assert_eq!(
            ok(server.get(&route, OWNER).await).await["draft"],
            Value::Null
        );
        assert_eq!(
            server
                .post(&format!("{route}/compose"), OWNER, &request)
                .await
                .status(),
            StatusCode::CONFLICT
        );
        assert_eq!(peer.count(), count + 1);
        if mode == "tools" {
            server.restart().await;
            assert_eq!(
                server
                    .post(&format!("{route}/compose"), OWNER, &request)
                    .await
                    .status(),
                StatusCode::CONFLICT
            );
            assert_eq!(peer.count(), count + 1);
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn composition_route_enforces_credential_timing_byte_bounds_and_no_retry() {
    let peer = Peer::new().await;
    let mut server = Server::new().await;
    let profile = server.profile().await;
    let selected = server
        .add(&profile, "selected", ORIGINAL, "training", true)
        .await;
    server.enable(&profile, &peer, 10_000).await;

    // Given a missing synthetic credential, startup and preview still succeed.
    // Only an admitted POST resolves it; a stale binding never creates an attempt.
    server.config["composition"]["grants"][0]["credential_env"] = json!(MISSING_CREDENTIAL);
    server.restart().await;
    let packet = server
        .prepare(&profile, selected["id"].as_str().unwrap())
        .await;
    let credential_route = route(&profile, &packet);
    let preview = ok(server
        .get(&format!("{credential_route}/composition"), OWNER)
        .await)
    .await;
    assert_eq!(preview["available"], true);
    assert_eq!(preview["attempt"], Value::Null);
    let request = input(&preview, "missing-credential");
    let mut stale = request.clone();
    stale["request_sha256"] = json!("0".repeat(64));
    assert_eq!(
        server
            .post(&format!("{credential_route}/compose"), OWNER, &stale)
            .await
            .status(),
        StatusCode::CONFLICT
    );
    assert_eq!(
        ok(server
            .get(&format!("{credential_route}/composition"), OWNER)
            .await)
        .await["attempt"],
        Value::Null
    );
    let denied = server
        .post(&format!("{credential_route}/compose"), OWNER, &request)
        .await;
    assert_eq!(denied.status(), StatusCode::BAD_REQUEST);
    assert!(
        denied
            .text()
            .await
            .unwrap()
            .contains("Configured composition credential is unavailable")
    );
    let failed = ok(server
        .get(&format!("{credential_route}/composition"), OWNER)
        .await)
    .await;
    assert_eq!(failed["attempt"]["status"], "failed");
    assert_eq!(
        server
            .post(&format!("{credential_route}/compose"), OWNER, &request)
            .await
            .status(),
        StatusCode::CONFLICT
    );
    assert_eq!(peer.count(), 0);
    eprintln!(
        "AC-06 credential timing: absent credential permits startup/preview; stale POST has no attempt; admitted POST fails locally with zero dispatches."
    );

    // Given a too-small request cap, both preview and POST fail before admission.
    server.config["composition"]["grants"][0]["credential_env"] = Value::Null;
    server.restart().await;
    let packet = server
        .prepare(&profile, selected["id"].as_str().unwrap())
        .await;
    let bounded_route = route(&profile, &packet);
    let preview = ok(server
        .get(&format!("{bounded_route}/composition"), OWNER)
        .await)
    .await;
    server.config["composition"]["grants"][0]["http"]["max_request_bytes"] = json!(1);
    server.restart().await;
    assert_eq!(
        server
            .get(&format!("{bounded_route}/composition"), OWNER)
            .await
            .status(),
        StatusCode::BAD_REQUEST
    );
    let denied = server
        .post(
            &format!("{bounded_route}/compose"),
            OWNER,
            &input(&preview, "request-bound"),
        )
        .await;
    assert_eq!(denied.status(), StatusCode::BAD_REQUEST);
    assert!(
        denied
            .text()
            .await
            .unwrap()
            .contains("exceeds its configured byte bound")
    );
    assert_eq!(
        ok(server.get(&bounded_route, OWNER).await).await["composition_attempt"],
        Value::Null
    );
    assert_eq!(peer.count(), 0);
    eprintln!(
        "AC-06 request bound: oversized selected request has no admission and zero dispatches."
    );

    server.config["composition"]["grants"][0]["http"]["max_request_bytes"] = json!(1048576);
    // Each dispatched failure is uncertain. The same request after a real server
    // restart cannot issue another POST, follow a redirect, or commit a draft.
    for mode in ["response_large", "redirect", "drop"] {
        peer.mode(mode);
        server.config["composition"]["grants"][0]["http"]["max_response_bytes"] =
            json!(if mode == "response_large" {
                128
            } else {
                1048576
            });
        server.restart().await;
        let packet = server
            .prepare(&profile, selected["id"].as_str().unwrap())
            .await;
        let article_route = route(&profile, &packet);
        let preview = ok(server
            .get(&format!("{article_route}/composition"), OWNER)
            .await)
        .await;
        let request = input(&preview, mode);
        let before = peer.count();
        assert_eq!(
            server
                .post(&format!("{article_route}/compose"), OWNER, &request)
                .await
                .status(),
            StatusCode::BAD_GATEWAY,
            "{mode}"
        );
        assert_eq!(
            peer.count(),
            before + 1,
            "{mode} must dispatch exactly once"
        );
        server.restart().await;
        let blocked = ok(server
            .get(&format!("{article_route}/composition"), OWNER)
            .await)
        .await;
        assert_eq!(blocked["available"], false, "{mode}");
        assert_eq!(blocked["attempt"]["status"], "uncertain", "{mode}");
        assert_eq!(
            ok(server.get(&article_route, OWNER).await).await["draft"],
            Value::Null,
            "{mode}"
        );
        assert_eq!(
            server
                .post(&format!("{article_route}/compose"), OWNER, &request)
                .await
                .status(),
            StatusCode::CONFLICT,
            "{mode}"
        );
        assert_eq!(
            peer.count(),
            before + 1,
            "{mode} must not retry after restart"
        );
        eprintln!(
            "AC-06 {mode}: one dispatch; no draft; persisted uncertainty blocks redispatch after restart."
        );
    }

    // A source needs each permission independently, not merely one of the pair.
    for missing in ["external_generation", "remote_retention"] {
        let text = format!("{ORIGINAL} Synthetic missing permission: {missing}.");
        let uses: Vec<_> = [
            "voice_analysis",
            "generation",
            "external_generation",
            "remote_retention",
        ]
        .into_iter()
        .filter(|permission| *permission != missing)
        .collect();
        let evidence = ok(server.post(&format!("/api/v1/profiles/{profile}/evidence"), OWNER, &json!({
            "source_id":format!("missing-{missing}"),"text":text,"authorship":"human_original",
            "context":{"channel":"article","audience":"software builders","occurred_at":null},
            "permissions":{"consent_confirmed":true,"allowed_uses":uses,"source_authority":"Synthetic test fixture"},
            "split":"training","reviewed_spans":[{"start_byte":0,"end_byte":text.len(),"authorship":"human_original"}],"span_review_confirmed":true
        })).await).await;
        let packet = server
            .prepare(&profile, evidence["id"].as_str().unwrap())
            .await;
        let article_route = route(&profile, &packet);
        let preview = ok(server
            .get(&format!("{article_route}/composition"), OWNER)
            .await)
        .await;
        assert_eq!(preview["available"], false, "{missing}");
        assert_eq!(preview["request"], Value::Null, "{missing}");
        let mut request = input(&preview, missing);
        request["request_sha256"] = json!("0".repeat(64));
        let before = peer.count();
        assert_eq!(
            server
                .post(&format!("{article_route}/compose"), OWNER, &request)
                .await
                .status(),
            StatusCode::NOT_FOUND,
            "{missing}"
        );
        assert_eq!(
            ok(server.get(&article_route, OWNER).await).await["composition_attempt"],
            Value::Null,
            "{missing}"
        );
        assert_eq!(peer.count(), before, "{missing} must prevent dispatch");
        eprintln!("AC-06 missing {missing}: preview unavailable; no admission; no dispatch.");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn permission_edits_preserve_originals_and_invalidate_article_work_across_restart() {
    let peer = Peer::new().await;
    let mut server = Server::new().await;
    let profile = server.profile().await;
    let selected = server
        .add(&profile, "permission-selected", ORIGINAL, "training", true)
        .await;
    server
        .add(&profile, "permission-heldout", HELD_OUT, "held_out", false)
        .await;
    let evidence_id = selected["id"].as_str().unwrap();
    let permission_route = format!("/api/v1/profiles/{profile}/evidence/{evidence_id}/permissions");
    let state_path = server.directory.path().join("data").join("state.json");
    server.enable(&profile, &peer, 10_000).await;

    // Given an existing selected original, establish a usable draft and export.
    let packet = server.prepare(&profile, evidence_id).await;
    let article_route = route(&profile, &packet);
    let preview = ok(server
        .get(&format!("{article_route}/composition"), OWNER)
        .await)
    .await;
    let original_request = input(&preview, "before-permission-edit");
    let composed = ok(server
        .post(
            &format!("{article_route}/compose"),
            OWNER,
            &original_request,
        )
        .await)
    .await;
    assert!(!composed["draft"].is_null());
    assert_eq!(
        ok(server
            .get(&format!("{article_route}/evaluation"), OWNER)
            .await)
        .await["held_out"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ok(server.get(&format!("{article_route}/export"), OWNER).await).await["manifest"]["composition_attempt"]
            ["status"],
        "succeeded"
    );
    assert_eq!(peer.count(), 1);

    let original_permissions = selected["permissions"].clone();
    let mut reduced = original_permissions.clone();
    reduced["allowed_uses"] = json!(["voice_analysis", "external_generation", "remote_retention"]);
    let initial_version = preview["expected_version"].as_u64().unwrap();
    let update = json!({"expected_version":initial_version,"permissions":reduced});
    let evidence_route = format!("/api/v1/profiles/{profile}/evidence");
    let before = ok(server.get(&evidence_route, OWNER).await).await;
    assert_eq!(before["profile"]["version"], initial_version);
    assert_eq!(before["profile"]["id"], profile);
    let assert_permission_snapshot = |snapshot: &Value| {
        let source = snapshot["evidence"]
            .as_array()
            .unwrap()
            .iter()
            .find(|source| source["id"] == evidence_id)
            .unwrap();
        match snapshot["profile"]["version"].as_u64().unwrap() {
            version if version == initial_version => assert_eq!(
                source["permissions"], original_permissions,
                "old profile version must carry old permissions"
            ),
            version if version == initial_version + 1 => assert_eq!(
                source["permissions"], reduced,
                "new profile version must carry new permissions"
            ),
            version => panic!("unexpected concurrent snapshot version {version}"),
        }
    };
    assert_permission_snapshot(&before);
    // These requests race through the real HTTP server. A snapshot may linearize
    // before or after the edit, but cannot bind old permissions to a new version.
    let (edited, concurrent_read) = tokio::join!(
        server.post(&permission_route, OWNER, &update),
        server.get(&evidence_route, OWNER),
    );
    let changed = ok(edited).await;
    let concurrent = ok(concurrent_read).await;
    assert_permission_snapshot(&concurrent);
    let after = ok(server.get(&evidence_route, OWNER).await).await;
    assert_eq!(after["profile"]["version"], initial_version + 1);
    assert_permission_snapshot(&after);
    eprintln!(
        "Permission snapshot: before, concurrent and after HTTP reads bind permissions to one profile version; concurrent read observed version {}.",
        concurrent["profile"]["version"]
    );
    assert_eq!(changed["changed"], true);
    assert_eq!(changed["profile_version"], initial_version + 1);
    let preserved_fields = [
        "id",
        "profile_id",
        "tenant_id",
        "source_id",
        "text",
        "content_sha256",
        "created_at",
        "revoked_at",
        "authorship",
        "context",
        "reviewed_spans",
        "span_review",
        "span_review_confirmed",
        "split",
    ];
    for field in preserved_fields {
        assert_eq!(
            changed["evidence"][field], selected[field],
            "permission edit changed original field {field}"
        );
    }
    let history = &changed["evidence"]["permission_history"];
    assert_eq!(history.as_array().unwrap().len(), 1);
    assert_eq!(history[0]["previous"], original_permissions);
    assert_eq!(history[0]["updated"], reduced);
    assert_eq!(history[0]["changed_by"], "owner");
    assert_eq!(history[0]["profile_version"], initial_version + 1);
    assert!(!history[0]["changed_at"].as_str().unwrap().is_empty());
    for suffix in ["", "/evaluation", "/export", "/composition"] {
        assert_eq!(
            server
                .get(&format!("{article_route}{suffix}"), OWNER)
                .await
                .status(),
            StatusCode::CONFLICT,
            "generation removal must invalidate {suffix}"
        );
    }
    assert_eq!(
        server
            .post(
                &format!("{article_route}/compose"),
                OWNER,
                &original_request
            )
            .await
            .status(),
        StatusCode::CONFLICT
    );
    assert_eq!(peer.count(), 1);
    server.restart().await;
    let sources = ok(server
        .get(&format!("/api/v1/profiles/{profile}/evidence"), OWNER)
        .await)
    .await;
    assert_eq!(sources["profile"]["version"], changed["profile_version"]);
    assert_eq!(
        sources["evidence"]
            .as_array()
            .unwrap()
            .iter()
            .find(|source| source["id"] == evidence_id)
            .unwrap(),
        &changed["evidence"]
    );
    assert_eq!(
        server
            .get(&format!("{article_route}/export"), OWNER)
            .await
            .status(),
        StatusCode::CONFLICT
    );
    eprintln!(
        "Permission edit: generation removal preserves original bytes/review and operator audit across restart; old draft/evaluation/export/preview are invalidated with no redispatch."
    );

    // Restoring a use advances version but cannot resurrect the old article.
    let restored = ok(server.post(&permission_route, OWNER, &json!({"expected_version":changed["profile_version"],"permissions":original_permissions})).await).await;
    assert_eq!(restored["profile_version"], initial_version + 2);
    assert_eq!(
        restored["evidence"]["permission_history"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        server.get(&article_route, OWNER).await.status(),
        StatusCode::CONFLICT
    );
    let restore_input = json!({"expected_version":restored["profile_version"],"permissions":restored["evidence"]["permissions"]});
    let before_noop = std::fs::read(&state_path).unwrap();
    let noop = ok(server.post(&permission_route, OWNER, &restore_input).await).await;
    assert_eq!(noop["changed"], false);
    assert_eq!(noop["profile_version"], restored["profile_version"]);
    assert_eq!(noop["evidence"], restored["evidence"]);
    assert_eq!(std::fs::read(&state_path).unwrap(), before_noop);

    // Reject stale, foreign-tenant and body-smuggled authority edits atomically.
    let baseline = std::fs::read(&state_path).unwrap();
    assert_eq!(
        server
            .post(&permission_route, OWNER, &update)
            .await
            .status(),
        StatusCode::CONFLICT
    );
    assert_eq!(
        server
            .post(&permission_route, FOREIGN, &restore_input)
            .await
            .status(),
        StatusCode::NOT_FOUND
    );
    let mut forged = restore_input.clone();
    forged["changed_by"] = json!("someone-else");
    assert_eq!(
        server
            .post(&permission_route, OWNER, &forged)
            .await
            .status(),
        StatusCode::BAD_REQUEST
    );
    let mut nested = restore_input.clone();
    nested["permissions"]["provider_grant"] = json!(true);
    assert_eq!(
        server
            .post(&permission_route, OWNER, &nested)
            .await
            .status(),
        StatusCode::BAD_REQUEST
    );
    assert_eq!(std::fs::read(&state_path).unwrap(), baseline);
    eprintln!(
        "Permission edit: restore advances version without resurrecting old work; no-op, stale, foreign and unknown-field requests leave canonical state unchanged."
    );

    // Local evidence consent never substitutes for the explicit provider grant.
    server.config["composition"]["enabled"] = json!(false);
    server.restart().await;
    let fresh_packet = server.prepare(&profile, evidence_id).await;
    let fresh_route = route(&profile, &fresh_packet);
    let disabled = ok(server
        .get(&format!("{fresh_route}/composition"), OWNER)
        .await)
    .await;
    assert_eq!(disabled["available"], false);
    let mut denied_request = input(&disabled, "no-grant-after-restore");
    denied_request["request_sha256"] = json!("0".repeat(64));
    assert_eq!(
        server
            .post(&format!("{fresh_route}/compose"), OWNER, &denied_request)
            .await
            .status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(peer.count(), 1);
    server.config["composition"]["enabled"] = json!(true);
    server.restart().await;
    let fresh_preview = ok(server
        .get(&format!("{fresh_route}/composition"), OWNER)
        .await)
    .await;
    assert_eq!(fresh_preview["available"], true);
    let fresh = ok(server
        .post(
            &format!("{fresh_route}/compose"),
            OWNER,
            &input(&fresh_preview, "after-explicit-grant"),
        )
        .await)
    .await;
    assert_eq!(fresh["composition_attempt"]["status"], "succeeded");
    assert_eq!(peer.count(), 2);
    eprintln!(
        "Permission edit: a fresh packet composes only after explicit destination enablement; permission restoration itself sends nothing."
    );

    // A later permission withdrawal fences a response already in flight.
    peer.mode("held");
    let pending_packet = server.prepare(&profile, evidence_id).await;
    let pending_route = route(&profile, &pending_packet);
    let pending_preview = ok(server
        .get(&format!("{pending_route}/composition"), OWNER)
        .await)
    .await;
    let pending_request = input(&pending_preview, "permission-edit-during-request");
    let url = format!("{}{pending_route}/compose", server.base);
    let http = server.http.clone();
    let pending = tokio::spawn(async move {
        http.post(url)
            .bearer_auth(OWNER)
            .json(&pending_request)
            .send()
            .await
            .unwrap()
    });
    peer.wait_for(3).await;
    let mut empty = original_permissions.clone();
    empty["allowed_uses"] = json!([]);
    let withdrawn = ok(server
        .post(
            &permission_route,
            OWNER,
            &json!({"expected_version":restored["profile_version"],"permissions":empty}),
        )
        .await)
    .await;
    assert_eq!(
        withdrawn["evidence"]["permissions"]["allowed_uses"],
        json!([])
    );
    peer.state.release.notify_one();
    assert_eq!(pending.await.unwrap().status(), StatusCode::CONFLICT);
    server.restart().await;
    assert_eq!(
        server
            .get(&format!("{pending_route}/export"), OWNER)
            .await
            .status(),
        StatusCode::CONFLICT
    );
    let snapshot: Value = serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    let record = &snapshot["articles"][pending_packet["metadata"]["id"].as_str().unwrap()];
    assert_eq!(record["payload"], Value::Null);
    assert_eq!(
        record["composition_attempts"][0]["request_id"],
        "permission-edit-during-request"
    );
    assert_eq!(record["composition_attempts"][0]["status"], "uncertain");
    let sources = ok(server
        .get(&format!("/api/v1/profiles/{profile}/evidence"), OWNER)
        .await)
    .await;
    let retained = sources["evidence"]
        .as_array()
        .unwrap()
        .iter()
        .find(|source| source["id"] == evidence_id)
        .unwrap();
    assert_eq!(retained, &withdrawn["evidence"]);
    for field in preserved_fields {
        assert_eq!(
            retained[field], selected[field],
            "in-flight edit changed original field {field}"
        );
    }
    assert_eq!(peer.count(), 3);
    eprintln!(
        "Permission edit: empty uses persist after restart; late response cannot install a draft; uncertain attempt remains while original source bytes/review survive."
    );

    // Deletion keeps the permission audit and final grant on the tombstone, never the body.
    let mut marked = empty.clone();
    marked["source_authority"] = json!("SYNTHETIC-HTTP-AUDIT-MARKER");
    let marked = ok(server
        .post(
            &permission_route,
            OWNER,
            &json!({"expected_version":withdrawn["profile_version"],"permissions":marked}),
        )
        .await)
    .await;
    assert!(marked["changed"].as_bool().unwrap());

    // Deleted evidence cannot be restored by the permission operation.
    let deleted = server
        .http
        .delete(format!(
            "{}/api/v1/profiles/{profile}/evidence/{evidence_id}",
            server.base
        ))
        .bearer_auth(OWNER)
        .send()
        .await
        .unwrap();
    ok(deleted).await;
    let current = ok(server
        .get(&format!("/api/v1/profiles/{profile}"), OWNER)
        .await)
    .await;
    let baseline = std::fs::read(&state_path).unwrap();
    assert_eq!(
        server
            .post(
                &permission_route,
                OWNER,
                &json!({"expected_version":current["version"],"permissions":original_permissions})
            )
            .await
            .status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(std::fs::read(&state_path).unwrap(), baseline);
    assert_eq!(peer.count(), 3);
    server.restart().await;
    let saved = std::fs::read_to_string(&state_path).unwrap();
    assert!(!saved.contains("SYNTHETIC_SELECTED_7341"));
    let snapshot: Value = serde_json::from_str(&saved).unwrap();
    let tombstone = &snapshot["tombstones"][evidence_id];
    assert_eq!(
        tombstone["permission_history"],
        marked["evidence"]["permission_history"]
    );
    let history = tombstone["permission_history"].as_array().unwrap();
    assert_eq!(
        history.last().unwrap()["updated"]["source_authority"],
        "SYNTHETIC-HTTP-AUDIT-MARKER"
    );
    assert_eq!(
        tombstone["final_permissions"],
        marked["evidence"]["permissions"]
    );
    for field in ["text", "reviewed_spans", "context", "source_id"] {
        assert!(tombstone.get(field).is_none(), "tombstone kept {field}");
    }
    eprintln!(
        "Permission edit: deleted-source update is rejected without source resurrection or remote dispatch; tombstone keeps permission audit and final grant without the body after restart."
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn timeout_and_inflight_revocation_preserve_uncertainty_without_committing_a_draft() {
    let peer = Peer::new().await;
    let mut server = Server::new().await;
    let profile = server.profile().await;
    let selected = server
        .add(&profile, "selected", ORIGINAL, "training", true)
        .await;
    server.enable(&profile, &peer, 100).await;
    peer.mode("timeout");
    let packet = server
        .prepare(&profile, selected["id"].as_str().unwrap())
        .await;
    let timeout_route = route(&profile, &packet);
    let preview = ok(server
        .get(&format!("{timeout_route}/composition"), OWNER)
        .await)
    .await;
    let request = input(&preview, "timeout-once");
    assert_eq!(
        server
            .post(&format!("{timeout_route}/compose"), OWNER, &request)
            .await
            .status(),
        StatusCode::BAD_GATEWAY
    );
    assert_eq!(peer.count(), 1);
    server.restart().await;
    assert_eq!(
        server
            .post(&format!("{timeout_route}/compose"), OWNER, &request)
            .await
            .status(),
        StatusCode::CONFLICT
    );
    assert_eq!(peer.count(), 1);
    let blocked = ok(server
        .get(&format!("{timeout_route}/composition"), OWNER)
        .await)
    .await;
    assert_eq!(blocked["attempt"]["status"], "uncertain");

    server.enable(&profile, &peer, 10_000).await;
    peer.mode("held");
    let packet = server
        .prepare(&profile, selected["id"].as_str().unwrap())
        .await;
    let route = route(&profile, &packet);
    let preview = ok(server.get(&format!("{route}/composition"), OWNER).await).await;
    let url = format!("{}{route}/compose", server.base);
    let http = server.http.clone();
    let request = input(&preview, "revoke-during-request");
    let pending = tokio::spawn(async move {
        http.post(url)
            .bearer_auth(OWNER)
            .json(&request)
            .send()
            .await
            .unwrap()
    });
    peer.wait_for(2).await;
    let revoked = server
        .http
        .delete(format!(
            "{}/api/v1/profiles/{profile}/evidence/{}",
            server.base,
            selected["id"].as_str().unwrap()
        ))
        .bearer_auth(OWNER)
        .send()
        .await
        .unwrap();
    assert_eq!(revoked.status(), StatusCode::OK);
    peer.state.release.notify_one();
    assert_eq!(pending.await.unwrap().status(), StatusCode::CONFLICT);
    assert_eq!(
        server.get(&format!("{route}/export"), OWNER).await.status(),
        StatusCode::CONFLICT
    );
    server.restart().await;
    assert_eq!(
        server.get(&route, OWNER).await.status(),
        StatusCode::CONFLICT
    );
    let snapshot =
        std::fs::read_to_string(server.directory.path().join("data").join("state.json")).unwrap();
    assert!(!snapshot.contains(ORIGINAL));
    assert!(snapshot.contains("revoke-during-request"));
    assert!(snapshot.contains("uncertain"));
    assert_eq!(peer.count(), 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn caller_disconnect_during_dispatch_still_reaches_a_terminal_attempt() {
    let peer = Peer::new().await;
    let mut server = Server::new().await;
    let profile = server.profile().await;
    let selected = server
        .add(&profile, "selected", ORIGINAL, "training", true)
        .await;
    server.enable(&profile, &peer, 10_000).await;
    peer.mode("held");
    let packet = server
        .prepare(&profile, selected["id"].as_str().unwrap())
        .await;
    let route = route(&profile, &packet);
    let preview = ok(server.get(&format!("{route}/composition"), OWNER).await).await;
    let url = format!("{}{route}/compose", server.base);
    // A client of its own, so dropping it closes the connection rather than pooling it.
    let caller = reqwest::Client::new();
    let request = input(&preview, "caller-disconnects");
    let pending = tokio::spawn(async move {
        let _ = caller
            .post(url)
            .bearer_auth(OWNER)
            .json(&request)
            .send()
            .await;
    });
    peer.wait_for(1).await;
    pending.abort();
    let _ = pending.await;
    // Give the server time to observe the closed connection before the provider answers.
    tokio::time::sleep(Duration::from_millis(200)).await;
    peer.state.release.notify_one();
    let mut status = Value::Null;
    for _ in 0..100 {
        status =
            ok(server.get(&format!("{route}/composition"), OWNER).await).await["attempt"]["status"]
                .clone();
        if status != "pending" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(status, "succeeded");
    assert_eq!(peer.count(), 1);
    eprintln!(
        "Disconnect: a caller that leaves mid-dispatch does not strand the attempt as pending; the single dispatch completes and commits."
    );
}
