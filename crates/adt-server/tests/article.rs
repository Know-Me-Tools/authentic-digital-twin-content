//! Article acceptance through the actual server process, HTTP and MCP replay.
//! All inputs are synthetic; adapters remain disabled and no provider is contacted.
use reqwest::{Client, Response, StatusCode};
use serde_json::{Value, json};
use std::{
    net::TcpListener,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::Duration,
};

const OWNER: &str = "synthetic-article-owner-token";
const OTHER: &str = "synthetic-article-other-tenant-token";
const LIMITED: &str = "synthetic-article-ungranted-token";
const ORIGINAL: &str = "Synthetic amber otter original marker 512084. A shared decision needs visible constraints before anyone can agree.";
const HELD_OUT: &str = "Synthetic violet ibis held-out marker 628193. Write down each constraint, then explain which choice satisfies it.";
const BRIEF_MARKER: &str = "Synthetic brief private marker 841627";
const DRAFT_MARKER: &str = "Synthetic imported draft marker 728461";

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
        let principals: Vec<Value> = [
            (OWNER, "tenant-article", "owner", vec!["*"]),
            (OTHER, "tenant-other", "other", vec!["*"]),
            (LIMITED, "tenant-article", "limited", vec!["ungranted"]),
        ]
        .into_iter()
        .map(|(token, tenant, subject, profiles)| {
            json!({
                "token_sha256":adt_server::sha256(token.as_bytes()),
                "principal":{"tenant_id":tenant,"subject":subject,
                    "profile_ids":profiles,"can_create_profiles":true}
            })
        })
        .collect();
        std::fs::write(
            &config_path,
            serde_json::to_vec(&json!({
                "bind":address.to_string(),"data_root":directory.path().join("data"),
                "admin_root":null,"allowed_hosts":[address.to_string()],
                "allowed_origins":[base],"principals":principals,"adapters":{}
            }))
            .unwrap(),
        )
        .unwrap();
        let mut server = Self {
            directory,
            config_path,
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
                panic!("article test server exited: {status}");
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
        panic!("article test server did not start");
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
        accepted(
            self.post(
                "/api/v1/profiles",
                OWNER,
                &json!({"name":"Synthetic article author"}),
            )
            .await,
        )
        .await["id"]
            .as_str()
            .unwrap()
            .to_owned()
    }

    async fn version(&self, profile: &str) -> u64 {
        accepted(
            self.get(&format!("/api/v1/profiles/{profile}"), OWNER)
                .await,
        )
        .await["version"]
            .as_u64()
            .unwrap()
    }

    async fn add(&self, profile: &str, input: &Value) -> Value {
        accepted(
            self.post(
                &format!("/api/v1/profiles/{profile}/evidence"),
                OWNER,
                input,
            )
            .await,
        )
        .await
    }

    async fn modern(&self, token: &str, name: &str, arguments: Value) -> Response {
        self.http
            .post(format!("{}/mcp", self.base))
            .bearer_auth(token)
            .header("accept", "application/json, text/event-stream")
            .header("mcp-protocol-version", "2026-07-28")
            .header("mcp-method", "tools/call")
            .header("mcp-name", name)
            .json(&json!({"jsonrpc":"2.0","id":41,"method":"tools/call","params":{
                "name":name,"arguments":arguments,"_meta":{
                    "io.modelcontextprotocol/protocolVersion":"2026-07-28",
                    "io.modelcontextprotocol/clientInfo":{"name":"article-acceptance","version":"1"},
                    "io.modelcontextprotocol/clientCapabilities":{}
                }}}))
            .send()
            .await
            .unwrap()
    }
}

async fn accepted(response: Response) -> Value {
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()["cache-control"], "no-store");
    response.json().await.unwrap()
}

fn evidence(source: &str, text: &str, split: &str, uses: &[&str]) -> Value {
    json!({
        "source_id":source,"text":text,"authorship":"human_original",
        "context":{"channel":"article","audience":"team leads","occurred_at":null},
        "permissions":{"consent_confirmed":true,"allowed_uses":uses,"source_authority":"synthetic fixture assertion"},
        "split":split,"reviewed_spans":[{"start_byte":0,"end_byte":text.len(),"authorship":"human_original"}],
        "span_review_confirmed":true
    })
}

