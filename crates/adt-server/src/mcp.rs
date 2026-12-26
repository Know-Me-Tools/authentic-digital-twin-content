use crate::{core_call, start_rebuild};
use adt_core::{EvidenceInput, Principal, Store};
use rmcp::{
    ErrorData, RoleServer, ServerHandler,
    model::{
        CallToolRequestParams, CallToolResponse, CallToolResult, Implementation, ListToolsResult,
        PaginatedRequestParams, ProtocolVersion, ServerCapabilities, ServerConfig, Tool,
    },
    service::RequestContext,
};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::borrow::Cow;

#[derive(Clone)]
pub(crate) struct TwinMcp {
    store: Store,
    principal: Principal,
    capabilities: Value,
    external: crate::execution::ExternalHost,
}

impl TwinMcp {
    pub(crate) fn new(
        store: Store,
        principal: Principal,
        capabilities: Value,
        external: crate::execution::ExternalHost,
    ) -> Self {
        Self {
            store,
            principal,
            capabilities,
            external,
        }
    }

    async fn execute(&self, name: &str, args: Value) -> Result<Value, adt_core::Error> {
        let store = self.store.clone();
        let principal = self.principal.clone();
        match name {
            "capabilities" => {
                let _: Empty = parse(args)?;
                Ok(self.capabilities.clone())
            }
            "profiles_list" => {
                let _: Empty = parse(args)?;
                core_call(move || {
                    store
                        .list_profiles(&principal)
                        .map(|profiles| json!({"profiles":profiles}))
                })
                .await
            }
            "profiles_create" => {
                let args: CreateProfile = parse(args)?;
                core_call(move || {
                    store
                        .create_profile(&principal, args.name, args.description)
                        .map(|p| json!(p))
                })
                .await
            }
            "profiles_get" => {
                let args: Profile = parse(args)?;
                core_call(move || {
                    store
                        .get_profile(&principal, &args.profile_id)
                        .map(|p| json!(p))
                })
                .await
            }
            "list_articles" => {
                let args: Profile = parse(args)?;
                core_call(move || {
                    store
                        .list_articles(&principal, &args.profile_id)
                        .map(|articles| json!({"articles": articles}))
                })
                .await
            }
            "get_article_status" => {
                let args: ArticleReference = parse(args)?;
                core_call(move || {
                    store
                        .article_metadata(&principal, &args.profile_id, &args.article_id)
                        .map(|article| json!(article))
                })
                .await
            }
            "evidence_list" => {
                let args: Profile = parse(args)?;
                core_call(move || store.list_evidence(&principal, &args.profile_id)
                    .map(|records| json!({"evidence":records.iter().map(|e| e.metadata()).collect::<Vec<_>>()}))).await
            }
            "evidence_add" => {
                let args: AddEvidence = parse(args)?;
                core_call(move || store.add_evidence(&principal, &args.profile_id, &args.evidence)
                    .map(|record| json!({"evidence":record.evidence.metadata(),"reused":record.reused}))).await
            }
            "evidence_delete" => {
                let args: Evidence = parse(args)?;
                core_call(move || {
                    store
                        .delete_evidence(&principal, &args.profile_id, &args.evidence_id)
                        .map(|receipt| json!(receipt))
                })
                .await
            }
            "jobs_create" => {
                let args: CreateJob = parse(args)?;
                if args.kind != "rebuild" {
                    return Err(adt_core::Error::Validation(
                        "Only local rebuild is available",
                    ));
                }
                let profile_id = args.profile_id.clone();
                let accepted = core_call(move || {
                    store.enqueue_rebuild(&principal, &args.profile_id, args.expected_version)
                })
                .await?;
                start_rebuild(
                    self.store.clone(),
                    self.principal.clone(),
                    profile_id,
                    accepted.id.clone(),
                );
                Ok(json!(accepted))
            }
            "jobs_list" => {
                let args: Profile = parse(args)?;
                core_call(move || {
                    store
                        .list_jobs(&principal, &args.profile_id)
                        .map(|jobs| json!({"jobs":jobs}))
                })
                .await
            }
            "jobs_get" => {
                let args: Job = parse(args)?;
                core_call(move || {
                    store
                        .get_job(&principal, &args.profile_id, &args.job_id)
                        .map(|job| json!(job))
                })
                .await
            }
            "jobs_events" => {
                let args: Events = parse(args)?;
                core_call(move || {
                    store
                        .job_events(&principal, &args.profile_id, &args.job_id, args.after)
                        .map(|events| json!(events))
                })
                .await
            }
            "external_admit" => {
                let args: ExternalAdmission = parse(args)?;
                let host = self.external.clone();
                core_call(move || {
                    host.admit(&principal, &args.profile_id, &args.request)
                        .map(|v| json!(v))
                })
                .await
            }
            "external_list" => {
                let args: Profile = parse(args)?;
                core_call(move || {
                    store
                        .list_external(&principal, &args.profile_id)
                        .map(|v| json!({"operations":v}))
                })
                .await
            }
            "external_get" | "external_events" | "external_execute" | "external_reconcile"
            | "external_cleanup" => {
                let args: ExternalReference = parse(args)?;
                match name {
                    "external_execute" => self
                        .external
                        .execute(&principal, &args.profile_id, &args.operation_id)
                        .await
                        .map(|v| json!(v)),
                    "external_reconcile" => self
                        .external
                        .reconcile(&principal, &args.profile_id, &args.operation_id)
                        .await
                        .map(|v| json!(v)),
                    "external_cleanup" => self
                        .external
                        .cleanup(&principal, &args.profile_id, &args.operation_id)
                        .await
                        .map(|v| json!(v)),
                    "external_events" => {
                        core_call(move || {
                            store
                                .external_events(
                                    &principal,
                                    &args.profile_id,
                                    &args.operation_id,
                                    args.after,
                                )
                                .map(|v| json!(v))
                        })
                        .await
                    }
                    _ => {
                        core_call(move || {
                            store
                                .get_external(&principal, &args.profile_id, &args.operation_id)
                                .map(|v| json!(v))
                        })
                        .await
                    }
                }
            }
            _ => Err(adt_core::Error::Validation("Unknown tool")),
        }
    }
}

