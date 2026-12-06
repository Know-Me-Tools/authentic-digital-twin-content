# Streamable HTTP MCP assessment

Status: assessment only, 2026-10-26. No server, build, credential access, database call or production implementation was performed. Proposed contracts below are not implemented APIs. Parent owns KBD state and implementation dispatch.

## Decision and uncomfortable limitation

Use the official `rmcp` SDK, exact candidate version `3.7.0`, behind Axum, with **only Streamable HTTP**. SSE response framing inside Streamable HTTP is needed for streaming and replay; it is not the obsolete two-endpoint HTTP+SSE transport. Do not enable `transport-io`, expose stdio, or implement the legacy SSE transport.

Durable MCP session metadata and replay events do not make a durable agent job. The SDK cannot recover a suspended Rust future after a process crash. Application jobs need durable state, events, idempotency and explicit recovery independently of the MCP connection. Restart-safe execution must remain unverified until the production persistence path passes a restart integration scenario.

Official latest release resolves to [rmcp 3.7.0](https://github.com/modelcontextprotocol/rust-sdk/releases/tag/rmcp-v3.7.0), released October 22. The local cached crate matches version 3.7.0 and declares Rust minimum 1.88. Its lockfile resolves Axum 0.8.9; that is dependency evidence, not independent confirmation that 0.8.9 is the newest Axum. Current `versions.toml` does not pin these dependencies. It says architecture/pin edits require deliberate handling; parent must resolve that existing authority before adding pins.

## Protocol contract

Recommend an initial explicit compatibility matrix of `2026-07-28` and `2025-11-25`. SDK source supports additional known revisions, but advertise only the revisions exercised by the completed-phase integration gate.

| Revision | SDK behavior and planned claim |
| --- | --- |
| 2026-07-28 | Current published specification; stateless request metadata, `server/discover`, no initialize handshake. Application state remains durable. Support must include modern metadata/header validation and Streamable HTTP replay. |
| 2025-11-25 | Initialize/initialized negotiation and session IDs, using the same Streamable HTTP endpoint. Persist handshake metadata through `SessionStore`; persist replay through `EventStore`. |
| Earlier | Not part of initial advertised support. Do not claim conformance merely because rmcp recognizes a revision. |

The [current transport specification](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/streamable-http) defines modern metadata and headers. The [2025-11-25 transport specification](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports) defines initialized sessions on one endpoint, JSON/SSE responses and `Last-Event-ID` resumption. Disconnection alone must not be interpreted as cancellation of a durable application job.

Context7 was resolved to `/modelcontextprotocol/rust-sdk` and queried for transport integration and persistence/auth. Its retrieved README excerpts were stale: they called 2026-07-28 a draft and said modern replay was unavailable. Tagged/cached 3.7.0 source and the published specification take precedence. Do not copy its older `stateful_mode` examples.

## Verified SDK integration points

Source root: `/Users/gqadonis/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/rmcp-3.7.0/`. These source locations were read, not compiled.

- `src/transport/streamable_http_server/tower.rs`: `StreamableHttpService::new(factory, Arc<SessionManager>, config)` is a Tower service suitable for `axum::Router::nest_service`. The service factory returns `Result<ServerHandler, std::io::Error>` and must not capture mutable per-request identity as global state.
- `StreamableHttpServerConfig::default()` supports `.with_legacy_session_mode(bool)`, `.with_json_response(bool)`, `.with_allowed_hosts(...)`, `.with_allowed_origins(...)`, `.enforce_origin_validation()`, `.with_max_request_body_bytes(...)` and `.with_stateless_protocol_metadata_required(bool)`.
- For both proposed revisions retain legacy session mode; it affects pre-2026 revisions, while modern requests remain stateless. Do not require modern-only metadata globally while advertising legacy support. Override `ServerHandler::supported_protocol_versions()` with the chosen allowlist.
- Set the public `config.session_store` field after constructing the default config. The config is non-exhaustive, so an external struct literal is unsuitable.
- `LocalSessionManager::default().with_event_store(Arc<dyn EventStore>)` supplies persistent event replay without replacing the session manager. Its live sessions remain in memory; the external session store restores negotiation state.
- `server/discover` and protocol version handling are implemented in `src/handler/server.rs`; revision constants and `NO_INITIALIZE` are in `src/model.rs`.
- Required SDK feature is `transport-streamable-http-server` with the server/tool capabilities actually used. Verify the final resolved feature graph excludes any stdio transport exposure. A dependency containing unrelated code is different from an exposed endpoint.

### Persistence trait signatures

The following are exact method shapes from `session/store.rs`:

```rust
// EventStore: Send + Sync + 'static, using async_trait
async fn store_event(&self, stream_id: &str, event: &ServerSseMessage)
    -> Result<EventId, EventStoreError>;
async fn replay_events_after(&self, last_event_id: &str)
    -> Result<EventStream, EventStoreError>;

// SessionStore: Send + Sync + 'static, using async_trait
async fn load(&self, session_id: &str)
    -> Result<Option<SessionState>, SessionStoreError>;
async fn store(&self, session_id: &str, state: &SessionState)
    -> Result<(), SessionStoreError>;
async fn delete(&self, session_id: &str)
    -> Result<(), SessionStoreError>;
```

Events must commit before returning their globally unique opaque IDs. Replay resolves the ID to exactly one stream and returns strictly subsequent events with their original IDs. A finite replay stream supports reconnect/poll; a shared log can tail new events.

`SessionState` contains only the client's `InitializeRequestParams`. It does not persist authenticated identity, permissions, running tools or application jobs. `SessionRestoreMarker` is provided during handshake replay. Restore replays initialize and initialized; handlers must avoid repeating non-idempotent application work there.

Modern replay GET requires `Last-Event-ID`; without it the SDK returns 405. In the read source, an EventStore replay error is logged and yields an empty stream. Validate cursor ownership/expiry before invoking this path; define observable application recovery behavior rather than treating an empty replay as proof of job completion.

## Authentication and ownership boundary

Axum middleware must authenticate every request, including GET replay and DELETE session teardown, and inject a verified application `AuthContext` into request extensions. rmcp injects `http::request::Parts` into `RequestContext.extensions`; handlers can then read `Parts.extensions` for that context. Never log the full parts object because it contains headers.

Neither persistence trait receives request identity. An unscoped singleton store keyed only by a supplied event/session ID is insufficient. Choose either scope-bound store/service instances or an application ownership ledger checked before the SDK. Ledger records bind sessions and event streams to tenant, principal and profile; recheck current authorization on every reconnect. Session IDs, event IDs and profile IDs are identifiers, not bearer authorization.

Proposed minimal context: `principal_id`, `tenant_id`, allowed actions and allowed profiles, credential expiry/authorization revision. A tool-supplied tenant/profile cannot widen this context. Service/gateway owns authentication; UAR does not acquire a new auth subsystem.

Configure exact allowed Host and Origin values. rmcp's empty `allowed_origins` default disables Origin validation. Explicit `.with_allowed_origins(...).enforce_origin_validation()` is necessary. Missing Origin is allowed for non-browser clients, so Origin checks do not replace credentials. Prefer exact scheme/host/port; portless allowlist matching is deprecated. Body limits address an actual HTTP trust boundary; default source value is 4 MiB and oversize requests return 413.

Same-origin React administration can use `/admin` plus an authenticated application API on the same Axum origin. That does not imply MCP browser authentication is solved; gateway bearer/cookie and CSRF policy must be decided explicitly. Route names remain a proposal for the parent to standardize.

## Proposed application contract

Keep durable job operations as ordinary MCP tools initially. Do not advertise protocol task capabilities until their complete lifecycle is implemented and tested.

| Operation | Minimal input/output contract |
| --- | --- |
| Start evidence ingestion or graph rebuild | Input authorized profile, operation, expected profile/evidence revision and idempotency key. Output durable job ID and initial status. Source ingestion requires separately recorded connector/owner permission. |
| Get job | Authorized tenant/profile/job lookup returns state, durable cursor, source revisions, progress summary and structured failure. |
| Read job events | Job ID plus cursor returns monotonically ordered retained events and next cursor; same ownership check as get. |
| Request cancellation | Records cancellation intent; reports completion only when worker acknowledgement is durable. Disconnect does not call this. |

Minimum durable job record: tenant/profile/job IDs, operation, idempotency key, state, input evidence/profile revisions, authorization/provenance reference, worker lease/attempt, external orchestrator run reference if present, cancellation intent, timestamps and last committed event sequence. Minimum event: tenant/profile/job, monotonic sequence, kind, timestamp, payload and resulting state/version where relevant. These are proposed domain fields, not claimed UAR APIs.

Rebuild/ingestion workers must compare source revision before committing derived artifacts. Evidence deletion invalidates affected artifacts and queued/running generation inputs; a stale job cannot republish deleted evidence. Recovery needs a declared policy for leased jobs interrupted by a crash; never blindly rerun an externally mutating action with unknown outcome.

## Completed-phase acceptance gates

All below are **not run**. They require the completed production path and real configured collaborators; mock-only success cannot establish the claims.

1. HTTP clients exercise both advertised revisions: modern metadata/discovery and legacy handshake; unsupported revisions, invalid accept/content types and methods produce the specified outcomes. No stdio or old SSE endpoint exists.
2. A real durable job starts, returns an ID, emits committed progress, survives service restart and resumes inspection/progress without losing committed events or duplicating the operation. Both MCP replay and application job cursor APIs are exercised.
3. After restart, legacy session restore retains negotiation while using current authentication. Revoked identities cannot restore, replay, call tools or delete another session.
4. Cross-tenant and cross-profile job, session and event IDs fail authorization without disclosing payloads. Reconnect under a different principal cannot inherit ownership.
5. Repeated start with the same idempotency key/input returns the same job; changed inputs with that key report conflict. Evidence deletion during a running rebuild prevents stale artifact publication.
6. Disconnect leaves durable work inspectable; explicit cancellation transitions through durable intent and acknowledgement. Expired/unknown replay cursors produce an observable recovery result.
7. Origin rejection, oversized bodies and unauthenticated requests exercise the actual Axum route. Admin and MCP share service authorization rules; private evidence and credentials do not appear in logs or generated fixtures.

No production claims are certified by this assessment. Remote SurrealDB 3.3.0 compatibility and UAR orchestration capabilities are outside this read-only transport assessment and require separate evidence.
