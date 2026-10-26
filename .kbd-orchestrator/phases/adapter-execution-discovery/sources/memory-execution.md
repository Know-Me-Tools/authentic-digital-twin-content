# Memory executor contract assessment

Date: 2026-10-26. Purpose: input to the next bounded Authentic Digital Twin adapter plan. This report is source-backed design evidence, not an implementation or live compatibility receipt.

## Scope and evidence

Read-only inspection of `/Users/gqadonis/Projects/prometheus/surreal-memory-server`, resolving to the T7 checkout, at HEAD `1184156d9cf2fb576faf83284cb7339f42011ef5`. A targeted `git diff --name-only` over the inspected API, contracts, operation, MCP and storage files returned no differences. No files in that repository were changed. No builds, service starts, credentials, database connections, network calls, migrations, embeddings or uploads were performed.

The inspected workspace pins `surrealdb = "=3.3.0"` and `surrealdb-types = "=3.3.0"`; memory-server package version is `1.10.2`. Dependency pins are not evidence of a deployed database version. The ADT source inspected was `/tmp/adt-multi-profile-service`, including its existing `adt-adapters` configuration and prepared-operation contracts. The user requires remote SurrealDB exactly 3.3.0; generic skill instructions permitting embedded storage do not apply to this task.

## Recommended finite slice

Implement an executable entity projection adapter using a real HTTP client, exercised through the ADT host against a local synthetic contract server. Keep external execution disabled by default. Resolve only server-owned tenant/profile bindings. Before a mutating remote operation, require explicit execution authority, current consent and remote-projection permission, current corpus version, a separate exact observed database-version check, and an authenticated isolated gateway/service binding.

Persist a metadata-only operation/name/content-hash record before admission. Support entity create, exact reconciliation after uncertain admission, bounded graph retrieval and entity deletion. Use deterministic opaque server-generated entity names to associate the remote graph with canonical evidence and its version. Do not use raw memory or durable add-memory operations for evidence projection: their retention semantics preserve source text after live-memory deletion.

Semantic entity search is a separate executable capability through the memory server's Streamable HTTP MCP endpoint `/mcp/http`. A REST neighborhood traversal is a graph query, not semantic search or content generation. Do not add stdio or legacy SSE to ADT. No generic remote rebuild API was established; a rebuild workflow must orchestrate documented operations with explicit versioned publication and failure receipts rather than invent a backend command.

The uncomfortable limitation: a successful remote entity DELETE proves the inspected live entity/relations transaction completed. It does not prove global erasure from backups, provider logs, prior generated artifacts, other projections, or a different database.

## Exact entity and relation DTOs

`CreateEntityRequest` (`src/contracts.rs:39-63`) is JSON with exactly the relevant fields:

```json
{
  "name": "server-generated-opaque-projection-name",
  "entity_type": "server-selected-projection-type",
  "observations": ["explicitly authorized synthetic observation"]
}
```

The source validates nonempty name, type and observations. It allows a string-vector coercion, but ADT should send the canonical JSON array and validate its own stricter bounded input. Do not depend on unknown-field rejection: this source DTO has no `deny_unknown_fields` annotation.

`Entity` (`crates/surreal-memory/src/entity.rs:12-34`) contains:

| Field | Source Rust type | Adapter interpretation |
| --- | --- | --- |
| `id` | `Option<RecordId>` | Preserve/parse conservatively; confirm exact JSON serialization with an actual contract fixture before depending on its wire shape. |
| `name` | `String` | Exact projection identity selected by the ADT host. |
| `entity_type` | `String` | Exact expected projection type. |
| `observations` | `Vec<String>` | Exact expected observation array for reconciliation. |
| `embedding` | `Option<Vec<f32>>`, serde default | Derived vector; do not expose or use as an authorship assertion. |
| `created_at` | `Datetime` | Server timestamp, separate from source capture time. |
| `updated_at` | `Datetime` | Server timestamp, separate from source version. |

`CreateRelationRequest` (`src/contracts.rs:65-97`) is `{"from": string, "to": string, "relation_type": string}`. Names/type must be nonempty and from/to must differ. `Relation` (`entity.rs:40-58`) contains `id: Option<RecordId>`, `from: String`, `to: String`, `relation_type: String`, and `created_at: Datetime`.

