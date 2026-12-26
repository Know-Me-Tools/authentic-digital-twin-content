//! Completed-boundary acceptance through an actual child process and TCP HTTP.
//! Every token and source here is synthetic; no adapter endpoint is contacted.
use reqwest::{Client, Response, StatusCode};
use rmcp::{
    ClientLifecycleMode, ClientServiceExt,
    model::{
        CallToolRequestParams, ClientCapabilities, ClientConfig, Implementation, ProtocolVersion,
        RequestMetaObject,
    },
    transport::{
        StreamableHttpClientTransport, streamable_http_client::StreamableHttpClientTransportConfig,
    },
};
use serde_json::{Value, json};
use std::{
    net::TcpListener,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::Duration,
};

const OWNER: &str = "synthetic-owner-token-not-a-secret";
const OTHER: &str = "synthetic-other-tenant-token-not-a-secret";
const PEER: &str = "synthetic-other-subject-token-not-a-secret";
const LIMITED: &str = "synthetic-limited-profile-token-not-a-secret";
const SOURCE: &str =
    "Synthetic cobalt heron evidence marker 794125. I explain with concrete examples.";

struct Server {
    directory: tempfile::TempDir,
    config_path: PathBuf,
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
        let config_path = directory.path().join("config.json");
        let base = format!("http://{address}");
        let entries = [
            (OWNER, "tenant-a", "owner", vec!["*"]),
            (OTHER, "tenant-b", "other", vec!["*"]),
            (PEER, "tenant-a", "peer", vec!["*"]),
            (LIMITED, "tenant-a", "limited", vec!["ungranted-profile"]),
        ];
        let principals: Vec<Value> = entries.into_iter().map(|(token,tenant,subject,profiles)| json!({
            "token_sha256":adt_server::sha256(token.as_bytes()),
            "principal":{"tenant_id":tenant,"subject":subject,"profile_ids":profiles,"can_create_profiles":true}
        })).collect();
        std::fs::write(&config_path, serde_json::to_vec(&json!({
            "bind":address.to_string(),"data_root":directory.path().join("data"),"admin_root":null,
            "allowed_hosts":[address.to_string()],"allowed_origins":[base],"principals":principals,"adapters":{}
        })).unwrap()).unwrap();
        let mut server = Self {
            directory,
            config_path,
            base,
            child: None,
            http: Client::builder()
                .timeout(Duration::from_secs(10))
                .build()
                .unwrap(),
        };
        server.start().await;
        server
    }

    async fn start(&mut self) {
        self.child = Some(
            Command::new(env!("CARGO_BIN_EXE_adt-server"))
                .arg("--config")
                .arg(&self.config_path)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::inherit())
                .spawn()
                .unwrap(),
        );
        for _ in 0..100 {
            if let Some(status) = self.child.as_mut().unwrap().try_wait().unwrap() {
                panic!("server exited: {status}");
            }
            if self
                .http
                .get(format!("{}/api/v1/capabilities", self.base))
                .bearer_auth(OWNER)
                .send()
                .await
                .is_ok_and(|response| response.status().is_success())
            {
                return;
            }
            tokio::time::sleep(Duration::from_millis(40)).await;
        }
        panic!("server failed to become ready");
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

    async fn create_profile(&self, name: &str) -> String {
        let response = self
            .http
            .post(format!("{}/api/v1/profiles", self.base))
            .bearer_auth(OWNER)
            .json(&json!({"name":name}))
            .send()
            .await
            .unwrap();
        assert!(response.status().is_success());
        response.json::<Value>().await.unwrap()["id"]
            .as_str()
            .unwrap()
            .to_owned()
    }

    async fn modern(&self, name: &str, arguments: Value) -> Response {
        self.http
            .post(format!("{}/mcp", self.base))
            .bearer_auth(OWNER)
            .header("accept", "application/json, text/event-stream")
            .header("mcp-protocol-version", "2026-07-28")
            .header("mcp-method", "tools/call")
            .header("mcp-name", name)
            .json(
                &json!({"jsonrpc":"2.0","id":41,"method":"tools/call","params":{
                "name":name,"arguments":arguments,"_meta":{
                    "io.modelcontextprotocol/protocolVersion":"2026-07-28",
                    "io.modelcontextprotocol/clientInfo":{"name":"adt-acceptance","version":"1"},
                    "io.modelcontextprotocol/clientCapabilities":{}
                }}}),
            )
            .send()
            .await
            .unwrap()
    }

    async fn legacy(&self, session: &str, token: &str, method: &str, params: Value) -> Response {
        self.http
            .post(format!("{}/mcp", self.base))
            .bearer_auth(token)
            .header("accept", "application/json, text/event-stream")
            .header("mcp-protocol-version", "2025-11-25")
            .header("mcp-session-id", session)
            .json(&json!({"jsonrpc":"2.0","id":42,"method":method,"params":params}))
            .send()
            .await
            .unwrap()
    }
}