impl ServerHandler for TwinMcp {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("authentic-digital-twin", env!("CARGO_PKG_VERSION")))
            .with_instructions("Scoped evidence administration and local provenance inventories. Evidence outputs contain metadata only. Generation and remote projections require a separately verified adapter binding.")
    }

    fn supported_protocol_versions(&self) -> Cow<'static, [ProtocolVersion]> {
        Cow::Owned(vec![
            ProtocolVersion::V_2026_07_28,
            ProtocolVersion::V_2025_11_25,
        ])
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult::with_all_items(tools()))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let identity = context
            .extensions
            .get::<http::request::Parts>()
            .and_then(|parts| parts.extensions.get::<Principal>());
        if identity != Some(&self.principal) {
            return Ok(CallToolResult::structured_error(json!({"error":{"code":"unauthorized","message":"Verified request identity is required"}})).into());
        }
        if !tools().iter().any(|tool| tool.name == request.name) {
            return Err(ErrorData::invalid_params("Unknown tool", None));
        }
        let args = Value::Object(request.arguments.unwrap_or_default());
        let response = match self.execute(&request.name, args).await {
            Ok(value) => CallToolResult::structured(value),
            Err(error) => CallToolResult::structured_error(
                json!({"error":{"code":error.code(),"message":error.message()}}),
            ),
        };
        Ok(response.into())
    }
}

