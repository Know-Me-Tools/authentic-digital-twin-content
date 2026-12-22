# HTTP MCP and administration service

The service provides independent profiles, explicitly authorized evidence, local eligibility inventories and durable job inspection through Axum. `adt-server` calls the same `adt-core` host operations from REST and MCP. Explicit host grants can enable concrete UAR generation and memory projection; configuration alone cannot. It does not install agents or certify human authorship.

The uncomfortable limit: durable metadata is not a distributed agent runtime. This release supports one process owning a data root. Configured external systems remain unverified; interrupted running work is blocked for explicit operator reconciliation. A queued local rebuild can resume under a currently configured authorized principal.

## Start and configuration

Run the built binary with `adt-server --config <configuration.json>`. Configuration uses the following fields; the integrator owns runnable examples and exact dependency pins.

| Field | Meaning |
| --- | --- |
| `bind` | Explicit host and port, such as `127.0.0.1:8643`. No default public bind. |
| `data_root` | Absolute private canonical storage root, outside the distributable skill. One writer owns it. |
| `admin_root` | Absolute compiled React asset directory or null. Assets are served at `/`, `/admin` and `/assets/...`. |
| `allowed_hosts` | Exact HTTP Host strings including port. |
| `allowed_origins` | Explicit browser origins including scheme and port. No wildcard CORS. |
| `principals` | Array of `{token_sha256, principal:{tenant_id,subject,profile_ids,can_create_profiles}}`. Digest is lowercase SHA256; the raw bearer token is never configuration data. |
| `adapters` | Optional validated configuration from [adapter contracts](../storage/adapters.md); defaults disabled. No credential environment values are resolved. |
| `execution` | Default-disabled host execution with exact profile grants and outbound policy. Credential references resolve only for enabled authorized operations. |
| `composition` | Optional one-request article composition with exact tenant, subject and profile grants; default disabled. See [composition](../storage/composition.md). |
| `discovery` | Optional fixed Node/helper paths, overrides and explicit host-operator tenant/subject grants. Inventory never installs or starts services. |

All API and MCP requests require `Authorization: Bearer <token>`. This bounded digest registry is a service/gateway seam, not an identity provider. A tenant-admin profile grant is the explicit string `*`; creating a profile requires that grant plus create permission. The server derives tenant and subject exclusively from the verified registry entry. Operators must provision/rotate credentials out of band. Restart with an updated registry to revoke a credential. Changed principal/profile scopes cannot reuse prior transport persistence; old metadata remains inaccessible to that changed scope. Keep the data root private according to operator policy.

REST routes and JSON fields follow the frozen [service contract](../architecture/service-contract.md). Every response uses `Cache-Control: no-store`. Errors are bounded and never echo an evidence body. Static files are limited to the configured root, including canonical-path containment for symlink targets. The admin has a same-origin content policy. No credential is injected into assets.

## MCP protocol and tools

Only `/mcp` exposes MCP, using official rmcp 3.7.0 Streamable HTTP. There is no stdio transport and no old `/sse` or message endpoint. SSE is the response framing inside Streamable HTTP, not a second transport.

| Advertised revision | Path | Boundary scenario |
| --- | --- | --- |
| `2026-07-28` | Stateless per-request metadata, discovery and durable SSE event replay | Official client discovery/mutation/query and explicit `Last-Event-ID` replay after restart |
| `2025-11-25` | Initialize/initialized, persisted negotiation and session restore | Official client handshake/mutation/query; raw session identity reused after restart and deleted with authenticated HTTP DELETE |

