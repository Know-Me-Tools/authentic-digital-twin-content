# Multi-profile service contract v1

Planned contract, frozen before implementation; implementation receipts determine support. No default reference-author profile. Canonical files and jobs live only under an explicit configured data root outside the distributable skill.

## HTTP and identity

All `/api/v1` and `/mcp` operations require a service-verified bearer principal. Static opaque-token digests mapped to tenant, subject, allowed profile IDs and create-profile permission are the initial service/gateway integration mechanism. No raw token is stored in configuration; no credentials are loaded during this implementation task. Synthetic test tokens are created by tests. UI keeps its operator-entered token only in memory. This mechanism is not a production identity provider or new UAR auth implementation.

Tenant and subject come only from verified credentials, never body fields. Profile access uses an explicit granted ID or configured tenant-admin wildcard; creation additionally requires create-profile permission. Cross-tenant or unauthorized profile/job/evidence/session/event lookups disclose no record contents. Server config chooses allowed origins; reject untrusted Origin values before stateful operations. Limit request size and evidence length. No wildcard CORS. MCP session and event IDs are bound to the same principal and allowed profile scope before restore/replay/delete.

REST JSON routes:

| Method/path | Request | Response |
|---|---|---|
| GET /api/v1/capabilities | none | version, adapters with disabled/configured/unverified/unavailable status and reasons |
| GET /api/v1/profiles | none | `{profiles: Profile[]}` filtered by principal |
| POST /api/v1/profiles | `{name, description?}` | Profile |
| GET /api/v1/profiles/{profile_id} | none | Profile |
| GET /api/v1/profiles/{profile_id}/evidence | none | `{profile, evidence: Evidence[]}` with revoked source bodies excluded |
| POST /api/v1/profiles/{profile_id}/evidence | EvidenceInput | Evidence plus idempotent/reused indicator as documented |
| DELETE /api/v1/profiles/{profile_id}/evidence/{evidence_id} | none | revocation receipt, corpus version and projection cleanup status |
| POST /api/v1/profiles/{profile_id}/jobs | `{kind: "rebuild", expected_version?}` | Job |
| GET /api/v1/profiles/{profile_id}/jobs | none | `{jobs: Job[]}` |
| GET /api/v1/profiles/{profile_id}/jobs/{job_id} | none | Job |
| GET /api/v1/profiles/{profile_id}/jobs/{job_id}/events?after={sequence} | none | `{events: JobEvent[], next_sequence}`; persisted ordered events, no fake progress |

### Routes added after this contract was frozen

The table above is the original first slice. The service now also provides:

| Method/path | Purpose | Details |
|---|---|---|
| POST /api/v1/profiles/{profile_id}/evidence/{evidence_id}/permissions | Change an existing source's permissions | [Composition guide](../storage/composition.md#edit-an-existing-sources-permissions) |
| GET, POST /api/v1/profiles/{profile_id}/articles and /articles/{article_id}/... | Prepare, import, compose, evaluate and export an article | [Article API](../mcp/article-workflow.md) |
| /api/v1/profiles/{profile_id}/external-operations/... | Admit, execute, reconcile and clean up remote work | [Remote execution](../storage/adapters.md) |
| GET /api/service-discovery | Inventory installed services for allowed operators | [Discovery guide](../../scripts/service-discovery/README.md) |

The evidence list now returns `{profile, evidence}` from one snapshot, so an editor can
bind a permission change to the version it displayed.

Errors use `{error:{code,message}}` with bounded non-sensitive messages. Validation 400; missing/invalid bearer 401; unauthorized scoped resource 404 or consistent 403 without existence leak; version conflict 409; unavailable backend 503 when operation requires it. Polling job events is a durable resumable application API; MCP Streamable HTTP remains the only MCP transport.

## Domain records and provenance

Profile: `id, tenant_id, name, description, version, created_at`; IDs generated server-side. EvidenceInput: `source_id, text, authorship, context, permissions, split`. Authorship enum: `human_original`, `human_edited_ai`, `ai_generated`, `quoted`, `uncertain`. Context: `channel, audience, occurred_at` (nullable if unknown); missing time remains unknown. Permissions: `consent_confirmed, allowed_uses` (array containing explicit purposes such as `voice_analysis`, `generation`, `remote_projection`), `source_authority` (user-supplied explanation of authorization). Split: `training` or `held_out`. These labels record assertions, not independently authenticated authorship.