fn prepare(version: u64, ids: &[&str]) -> Value {
    json!({"expected_version":version,"evidence_ids":ids,"brief":{
        "title":BRIEF_MARKER,"reader_problem":"A team cannot agree because constraints remain implicit.",
        "reader_stakes":"A vague agreement wastes another meeting.","audience":"team leads","channel":"article",
        "purpose":"Explain a decision worksheet that exposes tradeoffs.",
        "mechanism":"Write down constraints, then evaluate each option against them.",
        "desired_artifact":"An editable decision worksheet with a completed example."
    }})
}

fn rpc_result(body: &str) -> Value {
    if let Ok(value) = serde_json::from_str(body) {
        return value;
    }
    body.lines()
        .filter_map(|line| line.strip_prefix("data:"))
        .filter_map(|line| serde_json::from_str::<Value>(line.trim()).ok())
        .find(|value| value.get("result").is_some() || value.get("error").is_some())
        .expect("MCP result frame")
}

fn assert_absent(value: &Value, markers: &[&str]) {
    let serialized = serde_json::to_string(value).unwrap();
    for marker in markers {
        assert!(
            !serialized.contains(marker),
            "private marker leaked: {marker}"
        );
    }
}

fn scan_absent(path: &Path, markers: &[&str]) {
    if path.is_dir() {
        for entry in std::fs::read_dir(path).unwrap() {
            scan_absent(&entry.unwrap().path(), markers);
        }
        return;
    }
    let bytes = std::fs::read(path).unwrap();
    let text = String::from_utf8_lossy(&bytes);
    for marker in markers {
        assert!(
            !text.contains(marker),
            "private marker retained in {}",
            path.display()
        );
    }
    if let Ok(value) = serde_json::from_slice::<Value>(&bytes) {
        scan_encoded(&value, markers);
    }
}

fn scan_encoded(value: &Value, markers: &[&str]) {
    match value {
        Value::Array(items) => {
            if let Some(bytes) = items
                .iter()
                .map(|item| item.as_u64().and_then(|n| u8::try_from(n).ok()))
                .collect::<Option<Vec<_>>>()
            {
                let text = String::from_utf8_lossy(&bytes);
                for marker in markers {
                    assert!(
                        !text.contains(marker),
                        "private marker retained in encoded bytes"
                    );
                }
            }
            for item in items {
                scan_encoded(item, markers);
            }
        }
        Value::Object(items) => {
            for item in items.values() {
                scan_encoded(item, markers);
            }
        }
        _ => (),
    }
}

fn draft(packet: &Value) -> Value {
    let excerpt = &packet["excerpts"][0];
    let claim = "A shared decision needs visible constraints before anyone can agree.";
    json!({
        "expected_version":packet["metadata"]["profile_version"],
        "expected_revision":packet["metadata"]["revision"],
        "opening":format!("{DRAFT_MARKER}. The team is meeting again because no one wrote down the constraints. {claim}"),
        "mechanism":"A constraint is a condition a choice must satisfy. List each condition, evaluate the options, then record why an option passed or failed.",
        "conclusion":"Use the worksheet before the next meeting. Keep inconclusive results visible until someone supplies evidence.",
        "citations":[{"section":"opening","claim":claim,"evidence_id":excerpt["evidence_id"],
            "content_sha256":excerpt["content_sha256"],"start_byte":excerpt["start_byte"],"end_byte":excerpt["end_byte"]}],
        "provenance":{"authorship":"ai_generated","provider":null,"model":null,"tool":null},
        "artifact":{"description":"A decision worksheet", "content":"| Criterion | Option A | Option B | Evidence |\n|---|---|---|---|\n| Fits Tuesday | pass | fail | Availability responses |",
            "use_instructions":"Copy the table. Replace the example with your constraints. Mark pass, fail or inconclusive and cite the evidence.",
            "expected_result":"Each option has an explicit disposition for every listed constraint.",
            "verification":{"status":"pass","method":"Synthetic operator reports completing the example table", "observed_result":"The fixture row has pass/fail and an evidence column; no code was executed by the service."}}
    })
}

