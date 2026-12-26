# Memory entity executor

The executable memory adapter projects approved evidence into an explicitly
isolated memory gateway. The uncomfortable limitation is that the inspected
memory server provides neither authentication nor complete erasure. A working
HTTP response proves neither tenant isolation nor deletion from every retained
copy.

## Contract and source

The local 1.11.0 server on SurrealDB 4.0.1 serves the same routes, but this client
has not been run against it. The entity contract was inspected at surreal-memory-server revision
`1184156d9cf2fb576faf83284cb7339f42011ef5` (package 1.10.2, SurrealDB dependencies
pinned to 3.3.0). `MemoryClient` uses these source routes:

| Operation | Route | Accepted response |
| --- | --- | --- |
| Project one entity | `POST /api/v1/entities/` | 201 entity |
| Reconcile original input | `GET /api/v1/entities/search?q=...` | 200 entity array |
| Read neighborhood | `GET /api/v1/entities/{name}/neighbors?depth=...&limit=...` | 200 graph |
| Remove projected entity | `DELETE /api/v1/entities/{name}` | 204 empty response |

The input is exactly `name`, `entity_type`, and `observations`. An accepted create
response must match all three fields. Search is a substring search upstream; only
one exact name with the exact type and ordered observations reconciles an
uncertain create. No match leaves the operation unresolved. A conflicting or
duplicate exact match fails. The adapter never retries a write or turns a failed
reconciliation into a second POST.

Graph DTOs retain entity names, types, observations, timestamps, record identities,
and relation names/types/timestamps. Embedding vectors are omitted. The caller
supplies the current host-owned projection-name set; returned entities outside it
and edges whose endpoints are absent from the returned entity set are removed.
Duplicate mapped entity names fail. Names are encoded as URL path segments and
search values as query pairs.

## Connection prerequisites

Construction requires a validated exact tenant/profile binding, an explicit
in-memory gateway bearer, and an affirmative gateway-isolation confirmation.
The confirmation is an operator assertion, not an automatic security audit.
Before enabling execution, deploy an authenticated gateway enforcing the selected
binding and an isolated namespace/database for the profile. The host remains
responsible for authorization, current consent, immutable operation intent,
profile-version fences, and mapping ownership. Tokens are not loaded by this
adapter and its credential-bearing client has no Debug implementation.

The host installs `with_dispatch_check` to recheck current consent and profile
version after the awaited database probe, immediately before an entity POST.
This addresses revocation during the probe. Failure prevents source dispatch;
identity-only reads and cleanup deletes remain available. The callback is optional
at the adapter layer, so host integration must supply it for evidence execution.

The host must authorize both remote projection and remote embedding before
creating entities: the inspected server synchronously computes embeddings during
entity creation. Only reviewed, permitted training evidence may be projected;
held-out evaluation samples and revoked evidence must remain excluded.

Each entity operation first observes the configured database with the documented
read-only `GET /version` endpoint. A stable 4.x release passes if it is at least
4.0.1 and at least `expected_server_version`, with or without the `surrealdb-`
prefix. Releases 3.x and 5.x and prereleases fail. Configuration pins and the memory server's `/health`
package version are not database-version evidence. This does not instantiate a
database client, open a schema session, or run migrations. The official protocol
reference is [SurrealDB HTTP protocol](https://github.com/surrealdb/docs.surrealdb.com/blob/main/src/content/reference/rest-api/http-protocol.mdx).

Database endpoint roots and `/rpc` or `/rpc/` are supported. `ws` maps to `http` and
`wss` to `https`, with the documented probe at that origin's `/version`. Other path
prefixes are rejected during construction; no reverse-proxy URL is guessed.
Deployments with path-prefixed database gateways require an explicit supported
version-probe configuration in a later change. The probe receives no gateway
bearer or database credentials. If unauthenticated version observation is denied,
execution fails closed. Transport requires HTTPS, except that the
`local_loopback` mode allows plain HTTP to a numeric loopback address.

## Retention and unsupported surfaces

Entity deletion confirms only the upstream entity-and-relations transaction. The
receipt always reports `erased_everywhere: false`; backups, embedding providers,
logs, or other retained copies are outside that transaction. The host may retain
opaque cleanup mappings after consent withdrawal without retaining source bodies.

The client does not call raw memory, memory history, v2 durable-operation, SQL, or
unscoped full-graph routes. It does not implement semantic MCP retrieval, arbitrary
relation writes, graph rebuilds, or EdgeQuake execution. Those are separate
capabilities, not implied by entity projection or neighborhood retrieval.

## Verification boundary

`crates/adt-adapters/tests/memory_client.rs` supplies synthetic HTTP peers for
projection/reconciliation/deletion, foreign graph filtering, encoded identity,
wrong observed version, uncertain and mismatched create responses, gateway
credentials, missing isolation/scope, and database probe paths. These tests must
run with the integrator's completed phase gate. Their presence is not evidence of
a successful run. Live SurrealDB 4.x compatibility, deployed gateway isolation,
provider retention, and real credentials remain unverified until separately
authorized live checks occur.