Evidence: input fields plus `id, profile_id, tenant_id, content_sha256, created_at, revoked_at, profile_version`. Preserve submitted UTF-8 text exactly; dedupe by profile/source/content identity, never across tenants. Reject empty/oversize evidence, unsupported labels and absent explicit consent/allowed-use authority. Reusing a source with changed bytes creates a distinct version, not silent overwrite.

EvidenceInput additionally accepts `reviewed_spans` (default empty), each `{start_byte, end_byte, authorship}`, and `span_review_confirmed` (default false). Nonempty spans require explicit confirmation; the service stamps authenticated reviewer identity and review time. Boundaries must be ordered, nonoverlapping, within the source's UTF-8 byte length and on character boundaries. The preserved content hash anchors the review. Unreviewed records, uncovered spans, held-out data and non-human-original spans count as zero original training words. Rebuild counts whitespace-separated words only inside reviewed human-original spans permitted for voice_analysis. Review records are caller assertions, not independent authorship certification. The standalone skill produces this same span review handoff; mixed-source fixtures must prove quoted/AI spans are excluded.

Deletion durably removes source text from active/canonical payload storage and retains only a tombstone with identity/hash/revocation provenance as permitted. It advances corpus version, invalidates dependent artifacts and in-flight jobs, and creates/updates cleanup receipts for configured projections. Since the 2026-10-27 permission work, the tombstone also keeps the permission history and the final grant, including the operator-entered authorization basis. A partial/unknown remote purge cannot be labeled erased everywhere. A future explicit legal-retention mode is outside this first slice; do not silently keep removed text in an audit/history copy.

## Jobs and derived data

MCP evidence tools return metadata only, never raw source text or snippets; transport-persisted replay records therefore contain no source payload. REST evidence inspection is authenticated and reads current canonical records, with `Cache-Control: no-store`; deletion removes text there. Neither job events nor error messages echo source input. Do not persist MCP request bodies. Replay must reauthorize current principal/profile access. An integration scenario must add and list a distinctive source through MCP, delete it, restart, replay the original cursor and verify that source text is absent from responses and all transport persistence files. Any future source-text or generated-text MCP tool requires a new retention/revocation contract before enabling it.

Job: `id, profile_id, tenant_id, kind, status, source_version, created_at, updated_at, message, last_sequence`; statuses `queued`, `running`, `completed`, `failed`, `blocked`, `cancelled`, `invalidated`. Events: `sequence, at, status, message` (metadata only). Persist acceptance before returning a job ID; persist every transition/event. Restart reconciles interrupted running work; do not fabricate completion. Job finalization checks captured corpus version and active inputs atomically with publication. Changed/revoked inputs invalidate stale work.

Local rebuild produces an eligibility/provenance inventory with source IDs/hashes and versions. It is not a semantic graph, voice certification or generated prose. If configured remote graph/orchestration is required but not authorized/available, show blocked/partial status and precise per-adapter state. Content generation/extraction dependent on UAR stays unavailable until a real configured binding and source-transfer permission are verified.

## Remote integrations

Configuration contains endpoint references, server-owned tenant/profile bindings and credential environment-variable names, never embedded secrets. This task validates configuration without resolving credential values or contacting services. UAR-only orchestration selection uses actual knowledge/collaboration API contracts; no competing liter-llm orchestrator option. Remote SurrealDB expected server version is exactly 3.3.0; reject memory/embedded/file endpoints and incomplete namespace/database/auth references. Disable automatic migrations. A service URL or crate pin is configured/unverified, not a compatibility pass.

Surreal-memory requires isolated trusted database/profile mappings because existing entity/name operations can be database-wide and delete retains history. EdgeQuake is optional, internal MCP, scoped to configured workspace/document mapping; admitted tasks are not indexed/deleted completion. No automatic team installation, KB creation, remote upload or credential transmission occurs on config load/startup. Adapters provide typed requests/correlation/status and an explicit operation authorization boundary; external tests remain NOT RUN.

## Shared implementation boundary

`adt-core` owns the durable Store, scoped Principal/Profile/Evidence/Job structures and policy. `adt-server` owns HTTP/MCP/auth/session transport, calling the same core operations. `adt-adapters` owns pure validated configuration and explicit remote clients/status contracts. Avoid core→server dependencies. Integrator owns workspace manifests and dependency lock; coordinate any type mismatch before changing this contract. Admin uses REST and the same authorization outcomes. Skills remain portable without the service.
