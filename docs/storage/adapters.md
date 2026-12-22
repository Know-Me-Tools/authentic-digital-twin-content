# Explicit remote execution

The application host now executes concrete UAR and surreal-memory HTTP clients. Configuration remains side-effect free. All remote execution is disabled by default and must be enabled with exact tenant/profile grants, destination bindings and current evidence permissions. No constructor resolves credentials, connects, creates a service or migrates a database.

The uncomfortable limit is retention: deleting a KB document or graph entity does not erase UAR task history, provider logs or backups. Generation therefore requires explicit remote-retention consent. Receipts never certify erased-everywhere.

## Architecture and source authority

UAR is the sole orchestrator; inference remains behind its liter-llm integration. The inspected UAR 1.3.0 source commit is 774469746fee4de99be41dc1cd231857067e4487. Its used capabilities, KB and collaboration contracts match the earlier source inspection. This is source compatibility, not a live runtime test. [The source report](../../.kbd-orchestrator/phases/adapter-execution-discovery/sources/uar-1.3-source-confirmation.md) records paths and limitations.

Canonical evidence stays in profile-scoped files. Remote UAR KBs and memory entities are derived projections. Each profile needs a unique owner/KB and owner/workspace/team binding; shared team history across profiles is rejected. Memory bindings need unique service endpoints and namespace/database pairs backed by actual authenticated gateway isolation. Scope fields alone are not access control.

The memory client uses entity creation, exact reconciliation, bounded mapped neighborhoods and entity/relation deletion. It deliberately avoids raw-memory and v2-operation APIs that retain source payload history. It checks an actual database /version response for exactly 3.3.0 before writes. See [memory executor details](memory-executor.md). Database endpoints accept root or /rpc forms; reverse-proxy prefixes require an explicit supported mapping and are currently rejected. No database username/password reference is resolved by this executor; it sends no database credential and performs no migration.

EdgeQuake remains optional, disabled by default and configuration-only. No executable EdgeQuake contract is certified in this phase. Core operation does not depend on it.

## Configuration and authorization

[The service example](../../config/service.example.json) leaves adapters empty and execution disabled. Adapter mappings use the existing typed AdapterConfig shape: UAR endpoint, bearer_token_env and bindings containing tenant_id, profile_id, owner_key, workspace_id, team_instance_id, knowledge_base_id. Memory mappings contain database_endpoint, expected_server_version and profile bindings containing memory_endpoint, bearer_token_env, namespace, database and database credential references. Credentials are references, never literal values. Unknown fields and secret-bearing URLs are rejected.

The following is a separate execution section for a synthetic deployment example. Every placeholder must be replaced from an authorized, verified installation; leave enabled false until that verification and destination permission exist.

```json
{
  "enabled": false,
  "http": {
    "mode": "https_only",
    "timeout_ms": 30000,
    "max_request_bytes": 8388608,
    "max_response_bytes": 4194304
  },
  "grants": [{
    "tenant_id": "synthetic-tenant",
    "profile_id": "synthetic-profile",
    "allow_uar_upload": true,
    "allow_generation": true,
    "allow_memory_projection": false,
    "memory_gateway_isolation_confirmed": false,
    "uar_expected_version": "1.3.0",
    "uar_instance_id": "operator-verified-instance",
    "uar_member_id": "operator-verified-team-member",
    "uar_role": "operator-verified-role",
    "reservation": { "tokens": 4096, "costMicrounits": 100000, "elapsedSeconds": 120 }
  }]
}
```

Production HTTP policy requires HTTPS. SyntheticLoopback is an explicit test mode restricted to numeric loopback addresses; it must not be used to relabel the existing live HTTP service as a synthetic peer. A verified TLS gateway or separately designed authorized local transport policy is required before production reuse of such an endpoint. Redirects, ambient proxies and automatic retries are disabled. Request/response sizes and deadlines are bounded at the outbound data/credential boundary; errors omit peer bodies, URLs and secrets.