fn evidence() -> Value {
    json!({"source_id":"synthetic-source","text":SOURCE,"authorship":"human_original",
        "context":{"channel":"test","audience":"synthetic","occurred_at":null},
        "permissions":{"consent_confirmed":true,"allowed_uses":["voice_analysis"],"source_authority":"synthetic fixture"},
        "split":"training","reviewed_spans":[{"start_byte":0,"end_byte":SOURCE.len(),"authorship":"human_original"}],"span_review_confirmed":true})
}

fn rpc_result(body: &str) -> Value {
    if let Ok(json) = serde_json::from_str::<Value>(body) {
        return json;
    }
    body.lines()
        .filter_map(|line| line.strip_prefix("data:"))
        .filter_map(|line| serde_json::from_str::<Value>(line.trim()).ok())
        .find(|message| message.get("result").is_some() || message.get("error").is_some())
        .unwrap_or_else(|| panic!("missing RPC response: {body}"))
}

fn first_event(body: &str) -> String {
    body.lines()
        .find_map(|line| line.strip_prefix("id:"))
        .expect("durable SSE cursor")
        .trim()
        .to_owned()
}

fn assert_no_source(path: &Path) {
    if path.is_dir() {
        for entry in std::fs::read_dir(path).unwrap() {
            assert_no_source(&entry.unwrap().path());
        }
    } else {
        let bytes = std::fs::read(path).unwrap();
        assert!(
            !String::from_utf8_lossy(&bytes).contains(SOURCE),
            "source retained at {}",
            path.display()
        );
    }
}