`KnowledgeGraph` (`entity.rs:62-66`) is `{"entities": Entity[], "relations": Relation[]}`. `SemanticSearchResult` (`entity.rs:70-74`) is `{"entity": Entity, "similarity": f32}`. Do not reinterpret a relation's `from`/`to` as a record ID: the graph traversal source uses entity names. The adapter must validate returned entity names and relation endpoints against the allowed projection ledger before exposing results under a profile.

## Exact REST routes and behavior

Routes are mounted in `src/api/mod.rs:118-126`; handlers are in `src/api/entities.rs`.

| Operation | Route and input | Observed source behavior |
| --- | --- | --- |
| Create entity | `POST /api/v1/entities/` with `CreateEntityRequest` | Returns HTTP 201 and `Entity`. Storage computes its embedding synchronously before writing. |
| Batch create | `POST /api/v1/entities/batch` with `CreateEntityRequest[]` | Returns `Entity[]`; storage loops item by item, so do not claim atomic batch admission. |
| Reconcile/search | `GET /api/v1/entities/search?q=<URL-encoded query>` | Returns `Entity[]`; substring search, not exact lookup. ADT must match exact name/type/observations. |
| Full graph | `GET /api/v1/entities/` | Returns `KnowledgeGraph`; database-wide, no pagination or caller scope. Prefer bounded neighborhood reads for the public ADT interface. |
| Delete entity | `DELETE /api/v1/entities/{URL-encoded name}` | Returns HTTP 204. Storage deletes entity and incoming/outgoing relations in one transaction. An absent name also succeeds. |
| Add observations | `POST /api/v1/entities/{name}/observations`, `{"observations": string[]}` | Returns updated `Entity`; not a replacement/idempotency primitive. |
| Create relation | `POST /api/v1/entities/relations` with `CreateRelationRequest` | Returns HTTP 201 and `Relation`. No source-backed idempotency key. |
| Batch relations | `POST /api/v1/entities/relations/batch` with array | Returns `Relation[]`; item-wise storage loop, not atomic batch. |
| Neighborhood | `GET /api/v1/entities/{name}/neighbors?depth=2&limit=50` | Returns `KnowledgeGraph`. Defaults depth 2, limit 50; storage clamps depth to 5. |
| Path | `GET /api/v1/entities/{name}/path/{to}?max_depth=4` | Returns `{"paths": string[][], "from": string, "to": string}`. Path elements are entity names. |

There is no entity `GET /api/v1/entities/{name}` handler in the inspected router. Do not invent one for reconciliation. The search endpoint defaults an absent `q` to empty text; ADT must always supply its exact opaque name when reconciling.

### Neighborhood identity and bounds

`expand_neighbors` (`storage/surreal.rs:3583-3634`) starts from the supplied entity name, uses bound SQL parameters for relation reads, and returns entities plus directed relations named by `from` and `to`. It deduplicates relations by `(from, to, relation_type)`. Its outer-loop entity limit is not a strict bound on every accumulated relation or the inner frontier, so the ADT client needs its own bounded response/body policy. Responses can contain edge endpoints outside the returned entity array at the traversal boundary; validate ownership through ADT's projection ledger, not only membership in that returned array.

`get_related` (`storage/surreal.rs:3637-3663`) interpolates entity name and optional relation type into SQL. This is an observed input-boundary hazard. Avoid that route for arbitrary user inputs in this slice; prefer the inspected bound-parameter neighborhood/path operations. No neighboring memory-server fix is part of this task.

### Create reconciliation and duplicate handling

Entity name has a unique index (`storage/migrations/mod.rs:114`), while `create_entity` uses `db.create("entity")` with a generated record identity (`storage/surreal.rs:1866-1880`). Repeating POST is not an idempotent success contract. Unique-index failures can be surfaced as generic API failures; do not assume HTTP 409.

After a timeout or lost response, retain an uncertain state and query search using the host's original opaque name. Reconcile only if exactly the expected entity name/type/observation payload is present. A conflicting payload must remain a conflict. Do not blindly POST again or mark success from a substring match. If the name is absent, an explicit retry policy still needs to account for a late original request; the current backend offers no caller operation-ID transaction for entity creation.

Projection names should bind tenant/profile/evidence/corpus version in an opaque deterministic form, with the mapping stored only by the host. Namespace/database isolation remains the authorization boundary; a naming convention alone is not access control.

