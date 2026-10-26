# Storage and retrieval assessment for the multi-profile Digital Twin service

Assessment only, 2026-10-26. No source repository changes, database connections, migrations, service starts, secret reads, embeddings or uploads were performed. Historical KBD position is phase-3b-substrate-hardening; the current user request is a new service phase, whose state is owned by the parent integrator.

## Recommended boundary

Keep canonical original evidence and author substrates in profile-scoped files, with versioned manifests and explicit consent/use metadata. Treat Surreal-memory and EdgeQuake as optional, separately configured projections behind the ADT application service. A shared remote SurrealDB 3.3.0 is viable as the target, but this assessment is not a current integration pass. Fail closed when a configured remote integration is missing, incompatible or unready; do not substitute embedded storage.

Use a trusted tenant-to-namespace/database mapping and a profile authorization check in the ADT service/gateway. Do not let MCP callers select arbitrary namespace/database names or accept a profile ID as proof of access. Prefer a dedicated database/profile partition for the memory-server adapter initially because its entity operations are not profile-scoped. Never reuse an existing general agent-memory database as the author's canonical source corpus.

The uncomfortable failure: calling the current memory API's delete endpoint can appear to remove evidence while leaving its original text in memory history. A public deletion promise must cover history, graph relationships, chunks, vectors, summaries, caches and provider copies, or visibly remain incomplete.

## Source inventory and identity

- Actual repository: `/Users/gqadonis/Projects/prometheus/surreal-memory-server`, resolving to `/Volumes/T7/Projects/prometheus/surreal-memory-server`.
- Inspected commit: `1184156d9cf2fb576faf83284cb7339f42011ef5`.
- `git status --short` returned empty at the end of source inspection.
- Read project AGENTS, selected ADT team manifest, ADT storage and retrieval skills/contracts, and `prometheus-rust-workspace`. No Rust implementation or Cargo command was run.
- A bounded filesystem search of the supplied project locations did not locate an EdgeQuake source checkout. The connected tool declarations were inspected without invoking the service. Do not claim a locally verified EdgeQuake code revision or deployment version.

Paths below are relative to the memory-server repository unless stated otherwise.

## SurrealDB 3.3.0 compatibility evidence

1. `Cargo.toml:14-15` pins `surrealdb` and `surrealdb-types` to `=3.3.0`. The library inherits these dependencies (`crates/surreal-memory/Cargo.toml:49-50`). This establishes selected SDK versions, not current server compatibility by itself.
2. `crates/surreal-memory/tests/load_repro_baseline.md:168-184` records a scratch 3.3.0 server test at historical code `d0caa4c`: HNSW search, writes and mixed 50/50 concurrency 128 completed with zero errors; the mixed run used 3,200 operations. Earlier rows explicitly record failures before that fix. These are existing receipts, not tests executed today against current HEAD.
3. `.kbd-orchestrator/phases/surrealdb-3x-connection-model/plan.md:7-12` targets SDK/server 3.3.0 only and specifies an isolated scratch server rather than the shared server.
4. Current `SurrealStorage::new` connects, then automatically runs migrations and index creation/rebuild (`crates/surreal-memory/src/storage/surreal.rs:805-819`). Therefore merely constructing it against a shared database is a mutation, not a harmless connection probe. Do not instantiate this constructor against the user's database during implementation/testing without the separate approval required by the parent task.
5. The constructor path inspected does not enforce an exact remote server-version check before migration. The ADT integration must explicitly check and report remote server version 3.3.0 and separate readiness inspection from schema application.
6. Context7 resolved `/surrealdb/surrealdb` and returned upstream main-branch security/session documentation. It supports the general concepts of namespace/database isolation and SDK-clone session replay, but is not version-specific proof for 3.3.0. Some returned CRUD examples use older API shapes; do not copy them as 3.3.0 API evidence.

## Configuration and auth facts

- `SurrealConfig` supports mode, endpoint, namespace, database, username/password and auth level (`crates/surreal-memory/src/storage/surreal.rs:768-800`). Its defaults are **Embedded**, **Root**, namespace/database `default`; these are unsuitable defaults for the requested ADT remote-only adapter.
- Server mode requires an endpoint; connection calls authenticate followed by `use_ns(...).use_db(...)` (`surreal.rs:880-913`). A configuration error should be surfaced, not repaired by fallback.
- `crates/surreal-memory/src/storage/auth.rs:11-68` supports root, namespace and database authentication. Authentication returns without signing in when either username or password is absent. The ADT configuration validator must require its intended credential mode as a complete pair/reference and avoid silently treating partial credentials as anonymous.
- SDK session ownership matters: source uses ArcSwap plus shared `Arc<Surreal<Any>>`, and its 3.3.0 receipts show per-operation SDK clone/sign-in churn. Avoid changing shared namespace/authentication in concurrent requests and avoid opening a fresh cloned SDK session for every operation.
- `src/api/mod.rs:100-149` constructs one shared storage-backed router and merges MCP, REST and A2A endpoints, with `CorsLayer::permissive()` and tracing. No authentication middleware is installed in this inspected router. Deployment middleware could add protection, but no deployed protection was inspected or verified. Treat the server as an internal backend behind ADT authorization, not the public admin endpoint.

## Scope and deletion gaps