async fn verify_http_rejection_and_eligibility(server: &Server) {
    let profile = server
        .create_profile("Synthetic mixed-evidence author")
        .await;
    let base = format!("{}/api/v1/profiles/{profile}", server.base);
    let before: Value = server
        .http
        .get(&base)
        .bearer_auth(OWNER)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let mut no_consent = evidence();
    no_consent["permissions"]["consent_confirmed"] = json!(false);
    let mut no_review = evidence();
    no_review["span_review_confirmed"] = json!(false);
    let mut invalid_boundary = evidence();
    invalid_boundary["text"] = json!("é original");
    invalid_boundary["reviewed_spans"] =
        json!([{"start_byte":1,"end_byte":3,"authorship":"human_original"}]);
    let mut overlap = evidence();
    overlap["reviewed_spans"] = json!([
        {"start_byte":0,"end_byte":10,"authorship":"human_original"},
        {"start_byte":5,"end_byte":15,"authorship":"quoted"}
    ]);
    for invalid in [no_consent, no_review, invalid_boundary, overlap] {
        let response = server
            .http
            .post(format!("{base}/evidence"))
            .bearer_auth(OWNER)
            .json(&invalid)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert!(!response.text().await.unwrap().contains(SOURCE));
        let unchanged: Value = server
            .http
            .get(&base)
            .bearer_auth(OWNER)
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(
            unchanged["version"], before["version"],
            "rejected input must not advance the corpus"
        );
        let evidence: Value = server
            .http
            .get(format!("{base}/evidence"))
            .bearer_auth(OWNER)
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(
            evidence["evidence"],
            json!([]),
            "rejected input must not leave a partial record"
        );
    }
    for token in [OTHER, LIMITED] {
        assert_eq!(
            server
                .http
                .post(format!("{base}/evidence"))
                .bearer_auth(token)
                .json(&evidence())
                .send()
                .await
                .unwrap()
                .status(),
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            server
                .http
                .post(format!("{base}/jobs"))
                .bearer_auth(token)
                .json(&json!({"kind":"rebuild"}))
                .send()
                .await
                .unwrap()
                .status(),
            StatusCode::NOT_FOUND
        );
    }
    assert_eq!(
        server
            .http
            .post(format!("{base}/evidence"))
            .bearer_auth(OWNER)
            .header("origin", "https://untrusted.invalid")
            .json(&evidence())
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::FORBIDDEN
    );

    let original = "Original words here.";
    let quote = "Quoted words excluded.";
    let generated = "AI words excluded.";
    let mixed_text = format!("{original} {quote} {generated}");
    let quote_start = original.len() + 1;
    let ai_start = quote_start + quote.len() + 1;
    let mut mixed = evidence();
    mixed["source_id"] = json!("synthetic-mixed");
    mixed["text"] = json!(mixed_text);
    mixed["authorship"] = json!("uncertain");
    mixed["reviewed_spans"] = json!([
        {"start_byte":0,"end_byte":original.len(),"authorship":"human_original"},
        {"start_byte":quote_start,"end_byte":quote_start+quote.len(),"authorship":"quoted"},
        {"start_byte":ai_start,"end_byte":mixed_text.len(),"authorship":"ai_generated"}
    ]);
    let mut held_out = evidence();
    held_out["source_id"] = json!("synthetic-held-out");
    held_out["split"] = json!("held_out");
    let mut unreviewed = evidence();
    unreviewed["source_id"] = json!("synthetic-unreviewed");
    unreviewed["reviewed_spans"] = json!([]);
    unreviewed["span_review_confirmed"] = json!(false);
    let mut excluded_use = evidence();
    excluded_use["source_id"] = json!("synthetic-generation-only");
    excluded_use["permissions"]["allowed_uses"] = json!(["generation"]);
    let mut ids = Vec::new();
    for input in [mixed, held_out, unreviewed, excluded_use] {
        let response = server
            .http
            .post(format!("{base}/evidence"))
            .bearer_auth(OWNER)
            .json(&input)
            .send()
            .await
            .unwrap();
        assert!(response.status().is_success());
        let record: Value = response.json().await.unwrap();
        assert_eq!(record["text"], input["text"]);
        assert_eq!(
            record["content_sha256"],
            adt_server::sha256(input["text"].as_str().unwrap().as_bytes())
        );
        if !input["reviewed_spans"].as_array().unwrap().is_empty() {
            assert_eq!(record["span_review"]["reviewer_subject"], "owner");
        }
        ids.push(record["id"].as_str().unwrap().to_owned());
    }
    for token in [OTHER, LIMITED] {
        assert_eq!(
            server
                .http
                .delete(format!("{base}/evidence/{}", ids[0]))
                .bearer_auth(token)
                .send()
                .await
                .unwrap()
                .status(),
            StatusCode::NOT_FOUND
        );
    }
    let records: Value = server
        .http
        .get(format!("{base}/evidence"))
        .bearer_auth(OWNER)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(records["evidence"].as_array().unwrap().len(), 4);
    let accepted = server
        .http
        .post(format!("{base}/jobs"))
        .bearer_auth(OWNER)
        .json(&json!({"kind":"rebuild"}))
        .send()
        .await
        .unwrap();
    assert!(accepted.status().is_success());
    let job: Value = accepted.json().await.unwrap();
    let job_url = format!("{base}/jobs/{}", job["id"].as_str().unwrap());
    let mut complete = None;
    for _ in 0..100 {
        let job: Value = server
            .http
            .get(&job_url)
            .bearer_auth(OWNER)
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        if job["status"] == "completed" {
            complete = Some(job);
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let complete = complete.expect("mixed evidence inventory did not complete");
    assert_eq!(complete["inventory"]["eligible_original_words"], 3);
    assert_eq!(complete["inventory"]["semantic_graph"], false);
    assert_eq!(complete["inventory"]["voice_accepted"], false);
    let items = complete["inventory"]["evidence"].as_array().unwrap();
    for (index, id) in ids.iter().enumerate() {
        let item = items
            .iter()
            .find(|item| item["evidence_id"] == *id)
            .unwrap();
        assert_eq!(
            item["eligible_original_words"],
            if index == 0 { 3 } else { 0 }
        );
    }

    // Held-out bytes must not leak into training through another source identity,
    // regardless of which labeled copy arrives first.
    for held_out_first in [false, true] {
        let duplicate_profile = server.create_profile("Synthetic held-out conflict").await;
        let duplicate_base = format!("{}/api/v1/profiles/{duplicate_profile}", server.base);
        let text = "Reserved original phrase.";
        let mut training = evidence();
        training["source_id"] = json!("training-copy");
        training["text"] = json!(text);
        training["reviewed_spans"] =
            json!([{"start_byte":0,"end_byte":text.len(),"authorship":"human_original"}]);
        let mut reserved = training.clone();
        reserved["source_id"] = json!("held-out-copy");
        reserved["split"] = json!("held_out");
        let inputs = if held_out_first {
            [reserved, training]
        } else {
            [training, reserved]
        };
        for input in inputs {
            assert!(
                server
                    .http
                    .post(format!("{duplicate_base}/evidence"))
                    .bearer_auth(OWNER)
                    .json(&input)
                    .send()
                    .await
                    .unwrap()
                    .status()
                    .is_success()
            );
        }
        let job: Value = server
            .http
            .post(format!("{duplicate_base}/jobs"))
            .bearer_auth(OWNER)
            .json(&json!({"kind":"rebuild"}))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        let job_url = format!("{duplicate_base}/jobs/{}", job["id"].as_str().unwrap());
        let mut completed = None;
        for _ in 0..100 {
            let job: Value = server
                .http
                .get(&job_url)
                .bearer_auth(OWNER)
                .send()
                .await
                .unwrap()
                .json()
                .await
                .unwrap();
            if job["status"] == "completed" {
                completed = Some(job);
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        let job = completed.expect("held-out duplicate inventory did not complete");
        assert_eq!(job["inventory"]["eligible_original_words"], 0);
        let items = job["inventory"]["evidence"].as_array().unwrap();
        assert_eq!(items.len(), 2);
        assert!(
            items
                .iter()
                .all(|item| item["eligible_original_words"] == 0)
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn real_service_adapter_capabilities_and_invalid_startup() {
    let mut server = Server::new().await;
    let capabilities_url = format!("{}/api/v1/capabilities", server.base);
    let disabled: Value = server
        .http
        .get(&capabilities_url)
        .bearer_auth(OWNER)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(disabled["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(disabled["adapters"].as_array().unwrap().len(), 3);
    assert!(
        disabled["adapters"]
            .as_array()
            .unwrap()
            .iter()
            .all(|adapter| adapter["status"] == "disabled")
    );
    assert_eq!(disabled["generation"]["status"], "unavailable");
    let profile = server.create_profile("Synthetic configured adapters").await;
    server.stop();
    let mut config: Value =
        serde_json::from_slice(&std::fs::read(&server.config_path).unwrap()).unwrap();
    config["adapters"] = json!({
        "uar":{"endpoint":"https://uar.example.invalid","bearer_token_env":"ADT_SYNTHETIC_UAR_TOKEN","bindings":[{
            "tenant_id":"tenant-a","profile_id":profile,"owner_key":"synthetic-owner","workspace_id":"synthetic-workspace",
            "team_instance_id":"synthetic-team","knowledge_base_id":"synthetic-kb"}]},
        "surreal_memory":{"database_endpoint":"wss://database.example.invalid/rpc","expected_server_version":"4.0.1","bindings":[{
            "tenant_id":"tenant-a","profile_id":profile,"memory_endpoint":"https://memory.example.invalid",
            "bearer_token_env":"ADT_SYNTHETIC_MEMORY_TOKEN","namespace":"synthetic_tenant","database":"synthetic_profile",
            "database_username_env":"ADT_SYNTHETIC_DB_USERNAME","database_password_env":"ADT_SYNTHETIC_DB_PASSWORD"}]},
        "edgequake":{"mcp_endpoint":"https://edgequake.example.invalid/mcp","expected_server_version":"0.34.0","bearer_token_env":"ADT_SYNTHETIC_EDGEQUAKE_TOKEN","bindings":[{
            "tenant_id":"tenant-a","profile_id":profile,"workspace_id":"11111111-1111-4111-8111-111111111111"}]}
    });
    std::fs::write(&server.config_path, serde_json::to_vec(&config).unwrap()).unwrap();
    server.start().await;
    let capabilities: Value = server
        .http
        .get(&capabilities_url)
        .bearer_auth(OWNER)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(capabilities["version"], env!("CARGO_PKG_VERSION"));
    let adapters = capabilities["adapters"].as_array().unwrap();
    assert_eq!(adapters.len(), 3);
    for name in ["uar", "surreal_memory", "edgequake"] {
        let adapter = adapters
            .iter()
            .find(|adapter| adapter["name"] == name)
            .unwrap();
        assert_eq!(adapter["status"], "configured_unverified");
        assert!(!adapter["reason"].as_str().unwrap().is_empty());
    }
    assert_eq!(capabilities["generation"]["status"], "unavailable");
    let encoded = serde_json::to_string(&capabilities).unwrap();
    assert!(!encoded.contains(".invalid"));
    assert!(!encoded.contains("ADT_SYNTHETIC"));
    let evidence_url = format!("{}/api/v1/profiles/{profile}/evidence", server.base);
    let added: Value = server
        .http
        .post(&evidence_url)
        .bearer_auth(OWNER)
        .json(&evidence())
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let removed: Value = server
        .http
        .delete(format!("{evidence_url}/{}", added["id"].as_str().unwrap()))
        .bearer_auth(OWNER)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let cleanup = removed["projection_cleanup"].as_array().unwrap();
    assert_eq!(cleanup.len(), 3);
    assert!(
        cleanup
            .iter()
            .all(|receipt| receipt["status"] == "pending_not_dispatched")
    );
    server.stop();

    // Invalid remote configuration fails before Store::open can create a data root.
    let rejected_root = server.directory.path().join("must-not-be-created");
    config["data_root"] = json!(rejected_root);
    config["adapters"]["surreal_memory"]["database_endpoint"] = json!("mem://");
    std::fs::write(&server.config_path, serde_json::to_vec(&config).unwrap()).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_adt-server"))
        .arg("--config")
        .arg(&server.config_path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut exit = None;
    for _ in 0..100 {
        if let Some(status) = child.try_wait().unwrap() {
            exit = Some(status);
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    if exit.is_none() {
        let _ = child.kill();
        let _ = child.wait();
    }
    assert!(!exit.expect("invalid configuration did not exit").success());
    assert!(
        !rejected_root.exists(),
        "invalid adapter configuration wrote canonical storage"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn real_http_mcp_restart_isolation_and_revocation() {
    let mut server = Server::new().await;
    let profiles_url = format!("{}/api/v1/profiles", server.base);
    assert_eq!(
        server
            .http
            .get(&profiles_url)
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        server
            .http
            .get(&profiles_url)
            .bearer_auth("invalid")
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        server
            .http
            .get(&profiles_url)
            .bearer_auth(OWNER)
            .header("origin", "https://untrusted.invalid")
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::FORBIDDEN
    );
    let profile = server.create_profile("Synthetic author A").await;
    let second = server.create_profile("Synthetic author B").await;
    let profile_url = format!("{profiles_url}/{profile}");
    for token in [OTHER, LIMITED] {
        assert_eq!(
            server
                .http
                .get(&profile_url)
                .bearer_auth(token)
                .send()
                .await
                .unwrap()
                .status(),
            StatusCode::NOT_FOUND
        );
    }
    let foreign: Value = server
        .http
        .get(&profiles_url)
        .bearer_auth(OTHER)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(foreign["profiles"], json!([]));

    // Official rmcp client exercises modern discovery and legacy initialization,
    // plus real mutations and queries over Streamable HTTP in both revisions.
    for revision in [ProtocolVersion::V_2026_07_28, ProtocolVersion::V_2025_11_25] {
        let transport = StreamableHttpClientTransport::from_config(
            StreamableHttpClientTransportConfig::with_uri(format!("{}/mcp", server.base))
                .auth_header(OWNER),
        );
        // `ServiceExt::serve` always uses the legacy initialize lifecycle,
        // even when ClientConfig names the modern revision. Select discovery
        // explicitly so rmcp seeds metadata on every later modern request.
        let lifecycle = if revision == ProtocolVersion::V_2026_07_28 {
            ClientLifecycleMode::Discover {
                preferred_versions: vec![revision.clone()],
            }
        } else {
            ClientLifecycleMode::Initialize
        };
        let client = ClientConfig::default()
            .with_protocol_version(revision.clone())
            .serve_with_lifecycle(transport, lifecycle)
            .await
            .unwrap();
        assert_eq!(client.peer_info().unwrap().protocol_version, revision);
        assert!(
            client
                .list_all_tools()
                .await
                .unwrap()
                .iter()
                .any(|tool| tool.name == "evidence_add")
        );
        if revision == ProtocolVersion::V_2026_07_28 {
            let mut meta = RequestMetaObject::new();
            meta.set_protocol_version(revision);
            meta.set_client_info(Implementation::new("adt-acceptance", "1"));
            meta.set_client_capabilities(ClientCapabilities::default());
            assert!(client.discover(meta).await.unwrap().server_info().is_some());
        }
        let added = client
            .call_tool(
                CallToolRequestParams::new("evidence_add").with_arguments(
                    json!({"profile_id":profile,"evidence":evidence()})
                        .as_object()
                        .unwrap()
                        .clone(),
                ),
            )
            .await
            .unwrap();
        assert_ne!(added.is_error, Some(true));
        assert!(!serde_json::to_string(&added).unwrap().contains(SOURCE));
        let listed = client
            .call_tool(
                CallToolRequestParams::new("evidence_list")
                    .with_arguments(json!({"profile_id":profile}).as_object().unwrap().clone()),
            )
            .await
            .unwrap();
        assert_ne!(listed.is_error, Some(true));
        assert_eq!(
            listed.structured_content.as_ref().unwrap()["evidence"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert!(!serde_json::to_string(&listed).unwrap().contains(SOURCE));
        client.cancel().await.unwrap();
    }
    let inspected = server
        .http
        .get(format!("{profile_url}/evidence"))
        .bearer_auth(OWNER)
        .send()
        .await
        .unwrap();
    assert_eq!(inspected.headers()["cache-control"], "no-store");
    let inspected: Value = inspected.json().await.unwrap();
    assert_eq!(inspected["evidence"][0]["text"], SOURCE);
    let evidence_id = inspected["evidence"][0]["id"].as_str().unwrap().to_owned();
    let isolated: Value = server
        .http
        .get(format!("{profiles_url}/{second}/evidence"))
        .bearer_auth(OWNER)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(isolated["evidence"], json!([]));

    verify_http_rejection_and_eligibility(&server).await;

    let replayable = server
        .modern("evidence_list", json!({"profile_id":profile}))
        .await;
    assert!(replayable.status().is_success());
    let stream = replayable.text().await.unwrap();
    let cursor = first_event(&stream);
    assert!(!stream.contains(SOURCE));
    assert!(rpc_result(&stream).get("result").is_some());

    // Create a legacy session with raw HTTP so the exact session identity can
    // be reused after a real process restart rather than renegotiated by a client.
    let initialized = server.http.post(format!("{}/mcp",server.base)).bearer_auth(OWNER)
        .header("accept","application/json, text/event-stream")
        .json(&json!({"jsonrpc":"2.0","id":7,"method":"initialize","params":{
            "protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"durable-session-test","version":"1"}}})).send().await.unwrap();
    assert!(initialized.status().is_success());
    let session = initialized.headers()["mcp-session-id"]
        .to_str()
        .unwrap()
        .to_owned();
    assert!(
        rpc_result(&initialized.text().await.unwrap())
            .get("result")
            .is_some()
    );
    let ready = server
        .http
        .post(format!("{}/mcp", server.base))
        .bearer_auth(OWNER)
        .header("accept", "application/json, text/event-stream")
        .header("mcp-session-id", &session)
        .header("mcp-protocol-version", "2025-11-25")
        .json(&json!({"jsonrpc":"2.0","method":"notifications/initialized"}))
        .send()
        .await
        .unwrap();
    assert_eq!(ready.status(), StatusCode::ACCEPTED);
    let legacy_before = server
        .legacy(&session, OWNER, "tools/list", json!({}))
        .await;
    assert!(legacy_before.status().is_success());
    let _ = legacy_before.text().await.unwrap();

    let job: Value = server
        .http
        .post(format!("{profile_url}/jobs"))
        .bearer_auth(OWNER)
        .json(&json!({"kind":"rebuild"}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let job_id = job["id"].as_str().unwrap();
    let job_url = format!("{profile_url}/jobs/{job_id}");
    let mut finished = false;
    for _ in 0..100 {
        let current: Value = server
            .http
            .get(&job_url)
            .bearer_auth(OWNER)
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        if current["status"] == "completed" {
            finished = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert!(finished, "local job never completed");
    let events_before: Value = server
        .http
        .get(format!("{job_url}/events?after=0"))
        .bearer_auth(OWNER)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(events_before["events"].as_array().unwrap().len() >= 2);

    let removed: Value = server
        .http
        .delete(format!("{profile_url}/evidence/{evidence_id}"))
        .bearer_auth(OWNER)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(removed["local_payload_removed"], true);
    server.restart().await;
    let after: Value = server
        .http
        .get(format!("{profile_url}/evidence"))
        .bearer_auth(OWNER)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(after["evidence"], json!([]));
    let events_after: Value = server
        .http
        .get(format!("{job_url}/events?after=0"))
        .bearer_auth(OWNER)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(
        events_after["next_sequence"].as_u64().unwrap()
            >= events_before["next_sequence"].as_u64().unwrap()
    );
    assert_eq!(
        server
            .http
            .get(&job_url)
            .bearer_auth(OTHER)
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        server
            .legacy(&session, PEER, "tools/list", json!({}))
            .await
            .status(),
        StatusCode::NOT_FOUND
    );
    let recovered = server
        .legacy(&session, OWNER, "tools/list", json!({}))
        .await;
    assert!(recovered.status().is_success());
    assert!(
        rpc_result(&recovered.text().await.unwrap())
            .get("result")
            .is_some()
    );
    for token in [OTHER, PEER, LIMITED] {
        let replay = server
            .http
            .get(format!("{}/mcp", server.base))
            .bearer_auth(token)
            .header("accept", "text/event-stream")
            .header("mcp-protocol-version", "2026-07-28")
            .header("last-event-id", &cursor)
            .send()
            .await
            .unwrap();
        assert_eq!(replay.status(), StatusCode::NOT_FOUND);
    }
    let replay = server
        .http
        .get(format!("{}/mcp", server.base))
        .bearer_auth(OWNER)
        .header("accept", "text/event-stream")
        .header("mcp-protocol-version", "2026-07-28")
        .header("last-event-id", &cursor)
        .send()
        .await
        .unwrap();
    assert!(replay.status().is_success());
    let replay = replay.text().await.unwrap();
    assert!(!replay.contains(SOURCE));
    assert!(
        rpc_result(&replay).get("result").is_some(),
        "replay must contain the metadata result, not only an empty stream"
    );
    assert_no_source(&server.directory.path().join("data/transport"));
    assert_eq!(
        server
            .http
            .delete(format!("{}/mcp", server.base))
            .bearer_auth(PEER)
            .header("mcp-session-id", &session)
            .header("mcp-protocol-version", "2025-11-25")
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::NOT_FOUND
    );
    assert!(
        server
            .http
            .delete(format!("{}/mcp", server.base))
            .bearer_auth(OWNER)
            .header("mcp-session-id", &session)
            .header("mcp-protocol-version", "2025-11-25")
            .send()
            .await
            .unwrap()
            .status()
            .is_success()
    );
    assert_eq!(
        server
            .legacy(&session, OWNER, "tools/list", json!({}))
            .await
            .status(),
        StatusCode::NOT_FOUND
    );
    for old_path in ["/sse", "/message", "/stdio"] {
        assert_eq!(
            server
                .http
                .get(format!("{}{old_path}", server.base))
                .bearer_auth(OWNER)
                .send()
                .await
                .unwrap()
                .status(),
            StatusCode::NOT_FOUND
        );
    }
}