async fn prepared(server: &Server, profile: &str, id: &str) -> Value {
    accepted(
        server
            .post(
                &format!("/api/v1/profiles/{profile}/articles"),
                OWNER,
                &prepare(server.version(profile).await, &[id]),
            )
            .await,
    )
    .await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn local_article_import_evaluation_revision_and_export_survive_process_restart() {
    let mut server = Server::new().await;
    let profile = server.profile().await;
    let capabilities = accepted(server.get("/api/v1/capabilities", OWNER).await).await;
    assert_eq!(capabilities["external_execution"]["enabled"], false);
    assert!(
        capabilities["adapters"]
            .as_array()
            .unwrap()
            .iter()
            .all(|a| a["status"] == "disabled")
    );

    let quote = "Synthetic quoted text excluded 951234.";
    let generated = "Synthetic generated example excluded 381592.";
    let mixed_text = format!("{ORIGINAL} {quote} {generated}");
    let mut mixed = evidence(
        "mixed-original",
        &mixed_text,
        "training",
        &["voice_analysis", "generation"],
    );
    mixed["authorship"] = json!("uncertain");
    mixed["reviewed_spans"] = json!([
        {"start_byte":0,"end_byte":ORIGINAL.len(),"authorship":"human_original"},
        {"start_byte":ORIGINAL.len()+1,"end_byte":ORIGINAL.len()+1+quote.len(),"authorship":"quoted"},
        {"start_byte":ORIGINAL.len()+quote.len()+2,"end_byte":mixed_text.len(),"authorship":"ai_generated"}
    ]);
    let source = server.add(&profile, &mixed).await;
    let heldout = server
        .add(
            &profile,
            &evidence("held-out-evaluation", HELD_OUT, "held_out", &["evaluation"]),
        )
        .await;
    let source_id = source["id"].as_str().unwrap();
    let packet = prepared(&server, &profile, source_id).await;
    let article = packet["metadata"]["id"].as_str().unwrap().to_owned();
    let route = format!("/api/v1/profiles/{profile}/articles/{article}");
    assert_eq!(packet["excerpts"].as_array().unwrap().len(), 1);
    let excerpt = &packet["excerpts"][0];
    assert_eq!(excerpt["text"], ORIGINAL);
    assert_eq!(excerpt["start_byte"], 0);
    assert_eq!(excerpt["end_byte"], ORIGINAL.len());
    assert_eq!(
        excerpt["content_sha256"],
        adt_server::sha256(mixed_text.as_bytes())
    );
    assert_eq!(excerpt["context_matched"], true);
    assert!(!excerpt["selection_reason"].as_str().unwrap().is_empty());
    assert_eq!(packet["coverage"]["word_gate_met"], false);
    assert_eq!(packet["coverage"]["register_gate"], "unverified");
    assert_absent(
        &packet,
        &[quote, generated, HELD_OUT, heldout["id"].as_str().unwrap()],
    );

    let input = draft(&packet);
    for invalid in [
        {
            let mut input = input.clone();
            input["citations"][0]["claim"] = json!("This claim does not occur in the draft.");
            input
        },
        {
            let mut input = input.clone();
            input["citations"][0]["evidence_id"] = heldout["id"].clone();
            input
        },
        {
            let mut input = input.clone();
            input["provenance"]["authorship"] = json!("human_original");
            input
        },
    ] {
        let response = server
            .post(&format!("{route}/draft"), OWNER, &invalid)
            .await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert!(!response.text().await.unwrap().contains(DRAFT_MARKER));
        let unchanged = accepted(server.get(&route, OWNER).await).await;
        assert!(unchanged["draft"].is_null());
        assert_eq!(
            unchanged["metadata"]["revision"],
            packet["metadata"]["revision"]
        );
    }
    let imported = accepted(server.post(&format!("{route}/draft"), OWNER, &input).await).await;
    assert_eq!(imported["draft"]["input"]["opening"], input["opening"]);
    let evaluation = accepted(server.get(&format!("{route}/evaluation"), OWNER).await).await;
    assert_eq!(evaluation["human_voice_verdict"], "pending");
    assert_eq!(evaluation["evaluator_independence"], "unverified");
    assert_eq!(evaluation["artifact_verification"], "operator_reported");
    assert_eq!(evaluation["held_out"].as_array().unwrap().len(), 1);
    assert_eq!(evaluation["held_out"][0]["evidence_id"], heldout["id"]);
    assert_eq!(
        evaluation["held_out"][0]["content_sha256"],
        adt_server::sha256(HELD_OUT.as_bytes())
    );
    assert!(evaluation["held_out_metrics"]["words"].as_u64().unwrap() > 0);
    assert_absent(&evaluation, &[HELD_OUT, ORIGINAL, DRAFT_MARKER]);
    let first_hash = evaluation["draft_sha256"].clone();
    assert_eq!(first_hash, imported["draft"]["sha256"]);

    server.restart().await;
    assert_eq!(accepted(server.get(&route, OWNER).await).await, imported);
    assert_eq!(
        accepted(server.get(&format!("{route}/evaluation"), OWNER).await).await,
        evaluation
    );
    let exported = accepted(server.get(&format!("{route}/export"), OWNER).await).await;
    assert!(
        exported["markdown"]
            .as_str()
            .unwrap()
            .contains(DRAFT_MARKER)
    );
    assert_eq!(
        exported["manifest"]["provenance"]["authorship"],
        "ai_generated"
    );
    assert_eq!(exported["manifest"]["provenance_basis"], "caller_reported");
    assert_eq!(
        exported["manifest"]["artifact_verification_basis"],
        "operator_reported_not_executed"
    );
    assert_eq!(exported["manifest"]["human_voice_verdict"], "pending");
    assert_eq!(exported["manifest"]["draft_sha256"], first_hash);
    assert_absent(&exported, &[HELD_OUT, heldout["id"].as_str().unwrap()]);

    let mut revision = draft(&imported);
    revision["conclusion"] = json!(
        "A revised conclusion asks the team to attach a receipt for each unresolved condition."
    );
    let revised = accepted(
        server
            .post(&format!("{route}/draft"), OWNER, &revision)
            .await,
    )
    .await;
    let reevaluated = accepted(server.get(&format!("{route}/evaluation"), OWNER).await).await;
    assert_ne!(reevaluated["draft_sha256"], first_hash);
    assert_eq!(reevaluated["draft_sha256"], revised["draft"]["sha256"]);
    assert_eq!(reevaluated["revision"], revised["metadata"]["revision"]);
    assert_absent(&reevaluated, &[HELD_OUT]);
    assert_eq!(
        server
            .post(&format!("{route}/draft"), OWNER, &revision)
            .await
            .status(),
        StatusCode::CONFLICT
    );
    let after_revision = accepted(server.get(&format!("{route}/export"), OWNER).await).await;
    assert_eq!(
        after_revision["manifest"]["draft_sha256"],
        reevaluated["draft_sha256"]
    );
    assert_absent(&after_revision, &[HELD_OUT]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn article_metadata_replay_is_isolated_and_revocation_clears_derived_payloads() {
    let mut server = Server::new().await;
    let profile = server.profile().await;
    let other_profile = server.profile().await;
    let source = server
        .add(
            &profile,
            &evidence(
                "original",
                ORIGINAL,
                "training",
                &["voice_analysis", "generation"],
            ),
        )
        .await;
    let heldout = server
        .add(
            &profile,
            &evidence("heldout", HELD_OUT, "held_out", &["evaluation"]),
        )
        .await;
    let packet = prepared(&server, &profile, source["id"].as_str().unwrap()).await;
    let article = packet["metadata"]["id"].as_str().unwrap();
    let collection = format!("/api/v1/profiles/{profile}/articles");
    let route = format!("{collection}/{article}");
    let imported = accepted(
        server
            .post(&format!("{route}/draft"), OWNER, &draft(&packet))
            .await,
    )
    .await;
    let markers = [ORIGINAL, HELD_OUT, BRIEF_MARKER, DRAFT_MARKER];
    for token in [OTHER, LIMITED] {
        for path in [
            &collection,
            &route,
            &format!("{route}/evaluation"),
            &format!("{route}/export"),
        ] {
            assert_eq!(
                server.get(path, token).await.status(),
                StatusCode::NOT_FOUND
            );
        }
        assert_eq!(
            server
                .post(&format!("{route}/draft"), token, &draft(&imported))
                .await
                .status(),
            StatusCode::NOT_FOUND
        );
        let foreign = server
            .modern(
                token,
                "get_article_status",
                json!({"profile_id":profile,"article_id":article}),
            )
            .await;
        let foreign = rpc_result(&foreign.text().await.unwrap());
        assert_eq!(foreign["result"]["isError"], true);
        assert_absent(&foreign, &markers);
    }
    assert_eq!(
        server
            .get(
                &format!("/api/v1/profiles/{other_profile}/articles/{article}"),
                OWNER
            )
            .await
            .status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        server.get(&collection, "invalid-token").await.status(),
        StatusCode::UNAUTHORIZED
    );
    let list = accepted(server.get(&collection, OWNER).await).await;
    assert_eq!(list["articles"][0]["id"], article);
    assert_absent(&list, &markers);

    let response = server
        .modern(OWNER, "list_articles", json!({"profile_id":profile}))
        .await;
    assert_eq!(response.status(), StatusCode::OK);
    let stream = response.text().await.unwrap();
    let cursor = stream
        .lines()
        .find_map(|line| line.strip_prefix("id:"))
        .unwrap()
        .trim()
        .to_owned();
    let listed = rpc_result(&stream);
    assert_eq!(
        listed["result"]["structuredContent"]["articles"][0]["id"],
        article
    );
    assert_absent(&listed, &markers);
    let status = rpc_result(
        &server
            .modern(
                OWNER,
                "get_article_status",
                json!({"profile_id":profile,"article_id":article}),
            )
            .await
            .text()
            .await
            .unwrap(),
    );
    assert_eq!(status["result"]["structuredContent"]["status"], "drafted");
    assert_absent(&status, &markers);
    // Private article inputs are not accepted by either MCP metadata schema.
    let injected = rpc_result(
        &server
            .modern(
                OWNER,
                "get_article_status",
                json!({"profile_id":profile,"article_id":article,"draft":"must-not-be-accepted"}),
            )
            .await
            .text()
            .await
            .unwrap(),
    );
    assert_eq!(injected["result"]["isError"], true);

    let removed = server
        .http
        .delete(format!(
            "{}/api/v1/profiles/{profile}/evidence/{}",
            server.base,
            source["id"].as_str().unwrap()
        ))
        .bearer_auth(OWNER)
        .send()
        .await
        .unwrap();
    assert_eq!(accepted(removed).await["local_payload_removed"], true);
    for path in [
        &route,
        &format!("{route}/evaluation"),
        &format!("{route}/export"),
    ] {
        assert_eq!(server.get(path, OWNER).await.status(), StatusCode::CONFLICT);
    }
    assert_eq!(
        server
            .post(&format!("{route}/draft"), OWNER, &draft(&imported))
            .await
            .status(),
        StatusCode::CONFLICT
    );
    let state: Value = serde_json::from_slice(
        &std::fs::read(server.directory.path().join("data/state.json")).unwrap(),
    )
    .unwrap();
    assert_absent(&state["articles"], &markers);
    // Held-out source remains canonical until separately revoked; derived bodies are already clear.
    let removed = server
        .http
        .delete(format!(
            "{}/api/v1/profiles/{profile}/evidence/{}",
            server.base,
            heldout["id"].as_str().unwrap()
        ))
        .bearer_auth(OWNER)
        .send()
        .await
        .unwrap();
    assert_eq!(accepted(removed).await["local_payload_removed"], true);
    server.restart().await;
    assert_eq!(
        server.get(&route, OWNER).await.status(),
        StatusCode::CONFLICT
    );
    let metadata = accepted(server.get(&collection, OWNER).await).await;
    assert_eq!(metadata["articles"][0]["status"], "invalidated");
    assert_absent(&metadata, &markers);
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
    assert_eq!(replay.status(), StatusCode::OK);
    let replay = rpc_result(&replay.text().await.unwrap());
    assert!(replay.get("result").is_some());
    assert_absent(&replay, &markers);
    scan_absent(&server.directory.path().join("data"), &markers);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn article_preparation_rejects_ineligible_and_heldout_duplicate_sources() {
    let server = Server::new().await;
    let profile = server.profile().await;
    let foreign_profile = server.profile().await;
    let mut inputs = Vec::new();
    for authorship in ["quoted", "ai_generated", "uncertain"] {
        let mut input = evidence(
            authorship,
            &format!("Synthetic {authorship} text."),
            "training",
            &["voice_analysis", "generation"],
        );
        input["authorship"] = json!(authorship);
        input["reviewed_spans"][0]["authorship"] = json!(authorship);
        inputs.push(input);
    }
    let mut unreviewed = evidence(
        "unreviewed",
        "Synthetic unreviewed text.",
        "training",
        &["voice_analysis", "generation"],
    );
    unreviewed["reviewed_spans"] = json!([]);
    unreviewed["span_review_confirmed"] = json!(false);
    inputs.push(unreviewed);
    inputs.push(evidence(
        "no-generation",
        "Synthetic analysis-only text.",
        "training",
        &["voice_analysis"],
    ));
    inputs.push(evidence(
        "held-out",
        HELD_OUT,
        "held_out",
        &["evaluation", "voice_analysis", "generation"],
    ));
    let mut invalid_ids = Vec::new();
    for input in inputs {
        invalid_ids.push(
            server.add(&profile, &input).await["id"]
                .as_str()
                .unwrap()
                .to_owned(),
        );
    }
    let duplicate = server
        .add(
            &profile,
            &evidence(
                "held-out-duplicate-training",
                HELD_OUT,
                "training",
                &["voice_analysis", "generation"],
            ),
        )
        .await;
    invalid_ids.push(duplicate["id"].as_str().unwrap().to_owned());
    let foreign = server
        .add(
            &foreign_profile,
            &evidence(
                "foreign",
                ORIGINAL,
                "training",
                &["voice_analysis", "generation"],
            ),
        )
        .await;
    invalid_ids.push(foreign["id"].as_str().unwrap().to_owned());
    let route = format!("/api/v1/profiles/{profile}/articles");
    let version = server.version(&profile).await;
    for id in invalid_ids {
        let response = server.post(&route, OWNER, &prepare(version, &[&id])).await;
        assert!(matches!(
            response.status(),
            StatusCode::BAD_REQUEST | StatusCode::NOT_FOUND
        ));
        assert_absent(
            &accepted(server.get(&route, OWNER).await).await,
            &[ORIGINAL, HELD_OUT, BRIEF_MARKER],
        );
        assert_eq!(
            accepted(server.get(&route, OWNER).await).await["articles"],
            json!([])
        );
    }
    let good = server
        .add(
            &profile,
            &evidence(
                "allowed",
                ORIGINAL,
                "training",
                &["voice_analysis", "generation"],
            ),
        )
        .await;
    assert_eq!(
        server
            .post(
                &route,
                OWNER,
                &prepare(version, &[good["id"].as_str().unwrap()])
            )
            .await
            .status(),
        StatusCode::CONFLICT
    );
    let mut mismatch = prepare(
        server.version(&profile).await,
        &[good["id"].as_str().unwrap()],
    );
    mismatch["brief"]["audience"] = json!("another audience");
    let packet = accepted(server.post(&route, OWNER, &mismatch).await).await;
    assert_eq!(packet["coverage"]["target_context_matched"], false);
    assert_eq!(packet["excerpts"][0]["context_matched"], false);
    assert!(!packet["warnings"].as_array().unwrap().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn heldout_evaluation_requires_permission_original_review_and_no_training_duplicate() {
    let server = Server::new().await;
    let profile = server.profile().await;
    let source = server
        .add(
            &profile,
            &evidence(
                "training",
                ORIGINAL,
                "training",
                &["voice_analysis", "generation"],
            ),
        )
        .await;
    server
        .add(
            &profile,
            &evidence(
                "without-evaluation",
                HELD_OUT,
                "held_out",
                &["voice_analysis"],
            ),
        )
        .await;
    let mut generated = evidence(
        "generated-evaluation",
        "Synthetic generated held-out input.",
        "held_out",
        &["evaluation"],
    );
    generated["authorship"] = json!("ai_generated");
    generated["reviewed_spans"][0]["authorship"] = json!("ai_generated");
    server.add(&profile, &generated).await;
    let duplicate_text = "Synthetic duplicate holdout and training marker 719842.";
    server
        .add(
            &profile,
            &evidence(
                "duplicate-training",
                duplicate_text,
                "training",
                &["voice_analysis", "generation"],
            ),
        )
        .await;
    server
        .add(
            &profile,
            &evidence(
                "duplicate-held-out",
                duplicate_text,
                "held_out",
                &["evaluation"],
            ),
        )
        .await;
    let packet = prepared(&server, &profile, source["id"].as_str().unwrap()).await;
    let route = format!(
        "/api/v1/profiles/{profile}/articles/{}",
        packet["metadata"]["id"].as_str().unwrap()
    );
    let mut input = draft(&packet);
    input["artifact"]["content"] = json!("");
    input["artifact"]["verification"] =
        json!({"status":"not_run","method":"","observed_result":""});
    accepted(server.post(&format!("{route}/draft"), OWNER, &input).await).await;
    let evaluated = accepted(server.get(&format!("{route}/evaluation"), OWNER).await).await;
    assert_eq!(evaluated["held_out"], json!([]));
    assert_eq!(evaluated["status"], "incomplete");
    assert_eq!(evaluated["human_voice_verdict"], "pending");
    assert_absent(&evaluated, &[HELD_OUT, duplicate_text, DRAFT_MARKER]);
    let exported = accepted(server.get(&format!("{route}/export"), OWNER).await).await;
    assert_eq!(
        exported["manifest"]["artifact_verification"]["status"],
        "not_run"
    );
    assert_eq!(exported["manifest"]["evaluation_status"], "incomplete");
    assert_absent(&exported, &[HELD_OUT, duplicate_text]);
}