- `Memory` contains optional `user_id`, `agent_id`, `session_id`, arbitrary metadata and a scope enum. Scope defaults to global (`crates/surreal-memory/src/memory.rs:13-31,121-177`). No first-class tenant/profile field exists in that structure.
- REST collection filters are optional query fields; GET/PUT/DELETE by ID pass only the ID to storage (`src/api/memory.rs:17-110`). These filters are not an authenticated principal.
- `get_memory` selects a typed record by ID without owner scope (`surreal.rs:2126-2141`). Entity deletion matches global name and deletes all relations referring to it (`surreal.rs:1924-1939`); entity search likewise has no profile predicate (`1943-1951`). Sharing one database across unrelated author profiles without an enforcing adapter is unsafe.
- `delete_memory` atomically inserts a `memory_history` row containing the original content and deletes the active memory (`surreal.rs:2186-2229`). History schema persists old/new content (`storage/migrations/mod.rs:184-191`). This is revision history, not erasure.
- The inspected delete-memory transaction does not implement an ADT source-to-chunk/entity/edge/summary/cache/EdgeQuake purge. A profile/source revision ledger and projection dependency mapping are still needed in ADT.
- Recommended deletion sequence: authorize profile/source; durably revoke/tombstone it in the canonical manifest; exclude it from every retrieval immediately; enqueue idempotent backend purge/invalidation jobs; retain only non-content audit identifiers/hashes as policy permits; display incomplete backend cleanup until receipts confirm it. Regeneration must use the new corpus/profile version and cannot resurrect revoked source hashes.

## Durable operations versus durable MCP sessions

- `src/operations.rs:80-124` defines a schema-versioned `OperationRequest` with operation ID, dependencies, canonical payload hash and payload. The supported kinds inspected are add-memory, create-task-stream, add-task-step, complete-step and an agent-ID rekey operation. It is not a general-purpose graph-rebuild, profile-onboarding or deletion engine.
- The operation service persists operation/event state; `event_stream` first subscribes, reads durable history after a sequence and fills gaps on lag (`src/operations.rs:1545-1589`). This is useful adapter behavior for observable long-running work.
- Actual REST routes are under `/api/v2/operations`: submit, stats, `/{id}`, `/{id}/events`, retry and reject (`src/api/mod.rs:128`; `src/operations.rs:2042-2049`). Admission alone is not completion; committed/rejected are terminal operation states (`src/operations.rs:47-77`).
- Operation handlers take IDs and no profile authorization principal (`src/operations.rs:2071-2140`); the rekey operation has an explicit loopback guard. ADT must authorize every job/status/event access and use scoped opaque mapping rather than exposing arbitrary backend operation IDs.
- `src/mcp/http.rs:38-78` uses rmcp Streamable HTTP at `/mcp/http` with **LocalSessionManager** and also exposes legacy SSE routes. Its 24-hour keepalive is not session persistence across restart. Do not reuse the router unchanged for the new HTTP-only, durable-session requirement. Job replay and MCP session durability are separate acceptance criteria.

## Optional EdgeQuake adapter facts

Connected declarations inspected only, no tool invocation or content access:

- `eq_ingest(content?, title?, upload_ref?, workspace_id?)` admits asynchronously, returning pending status and a task ID.
- `eq_task_get(task_id)` reports task state; ready requires `indexed`.
- `eq_document_delete(confirm, document_id, workspace_id?)` requires confirm true, returns accepted/task ID, and deleted remains false until its task reaches indexed.
- `eq_search` supports explicit workspace, document IDs/filter and modes naive/local/global/hybrid/mix; returns evidence handles rather than an LLM-authored answer.

These declarations support a narrow internal MCP projection adapter with configured workspace mapping, submit/poll/fetch/delete, and explicit admission/ready states. They do not establish backend tenant authorization, complete deletion semantics, graph extraction version, tool deployment identity, or resumability. Verify those against an actual pinned checkout and a separately approved synthetic remote test before claiming compatibility. Core evidence administration and provenance must remain usable when EdgeQuake is unconfigured.

## Concrete first slice and later acceptance

First coherent vertical slice: create two synthetic tenant/profile identities; explicitly add local evidence with provenance/permission fields; persist profile/corpus revision and observable projection job; expose authenticated profile-scoped list/status and deletion; surface disabled/not-configured integration state. The React admin and MCP must exercise the same application services. This can verify canonical isolation and revocation without any live external write.

Remote acceptance remains a separate **not run** gate until authorized endpoint, credential reference and isolated namespace/database are provided. It must check exact server version 3.3.0; least-privilege authentication; separate tenant/profile scopes including graph traversal and history; repeat ingestion/hash replay; restart and progress replay; interrupted deletion/invalidation; schema/embedding-dimension mismatch; and no payload retention after an agreed purge. Use synthetic fixtures and do not run the memory server's automatic migrations against a shared production database.

## Verification performed and limits

Performed: read-only Git identity/status, manifest/source inspection, bounded path discovery, Context7 documentation lookup, connected EdgeQuake tool-schema inspection. No files changed except this requested assessment under `/tmp`.

Not run: Cargo/build/tests, live 3.3.0 server compatibility, auth/RLS attack scenarios, migrations, service deployment, EdgeQuake ingestion/deletion, Windows or Linux execution. All claims above separate source capabilities and historical receipts from current runtime evidence. Parent integrator owns KBD state and implementation decisions.
