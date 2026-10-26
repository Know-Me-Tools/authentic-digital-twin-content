# Optional remote adapter contracts

Implemented locally: pure configuration validation, server-owned profile bindings, explicit operation authorization, metadata-only prepared operation records and pending projection receipts. This slice contains **no remote executor**, credential lookup, client connection, automatic schema migration or external upload. A prepared record has not yet been persisted unless the application host commits it to its durable outbox.

The source-backed choice is UAR-only orchestration, using UAR's existing liter-llm inference layer. Surreal-memory and EdgeQuake are separate projection adapters. Canonical evidence and substrates remain profile-scoped files. See [UAR assessment](../architecture/source-assessments/uar.md) and [storage assessment](../architecture/source-assessments/storage.md) for inspected commits, source lines and limitations.

The uncomfortable failure is reporting erasure because a remote delete returned success while another history table, graph or model context still contains the source. This implementation can only issue a pending receipt; it cannot certify erased-everywhere or remote success.

## Public Rust API and status

`AdapterConfig::default()` disables all remote adapters. `AdapterConfig::validate()` returns `ValidatedAdapters` without reading any environment variables. Unknown JSON fields are rejected, including accidental literal credential fields. Environment references must be uppercase variable names; their values are not resolved.

`ValidatedAdapters::capabilities()` returns `AdapterCapabilities` with `adapters` and `generation`. Status is `disabled`, `configured_unverified`, or `unavailable`. The public response excludes endpoints, credentials, environment-variable names and tenant/profile bindings. Valid syntax never changes a remote adapter to connected, available or compatible. Agent extraction/generation remains unavailable pending a real explicitly authorized executor.

`check_observed_surreal_version()` requires the exact string `3.3.0` and an enabled memory adapter. It does not probe a server and does not change capability status. An executor must obtain the version from a real response and separately verify identity, permissions, migration state and durability before operations. SDK pins or a configured expected version are not observed compatibility.

## Configuration shape

The following is synthetic documentation, not a working deployment. Omit any unneeded adapter. Configured adapters require a nonempty binding list. The host owns the mapping; callers cannot submit a target endpoint/namespace/workspace to redirect an operation.

```json
{
  "uar": {
    "endpoint": "https://uar.example.invalid",
    "bearer_token_env": "ADT_UAR_TOKEN",
    "bindings": [{
      "tenant_id": "synthetic-tenant",
      "profile_id": "synthetic-profile",
      "owner_key": "synthetic-owner",
      "workspace_id": "synthetic-workspace",
      "team_instance_id": "synthetic-team",
      "knowledge_base_id": "synthetic-kb"
    }]
  },
  "surreal_memory": {
    "database_endpoint": "wss://database.example.invalid/rpc",
    "expected_server_version": "3.3.0",
    "bindings": [{
      "tenant_id": "synthetic-tenant",
      "profile_id": "synthetic-profile",
      "memory_endpoint": "https://memory.example.invalid",
      "bearer_token_env": "ADT_MEMORY_TOKEN",
      "namespace": "synthetic_tenant",
      "database": "synthetic_profile",
      "database_username_env": "ADT_DB_USERNAME",
      "database_password_env": "ADT_DB_PASSWORD"
    }]
  },
  "edgequake": {
    "mcp_endpoint": "https://edgequake.example.invalid/mcp",
    "bearer_token_env": "ADT_EDGEQUAKE_TOKEN",
    "bindings": [{
      "tenant_id": "synthetic-tenant",
      "profile_id": "synthetic-profile",
      "workspace_id": "synthetic-edge-workspace"
    }]
  }
}
```

HTTP(S) endpoints are accepted for UAR, memory service and internal EdgeQuake Streamable HTTP MCP. The database endpoint additionally accepts WS(S); embedded, memory, RocksDB and file schemes are rejected. URLs with userinfo, query credentials, fragments, missing hosts or control characters are rejected. TLS/access policy and endpoint reachability remain deployment checks; parsing performs no DNS or network work.