This is an implemented allowlist, not an independent conformance certification. The phase verification receipt determines which scenarios actually passed. Other revisions are not advertised. Protocol sources: [current Streamable HTTP specification](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/streamable-http), [2025-11-25 transport](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports), [SDK release](https://github.com/modelcontextprotocol/rust-sdk/releases/tag/rmcp-v3.7.0). Context7's older README excerpts contradicted 3.7.0 source on modern replay; the implementation follows the pinned source.

For an rmcp 3.7 client, select `ClientServiceExt::serve_with_lifecycle` with `ClientLifecycleMode::Discover { preferred_versions: vec![ProtocolVersion::V_2026_07_28] }` for the modern revision. Plain `ServiceExt::serve` retains the legacy initialize lifecycle regardless of a modern ClientConfig preference. A standalone discovery request after legacy initialization does not seed automatic per-request metadata. The acceptance test explicitly selects each lifecycle and checks the resulting peer revision.

Available tools: `capabilities`, `profiles_list`, `profiles_create`, `profiles_get`, `evidence_list`, `evidence_add`, `evidence_delete`, `jobs_create`, `jobs_list`, `jobs_get`, `jobs_events`. Their JSON schemas are returned by `tools/list`. Profile operations require `profile_id`; evidence add accepts an `evidence` object matching EvidenceInput; deletion also requires `evidence_id`; job inspection requires `job_id`; events optionally accepts `after` (default zero). `jobs_create` accepts `kind: "rebuild"` and optional `expected_version`.

Article tools are `list_articles` and `get_article_status`. Both return metadata only; see the [article API](article-workflow.md). Changing a source's permissions, and preparing, composing or exporting an article, are REST-only.

External tools are `external_admit`, `external_list`, `external_get`, `external_events`, `external_execute`, `external_reconcile` and `external_cleanup`. They use the same host authorization, persistent intent and source-version fences as REST. Admission does not dispatch; execution is explicit. Reconciliation performs reads only. Results contain metadata, never retrieved excerpts, instructions or generated text. Current generated output and graph bodies are available only through authenticated no-store REST described in the [executor guide](../storage/adapters.md).

Evidence add/list tools return the explicit core metadata projection, excluding source text, source identifiers, permission explanations and context. Original source inspection is available through authenticated REST, reading current canonical records. MCP tool outputs, errors and job events do not echo raw inputs. Future generated/source-text MCP tools require a revised deletion/retention design before activation.

## Persistence and recovery

Transport files live below `data_root/transport/<principal-scope-sha256>/`. Scope hashes include tenant, subject, granted profile IDs and create permission; they are not credentials. Session filenames hash SDK session IDs. Event IDs identify one scoped stream and ordered event. Writes flush the payload before exposing its event ID; Unix also syncs the containing directory. Windows durability semantics require actual Windows verification.

The external rmcp SessionStore persists initialization parameters only. The EventStore persists server responses/events, never MCP evidence request bodies. Axum authenticates before the SDK and rejects session/event IDs absent from the currently verified scope before restore, replay or deletion. A reconnect cannot use another subject's session even within one tenant. Every tool repeats shared-core profile authorization.

An event cursor replays later events from exactly its originating stream with original IDs. Unknown, expired or wrong-scope cursors return 404 before SDK replay. Retained replay is finite; application job events provide durable cursor polling across connections. Replay is metadata-only, so deleting evidence cannot leave its source text in an earlier replay response. Session deletion removes the persisted handshake; subsequent calls using it return 404.

Local jobs persist queue acceptance before a response, then run through the shared core worker. Disconnect does not cancel a job. Restart resumes currently authorized queued jobs and preserves core's explicit blocked state for interrupted running work. Evidence deletion advances the version fence, removes local source payload and invalidates dependent work. Configured projection targets produce pending cleanup receipts; configuration never makes remote erasure complete.

## Boundary verification

`crates/adt-server/tests/service.rs` starts the actual compiled child process, uses real TCP HTTP and the official rmcp client, terminates/restarts the process and checks:

- two-profile/tenant isolation, invalid bearer and Origin rejection, and unauthorized evidence/job mutations;
- rejected consent, unconfirmed review, overlapping spans and invalid UTF-8 boundaries leave no partial record or corpus-version change;
- a mixed original/quoted/AI record plus held-out, unreviewed and use-excluded records produces exactly the permitted reviewed original-word inventory through HTTP;
- identical held-out/training bytes receive zero training credit in either import order;
- both protocol revisions, real evidence mutation/query, metadata-only tool results;
- source inspection through no-store REST, durable local rebuild/events;
- evidence deletion followed by restart and nonempty metadata replay;
- absence of the distinctive synthetic source from all transport persistence files;
- principal-scoped session restore, replay isolation and session deletion;
- absence of legacy SSE and stdio routes.

The additional `real_service_adapter_capabilities_and_invalid_startup` scenario starts the real service with reserved `.invalid` endpoint configuration, checks configured-unverified capabilities and unavailable generation, and verifies deletion returns pending projection receipts. An embedded database configuration must exit before creating its data root. These checks perform configuration validation only. The separate `crates/adt-server/tests/external.rs` scenarios exercise the concrete executor through the real host and synthetic HTTP peers, including restart uncertainty, scoped generation/graph output and revocation during preflight. Synthetic version responses do not certify a live deployment.

Run these only at the completed production boundary, under the integrator's single Cargo writer. This file records scenario intent. The latest recorded result is in [service setup](../service.md#verification). Browser acceptance is owned separately in `tests/service/admin-browser.test.mjs`. Exact shared-remote SurrealDB 3.3.0, UAR/EdgeQuake integration and Windows execution remain NOT RUN unless a separate receipt proves them.