## Semantic search over HTTP MCP

`src/mcp/http.rs:33-78` mounts Streamable HTTP at `/mcp/http`. The same source also exposes legacy SSE, but ADT is authorized to use only Streamable HTTP.

`semantic_search` arguments (`src/mcp/handlers.rs:232-253,318-338`) are:

```json
{"query": "synthetic query", "limit": 10, "threshold": 0.5}
```

Query must be nonempty; limit is 1-100; threshold is 0.0-1.0. Defaults are 10 and 0.5. The handler (`handlers.rs:529-544`) returns `CallToolResult.content` with a text item containing JSON `SemanticSearchResult[]`. Use the official MCP client and explicitly test the supported negotiated revision against this server; local SDK compatibility cannot be assumed from the ADT server's newer SDK version.

Filter every returned entity through the current tenant/profile projection ledger and revoked-version fence. Semantic relevance does not establish authentic authorship, consent, or a current source version. A successful search does not generate an article.

## Durable operations: useful contract, unsuitable for purge-sensitive raw evidence

`POST /api/v2/operations/` accepts `OperationRequest` (`src/operations.rs:80-121`):

```json
{
  "operation_id": "caller-stable-operation-id",
  "schema_version": 2,
  "kind": "add_memory",
  "dependencies": [],
  "payload_hash": "sha256-of-compact-serde-json-payload",
  "payload": {
    "content": "synthetic content only",
    "user_id": "server-selected-scope",
    "agent_id": null,
    "session_id": null,
    "categories": []
  }
}
```

The hash is SHA-256 of `serde_json::to_vec(payload)` (`operations.rs:2209-2220`), not a generic arbitrary canonical-JSON standard. Match that serialization contract and test object-key ordering with the pinned implementation. Supported kinds are `add_memory`, `create_task_stream`, `add_task_step`, `complete_step`, and `rekey_agent_id`; no entity-ingest, graph-rebuild or purge kind exists in this source. Rekey is a loopback-only operator operation and is outside this adapter slice.

New admission returns 202; matching operation replay returns 200; reuse of an ID with a different hash returns 409 (`operations.rs:2098-2140`). `GET /api/v2/operations/{id}` returns `OperationReceipt`. `GET .../{id}/events?after=<u64>` produces SSE events named `operation_state`, with event ID equal to sequence and JSON `OperationEvent` data (`operations.rs:2157-2206`). Retry and reject routes exist, but ADT must not expose arbitrary backend IDs or operator authority.

`OperationReceipt` fields (`operations.rs:128-149`): operation ID, schema version, kind, payload hash, dependencies, state, blocked_by, optional result/error, executor_generation, executor_progress_seq, executor_exit_count, optional executor_last_exit/executor_error, progress_seq, created_at, updated_at. States are accepted, validated, blocked, planned, processing, indexed, committed and rejected; only committed/rejected are terminal. `OperationEvent` fields: operation_id, sequence, optional from_state, to_state, optional detail, executor_generation, occurred_at.

The durable operation record retains original `payload` and `result` (`operations.rs:190-212`). The normal memory delete transaction inserts `old_content` and `new_content` into `memory_history` before deleting the live memory (`storage/surreal.rs:2186-2230`). History remains exposed by `GET /api/v1/memory/{id}/history` (`src/api/memory.rs:20-26,142-153`). Therefore do not put raw author evidence into add-memory/v2 operations and do not claim deletion purges it. Even rejecting an operation is not payload erasure. No complete purge endpoint was established.

## Isolation and actual remote-version attestation

The inspected REST and MCP routes have no credential/principal middleware. `src/main.rs:151-158` explicitly describes the surface as unauthenticated and defaults `API_HOST` to all interfaces. `src/api/mod.rs:113-136` merges REST/MCP with permissive CORS. Sending a bearer token directly to this server does not make it authenticated. Memory `user_id`, `agent_id` and `session_id` fields are query filters, not authorization.

The ADT configuration should require one isolated memory service/database binding per tenant/profile behind an authenticated gateway, with gateway identity/scope enforcement verified separately. Each binding needs an endpoint, credential reference, namespace/database and deployment attestation that the service actually points to that database. Do not allow callers to select endpoints, database names or backend object IDs.