Memory bindings require unique `(namespace,database)` and memory-service endpoint per profile. The inspected memory server holds one database-backed storage instance, and entity/name operations can be database-wide. Its service endpoint must actually be isolated to that database and guarded by authentication; unique configuration alone does not prove that deployment. UAR bindings must not share the same owner/KB; EdgeQuake workspaces must not be shared between profiles. Actual binding IDs come from authorized existing installations, never synthetic naming conventions in production.

Database credentials are scoped database-user references; the ADT contract does not expose an embedded or root-auth option. No migration switch is provided. The existing memory-server constructor performs migration/index work, so calling it is outside this pure preparation path and needs separately approved schema operation controls.

## Host authorization and prepared outbox

The service verifies bearer identity and profile ACLs, then constructs `OperationAuthorization::from_verified_principal`. This type is not deserializable; it cannot be supplied as a trusted JSON request claim. `RemotePermission::ExplicitlyAuthorized` is additional host authority for that operation, not inferred from a configured integration. Tenant comes from this verified context, and the requested profile must be explicitly granted. The adapter must find an exact tenant/profile binding.

`ProjectionRequest` contains only source metadata and correlation IDs. The host loads its current canonical source state, approved uses and remote-object mapping; it must not trust arbitrary caller-supplied remote IDs or consent booleans. `prepare_operation` rejects stale source versions, invalid hashes, wrong scopes, absent bindings, disabled adapters and unapproved remote projection. Upload/agent work requires current consent, `remote_projection` permission and an unrevoked source. Delete preparation requires a prior canonical revocation and a recorded backend object ID; it does not require continuing upload consent after withdrawal.

The returned `PreparedOperation` contains source/profile/version/hash and the resolved target, with a `PendingProjectionReceipt`. It has no source body or credentials. The host must durably commit this metadata record before any future admission. Reauthorize and recheck corpus version immediately before execution; preparation is not a perpetual grant. Never reuse an operation ID for a different payload/version; retain correlation state and reconcile an uncertain remote outcome before retry.

| Prepared intent | Source-backed future remote surface | Limits |
|---|---|---|
| UAR ingest | Multipart `file` upload under `/api/uar/knowledge-bases/{kb}/documents` | ADT must dedupe and record returned document/job IDs; `202` is admitted, not indexed. Source content is loaded only at an explicitly authorized execution boundary. |
| UAR delete | Owner/KB-scoped document delete in the same API family | Confirmed document deletion still does not certify ADT summaries, memory or EdgeQuake erasure. |
| UAR agent run | Team task admission under `/api/v1/collaboration` | Prepared metadata requires a real task ID and expected task revision; operation ID becomes the command correlation. Runtime capability and principal/workspace ownership remain unverified. No team auto-installation. |
| Memory ingest/delete | Existing memory REST/MCP and `/api/v2/operations` contracts | Existing delete preserves history. Do not report privacy purge without a separately implemented complete cleanup contract. |
| EdgeQuake ingest/delete | Internal MCP `eq_ingest`, `eq_document_delete`, `eq_task_get` | Delete uses `confirm: true`; both operations are asynchronous. Pending/accepted is not `indexed` or erased-everywhere. |
| Rebuild | No universal backend rebuild API was established | `Rebuild` is rejected by prepared remote contracts. Local eligibility rebuild is a separate implemented core operation. |

No executable HTTP request is generated from this table in this slice. The typed target/correlation contracts prevent an inferred API from becoming an accidental side effect. An external executor must be implemented and accepted against the pinned real service contracts before enabling remote execution.

## Verification and remaining gate

Synthetic Rust contract tests exercise disabled status, safe public capabilities, exact version checks, embedded/secret-bearing URL rejection, unknown credential fields, duplicate profile targets, cross-tenant preparation, current consent, stale versions and pending deletion receipts. They do not connect to example endpoints or resolve credentials. The parent integrator runs them at the consolidated production boundary; contract tests alone do not certify remote behavior.

Required external acceptance remains **NOT RUN**: actual shared remote SurrealDB 3.3.0, database/service isolation, current memory migrations and purge behavior, UAR installed-team/KB ownership and durable ingestion, optional EdgeQuake deletion/graph invalidation, and Windows/Linux execution. The core must remain usable with all adapters disabled.