Host authorization and profile ACLs precede any credential lookup. Matching grants are required even when adapters are configured. Callers cannot supply target endpoints, tenants, teams, KBs, namespaces, credentials or remote IDs. Upload/projection requires remote_projection and remote_embedding permission. Generation additionally requires generation and remote_retention. Only reviewed human-original training spans are projected; held-out duplicate hashes are excluded. Original and projected hashes remain separate.

## Durable operation flow

REST base: /api/v1/profiles/{profile}/external-operations.

| Action | Endpoint relative to base | Behavior |
|---|---|---|
| Admit | POST base | Persist current source/version selection and host binding; does not send remote data. |
| Inspect | GET base or /{operation}; GET /{operation}/events | Scoped metadata and durable progress only. |
| Execute | POST /{operation}/execute | Explicitly execute approved commands after durable intent and consent/version checks. |
| Reconcile | POST /{operation}/reconcile | Read remote state without automatically repeating writes. |
| Cleanup | POST /{operation}/cleanup | Invalidate locally; cancel/delete mapped remote work, retaining narrower receipts. |
| Result | GET /{operation}/result | Authenticated no-store current generated output, labeled AI-generated. |
| Graph | GET /{operation}/graph | Current mapped memory neighborhood, authenticated and no-store. |

Request kinds are uar_upload, uar_generate and memory_project, with evidence_ids, expected_version and optional instruction. MCP exposes the same host operation admission/execution/reconciliation metadata; it never returns source bodies or generated output into transport replay.

UAR upload uses multipart approved text. A 202 receipt means admitted, not indexed. Lost upload responses remain uncertain with no blind repost. Generation explicitly searches the bound KB and accepts only current locally mapped excerpts before creating/admitting a task on the existing configured team. It requires matching owner/workspace/team/task/attempt, confirmed execution effects and valid cited output. Provider/model provenance is unknown unless actually observed; model-generated claims do not establish runtime identity.

Command IDs, exact bodies, source version and correlations persist before dispatch. Restart performs no write automatically. Reconciliation is read-only. Source invalidation atomically clears retained request bodies, instructions, context and results; only metadata and cleanup mappings survive. No obsolete source snapshot or body-bearing event history is retained. Late receipts may add cleanup correlation but cannot publish stale output. Unknown write admission requires operator reconciliation, never automatic replay.

The earlier prepare_operation metadata API remains available for portable planning. A prepared record is not a completed remote operation. Public adapter capability status remains configured_unverified until separate actual execution receipts exist; syntax validation never means connected.

## Known limits

- Uploads, status reads and cleanup share one lifetime limit of 256 commands per
  operation. A large upload that stays pending through repeated reconciliation can use
  up the limit, after which cleanup requests are refused. Use small uploads, and avoid
  repeated polling.
- An inconclusive memory lookup is recorded as uncertain. A later exact match may not
  return the operation to completed; inspect its command records.

Both were raised in review and are tracked in
[status and expected improvements](../roadmap.md#known-defects).

## Existing service reuse

[Discovery](../../scripts/service-discovery/README.md) inventories existing launch agents and applies explicit configuration before candidate resolution. It never installs or restarts services. The admin uses an explicit action and requires a separate allowed tenant/subject list. Native inspection reports unknown health/compatibility/authorization. The pure resolver accepts fresh scoped verification receipts, but the native HTTP inventory route does not yet produce those receipts or auto-update adapter configuration. Until an authorized verifier is connected, reuse uses explicit operator configuration after verification; ambiguity remains manual.

## Verification and live prerequisites

The consolidated phase gate runs the real Axum process, canonical Store and HTTP clients against synthetic protocol peers, alongside prior REST/MCP, browser and portability checks. Read actual [phase receipts](../../.kbd-orchestrator/phases/adapter-execution-discovery/) before claiming a pass.

Live verification is NOT RUN. It requires the runtime owner's verified UAR 1.3.0 build/instance, authenticated TLS endpoint, scoped owner/workspace/team/member/KB identities, explicit token references and approved reservation; a shared SurrealDB 3.3.0 version endpoint and authenticated per-profile isolated memory gateways; and owner permission for the exact source uses/destinations. No private corpus, credentials or provider request was sent by this phase. Windows/Linux execution, semantic graph quality and human voice acceptance remain unverified.