fn parse<T: DeserializeOwned>(value: Value) -> Result<T, adt_core::Error> {
    serde_json::from_value(value).map_err(|_| {
        adt_core::Error::Validation("Tool arguments do not match the operation schema")
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Profile {
    profile_id: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ArticleReference {
    profile_id: String,
    article_id: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CreateProfile {
    name: String,
    description: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AddEvidence {
    profile_id: String,
    evidence: EvidenceInput,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Evidence {
    profile_id: String,
    evidence_id: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CreateJob {
    profile_id: String,
    kind: String,
    expected_version: Option<u64>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Job {
    profile_id: String,
    job_id: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Events {
    profile_id: String,
    job_id: String,
    #[serde(default)]
    after: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ExternalAdmission {
    profile_id: String,
    request: adt_core::ExternalRequest,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ExternalReference {
    profile_id: String,
    operation_id: String,
    #[serde(default)]
    after: u64,
}

fn object(properties: Value, required: &[&str]) -> Value {
    json!({"type":"object","properties":properties,"required":required,"additionalProperties":false})
}

fn tools() -> Vec<Tool> {
    let string = json!({"type":"string"});
    let authorship = json!({"type":"string","enum":["human_original","human_edited_ai","ai_generated","quoted","uncertain"]});
    let evidence = object(
        json!({
            "source_id":string,"text":{"type":"string","minLength":1},"authorship":authorship,
            "context":object(json!({"channel":string,"audience":string,"occurred_at":{"type":["string","null"]}}), &["channel","audience"]),
            "permissions":object(json!({"consent_confirmed":{"type":"boolean"},"allowed_uses":{"type":"array","items":string},"source_authority":string}), &["consent_confirmed","allowed_uses","source_authority"]),
            "split":{"type":"string","enum":["training","held_out"]},
            "reviewed_spans":{"type":"array","items":object(json!({"start_byte":{"type":"integer","minimum":0},"end_byte":{"type":"integer","minimum":0},"authorship":authorship}), &["start_byte","end_byte","authorship"])},
            "span_review_confirmed":{"type":"boolean"}
        }),
        &[
            "source_id",
            "text",
            "authorship",
            "context",
            "permissions",
            "split",
        ],
    );
    let mut entries = vec![
        (
            "capabilities",
            "Read adapter status without contacting external services",
            object(json!({}), &[]),
        ),
        (
            "profiles_list",
            "List profiles authorized for this principal",
            object(json!({}), &[]),
        ),
        (
            "profiles_create",
            "Create an empty independent profile; requires tenant-admin create permission",
            object(
                json!({"name":string,"description":{"type":["string","null"]}}),
                &["name"],
            ),
        ),
        (
            "profiles_get",
            "Read one authorized profile",
            object(json!({"profile_id":string}), &["profile_id"]),
        ),
        (
            "evidence_list",
            "List evidence metadata only; never returns source text",
            object(json!({"profile_id":string}), &["profile_id"]),
        ),
        (
            "list_articles",
            "List article metadata only; composing and draft bodies are available through authorized REST",
            object(json!({"profile_id":string}), &["profile_id"]),
        ),
        (
            "get_article_status",
            "Read current article metadata, including invalidation; never returns brief, draft or held-out text",
            object(
                json!({"profile_id":string,"article_id":string}),
                &["profile_id", "article_id"],
            ),
        ),
        (
            "evidence_add",
            "Store explicitly authorized evidence; returns metadata only",
            object(
                json!({"profile_id":string,"evidence":evidence}),
                &["profile_id", "evidence"],
            ),
        ),
        (
            "evidence_delete",
            "Revoke evidence and remove local payload; remote erasure remains receipt-dependent",
            object(
                json!({"profile_id":string,"evidence_id":string}),
                &["profile_id", "evidence_id"],
            ),
        ),
        (
            "jobs_create",
            "Queue a durable local eligibility inventory rebuild, not a semantic graph",
            object(
                json!({"profile_id":string,"kind":{"type":"string","enum":["rebuild"]},"expected_version":{"type":["integer","null"],"minimum":0}}),
                &["profile_id", "kind"],
            ),
        ),
        (
            "jobs_list",
            "List durable jobs for an authorized profile",
            object(json!({"profile_id":string}), &["profile_id"]),
        ),
        (
            "jobs_get",
            "Inspect a durable job and its actual status",
            object(
                json!({"profile_id":string,"job_id":string}),
                &["profile_id", "job_id"],
            ),
        ),
        (
            "jobs_events",
            "Read persisted ordered metadata events after an optional sequence",
            object(
                json!({"profile_id":string,"job_id":string,"after":{"type":"integer","minimum":0}}),
                &["profile_id", "job_id"],
            ),
        ),
    ];
    entries.push(("external_admit","Persist a scoped external operation intent; returns metadata only",object(json!({"profile_id":string,"request":object(json!({"kind":{"type":"string","enum":["uar_upload","uar_generate","memory_project","edgequake_upload"]},"evidence_ids":{"type":"array","items":string},"expected_version":{"type":["integer","null"]},"instruction":{"type":["string","null"]}}), &["kind","evidence_ids"])}), &["profile_id","request"])));
    entries.push((
        "external_list",
        "List external operation metadata",
        object(json!({"profile_id":string}), &["profile_id"]),
    ));
    for (name, description) in [
        ("external_get", "Read external operation metadata"),
        ("external_events", "Read persisted metadata-only progress"),
        (
            "external_execute",
            "Dispatch authorized persisted work explicitly; returns metadata only",
        ),
        (
            "external_reconcile",
            "Read remote status for known durable mappings without repeating writes",
        ),
        (
            "external_cleanup",
            "Clear local private payload and request mapped remote cleanup",
        ),
    ] {
        entries.push((name,description,object(json!({"profile_id":string,"operation_id":string,"after":{"type":"integer","minimum":0}}), &["profile_id","operation_id"])));
    }
    entries
        .into_iter()
        .map(|(name, description, schema)| {
            Tool::new(
                name,
                description,
                schema.as_object().expect("object schema").clone(),
            )
        })
        .collect()
}