`GET /health` returns status, service name and the memory-server package version (`src/api/mod.rs:137-145`). `GET /ready` reports ledger/storage/coordinator and embedding flags; it does not attest database identity, namespace, database name or SurrealDB version (`mod.rs:147-182`). Both are insufficient for the required exact 3.3.0 gate.

The integrator independently verified current official SurrealDB documentation via Context7: read-only **GET `/version`** returns text such as `surrealdb-3.x`. Official source: https://github.com/surrealdb/docs.surrealdb.com/blob/main/src/content/reference/rest-api/http-protocol.mdx . Use this explicit probe against the configured database endpoint, with bounded response parsing and an exact final observed version of `3.3.0`; a memory-server `/health` version is not a substitute. This report records that documentation handoff; no probe was executed. Scheme/base-path handling, TLS, authentication requirements and the exact configured endpoint still need a concrete runtime fixture and later authorized live acceptance.

As a separate source cross-check, the cached exact Rust SDK 3.3.0 `src/method/version.rs` implements `Surreal::version().await`, strips a `surrealdb-` prefix and parses semver; `src/engine/remote/mod.rs:319` sends RPC method `version`. Do not instantiate memory `SurrealStorage::new` for a harmless version check: its constructor runs migrations and embedding-index setup (`storage/surreal.rs:802-817`).

An observed 3.3.0 version alone does not prove the memory service uses that server/database, that its schema is compatible, that access is scoped, or that deletions are consistent. Keep version observation and gateway/service-isolation attestation as separate prerequisites and separate receipt fields.

## Concrete live configuration and authorization needed later

- Authenticated per-profile gateway URL and credential reference; deployment evidence that the gateway limits access to the intended isolated memory service.
- Server-owned tenant/profile-to-namespace/database mapping and evidence of that service's database binding.
- Configured remote SurrealDB endpoint and permission for the read-only version probe. If direct DB authentication is required, dedicated database-user credential references; never inferred root authority.
- Existing initialized compatible schema. Starting a new memory service can run migrations/index setup and requires separate approval; ADT must not do it automatically.
- Approved embedding provider/model/dimension and permission for any source transmission that the memory service's embedding operation would cause.
- Explicit synthetic live-test scope, permitted operations and cleanup policy before any mutation. Private corpus upload remains separately authorized.

No credentials need to be read or supplied for the current local contract-server tests. Production secrets must not appear in source, fixtures, persisted events, error bodies or transport logs. Test doubles establish wire/control behavior, not live database compatibility.

## Optional EdgeQuake contract observations

Installed tool-schema metadata was inspected without invoking the service. Confirmed arguments:

- `eq_ingest`: optional content, title, upload_ref, workspace_id. Async admission returns document/task identity and pending status.
- `eq_document_delete`: document_id, optional workspace_id, mandatory `confirm: true`; accepted deletion still has deleted=false until its task reaches indexed.
- `eq_task_get`: task_id; ready only when status is indexed; failed is failure, not completion.
- `eq_search`: query plus workspace_id/document_ids, scope, mode, limit/max_results and optional filters. Modes naive/local/global/hybrid/mix return evidence handles and retrieval identity.
- `eq_fetch`: retrieval_id, view toc/chunks/entities/citations/full, optional ids/include_subgraph and budget/cursor options. Returns evidence, not generated prose.

No universal graph-rebuild tool was established. No EdgeQuake source checkout, remote MCP transport version, installed workspace ownership, or actual response serialization was verified. Keep it disabled by default. A future enabled implementation must bind workspace and document IDs server-side, poll async operations to actual terminal state, and distinguish admission from searchable/indexed success and scoped deletion from global erasure.

## Acceptance boundary proposed

Use synthetic fixtures only. At the completed production boundary, exercise the real ADT host and HTTP adapter against a contract server for: two profile bindings; explicit execution/consent/version gates; exact create payload; response identity mismatch rejection; uncertain-create reconciliation without blind retry; bounded graph result ownership; entity deletion receipts; observed-version mismatch; gateway errors without credential/body logging; and disabled optional EdgeQuake behavior. Include a restart/revocation race through the durable ADT job path so a stale remote result cannot publish into current local state.

These local tests are necessary but insufficient for live certification. Remote SurrealDB 3.3.0, the actual memory-server deployment, gateway isolation, embedding execution, complete downstream retention cleanup, Windows/Linux and live MCP revision compatibility remain NOT RUN.
