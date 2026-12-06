# UAR and liter-llm assessment for the multi-profile Digital Twin service

Assessment date: 2026-10-26. Owner: systems-architect assessment role. Scope: source inspection only; no implementation, services, provider calls, credentials, deployments, tests or database access. Parent owns KBD planning and execution. The existing project waypoint remains the historical `phase-3b-substrate-hardening` obligation; this assessment does not close it.

## Decision supported by source

Use UAR as the sole **agent orchestration adapter**, with the model layer already supplied by UAR's liter-llm integration. Do not offer “UAR or liter-llm” as equivalent runtimes: liter-llm supplies model/provider APIs, streaming, embeddings, tool-call representation, budgets and a proxy/MCP interface; UAR owns the agent loop, tool governance, skills, teams, run state and checkpoints.

Keep Digital Twin profile authorization, consent, source attribution, canonical evidence, profile versions, evaluation splits, deletion/invalidation and projection receipts in the Digital Twin application. Treat UAR KBs as explicitly configured, per-profile retrieval projections. This follows the project's current filesystem-canonical rule; changing to UAR as the sole authority for all raw evidence would be a separate architecture decision and migration, not an implication of choosing UAR orchestration.

The uncomfortable failure is an apparently successful UAR upload or completed agent run being presented as a consent-valid, deleted-everywhere, author-approved voice profile. The inspected UAR contracts do not establish those Digital Twin claims.

## Exact sources and limitations

- UAR checkout: `/Users/gqadonis/Projects/prometheus/universal-agent-runtime`, resolving into `/Volumes/T7/Projects/prometheus/universal-agent-runtime`.
- UAR HEAD: `eddd5508c902f892b20042ec545900cac16747c6`. The checkout has unrelated changes. A targeted `git diff --name-only --` inspection returned no differences for the inspected collaboration, knowledge, run routes, knowledge/team domain records, Surreal ingestion provider, LLM driver/orchestrator and server wiring. Nothing was changed in this checkout.
- liter-llm checkout: UAR's real `vendor/git/liter-llm` submodule, HEAD `e446f5ef91003bbec5fce6b2f45fb94559dff335`. UAR `versions.toml:20-21` pins `liter_llm = "2.1.1"` and that commit. No separate top-level liter-llm checkout was found in the narrowly inspected usual project directory names; the initialized submodule supplied actual source.
- UAR `versions.toml:31-34` pins SurrealDB SDK/types/server `3.3.0` and a tagged image digest. This is source configuration evidence, not a live remote 3.3.0 compatibility test.
- Inspected source instructions forbid running the paused UAR phase's verification gate without explicit operator approval. No UAR checks/builds/tests or services were run. This report is not independent acceptance evidence for UAR or the new service.

All UAR path/line references below are relative to the UAR checkout above. liter-llm references are relative to its submodule root.

## Implemented UAR surfaces relevant to the adapter

| Capability | Source evidence | Consequence for the Digital Twin adapter |
|---|---|---|
| Collaboration administration | `src/uar/api/collaboration.rs:48-92`; mounted at `/api/v1/collaboration` in `src/server.rs:2467-2477` | Versioned catalog/package and deployment-binding preflight/install/list APIs exist. Their existence does not authorize installing the Digital Twin team now. |
| Team definitions, instances and task ownership | `src/uar/api/collaboration/team_planning.rs:23-48` | Routes include `GET /team-definitions`, `GET/POST /team-instances`, task create/read/claim/reassign/reviewer/state. Use actual returned IDs/revisions; do not synthesize a runtime team from a local definition file. |
| Team admission, dispatch, inspection, cancellation and recovery | `src/uar/api/collaboration/team_execution.rs:20-49`, `:86-105`, `:147-171` | Task admission is gated on runtime availability. There are normal admit, privileged queued-admit/dispatch, execution summary, run-registration, cancel and recover routes. Host context is separately host-authenticated. Do not use privileged admin routes as a generic user escape hatch. |
| Durable attempt identity and idempotent command fields | `src/uar/domain/team_execution.rs:16-31`, `:35-75`, `:102-131` | Requests carry `commandId` and expected revisions. Attempts record owner/workspace/team/task/member, run ID, fences/epochs, budget, context artifacts, status and uncertain disposition. The ADT job ledger should persist these correlation IDs and reconcile an uncertain response before retrying. |
| Workflow control | `src/uar/api/collaboration/workflow_execution.rs:20-40` | Definitions and workflow runs/start/inspect/decide/cancel/recover exist, but availability requires enabled workflow execution and current execution ownership. Capability discovery is required before presenting this as usable. |
| Knowledge-base administration | `src/uar/api/knowledge.rs:164-191`; mounted in `src/server.rs:2566-2579` | `/api/uar/knowledge-bases`: KB CRUD; document upload/list/read/delete; ingestion status/events/retry; search. The shorter `/api/knowledge` alias also exists. Use one canonical API prefix in the adapter. |
| Durable upload admission | `src/uar/api/knowledge.rs:414-487` | Multipart field `file` is accepted after owner/KB and durable-store checks. `202` means immutable bytes, document and job committed, not indexed or approved. Document ID is freshly generated, so ADT needs its own content/provenance deduplication and remote-document mapping. |
| Ingestion observation | `src/uar/api/knowledge.rs:542-635` | SSE sends initial durable status, observes private wakeups and rereads through authorization; emits explicit lag/reset/unavailability gaps. This is status reconciliation, not a claim of a complete replayable event log for every ingestion transition. |
| Run observation and checkpoint resume | `src/uar/api/routes.rs:41-67`, `:832-881`, `:1230-1265`; `src/uar/runtime/manager.rs:8554-8598` | Run streams accept `Last-Event-ID`/query cursor. Run history has bounded active buffering and restart-durable fallback when persistence supports it. Checkpoint resume explicitly rejects unsupported storage, uncertain predecessor effects, invalid metadata and closed executors. ADT should not equate an SSE reconnect with execution resume. |
| Existing inference integration | `src/llm/liter_driver.rs:1-15`, `:39-49`; `src/llm/orchestrator.rs:803-826`; `Cargo.toml:618` | UAR already uses liter-llm `DefaultClient`; the host-driver seam explicitly says UAR keeps the agent loop/tool governance/skills/events while the driver supplies model streaming. There is no demonstrated need for an additional liter-llm service deployment. |

## Security, scoping and durability boundaries

**UAR has real authenticated principal scoping, but it does not replace ADT profile ACLs.** `src/uar/security/claims.rs:151-172` maps verified request identity to a session owner key. `CredentialPrincipal` includes issuer kind, issuer, tenant and subject, with length-framed storage identity (`:187-241`). Collaboration gets owner identity from the verified context and requires `x-uar-workspace-id` (`src/uar/api/collaboration.rs:425-457`). ADT must resolve its tenant/profile authorization first, then select a server-owned binding to the UAR owner/workspace/team/KB. A caller-supplied profile or KB ID is not authorization.

**KBs are owner-scoped containers, not full author profiles.** `KnowledgeBase` has owner ID/name/config (`src/uar/domain/knowledge.rs:141-165`); `KnowledgeDocument` has owner ID/KB ID/file metadata/status/timestamps (`:347-364`). Chunks carry owner, KB, optional document and metadata (`:323-337`). These records do not themselves model human-original versus quoted/AI text, source channel/audience/time, approved use, consent revocation, held-out assignment, author acceptance or profile-version lineage. Store these in canonical ADT records, and project only eligible evidence. Bind each profile to its own KB; do not rely on a filename convention or generic metadata filter for isolation.

**Remote durability has an explicit prerequisite.** `src/uar/persistence/providers/surreal.rs:420-438` classifies a remote endpoint as `RemoteAttested` only when trusted supervisor attestation is present (`UAR_REMOTE_SURREAL_DURABILITY_ATTESTED=1`); otherwise it is `RemoteNotAttested`. `supports_durable_ingestion` returns the durable capability flag (`:962`), and upload rejects unavailable durable storage (`src/uar/api/knowledge.rs:421-424`). This assessment did not set the flag, inspect secret values or attest a deployment. The ADT configuration/status UI must report “configured but capability/compatibility unverified” until the authorized environment proves the prerequisite. An exact 3.3.0 URL/version is insufficient by itself.

**Deletion within UAR is narrower than deletion everywhere.** UAR document DELETE verifies owner and KB match (`src/uar/api/knowledge.rs:709-741`). The Surreal implementation deletes ingestion record, chunks and document in one transaction; whole-KB deletion also removes the KB (`src/uar/persistence/providers/ingestion_records/surreal.rs:191-210`). Publish uses matching ingestion state/owner/KB checks and transactions to prevent a stale worker publishing after revocation (`:145-173`). These are useful boundaries. They do not demonstrate deletion of an ADT profile's derived summaries, held-out evaluations, prior generated artifacts, Surreal-memory records or EdgeQuake graphs. ADT must own a tombstone/invalidation generation and per-adapter deletion receipts, hide revoked material immediately, and report remote cleanup as pending/failed until confirmed. Do not certify a global erasure from one `204` response.

## liter-llm is complementary, not a competing orchestration choice

Actual source, rather than the marketing feature list, establishes the distinction:

- `crates/liter-llm/src/lib.rs:1-7`, `:17-72`: provider-independent inference clients, embeddings, files, batches, responses, streaming, tenant primitives, cache/vector-store abstractions and guardrails.
- `crates/liter-llm-proxy/src/routes/mod.rs:120-141`: OpenAI-compatible chat/embeddings/models/images/audio/moderation/rerank/search/OCR/files/batches/responses routes.
- `crates/liter-llm-proxy/src/mcp/tools.rs` exposes inference/provider tools; these do not constitute UAR team task admission, host tool execution, durable collaboration or author-profile policy.

Provider tool-call output does not execute tools by itself. A standalone liter-llm option would require this project to supply an agent loop, tool admission, durable worker lifecycle, budgets, retries, checkpoints and team coordination currently available in UAR. That is additional scope with no requirement evidence. The supported first decision is UAR-only orchestration; allow its existing model layer to use the chosen provider without introducing a second orchestration mode.

## Bounded first vertical slice and gates

Proposed first useful slice: **create two isolated synthetic author profiles, ingest one explicitly authorized local evidence record per profile through the React admin/Axum host, inspect provenance and durable job state through HTTP MCP, retract one record, and observe profile-version/derived-projection invalidation without any cross-profile retrieval.** Canonical local evidence and the service job journal must work without UAR, Surreal-memory or EdgeQuake connectivity for inspection/admin operations. Agent-dependent extraction/generation should show unavailable/blocked, never fake success, when UAR is absent.

Implement an explicit `UarOrchestrator` boundary and configuration/status model with the verified API family and server-owned profile binding. Do not auto-install teams, create remote KBs, send private evidence, set remote attestation or execute agents during this phase without the separate deployment/source-transfer authorization already required by the parent task. The adapter's disabled/unconfigured path is a real deliverable; live orchestration certification is a later authorized acceptance gate, not a mock-only completion claim.

Acceptance for the local slice should exercise the real server and admin bundle with synthetic fixtures: tenant/profile isolation, exact byte/provenance preservation, dedupe keyed within the profile, consent/use restriction, deletion invalidation, durable job restart/replay and explicit backend-unavailable status. The later UAR gate must prove real installed-team binding, owner/workspace/KB separation, upload `202` followed by indexed/failed status, uncertain admission reconciliation, run replay/checkpoint behavior and deletion during in-flight ingestion against the exact supported remote SurrealDB 3.3.0 configuration. Parent should track local implementation, remote evidence and author acceptance separately.

## Deliverable and verification status

Changed file: this assessment only, `/tmp/adt-uar-assessment.md`.

Performed: filesystem source reads, bounded searches, Git revision reads and targeted dirty-file inspection. Source paths above exist and were read. No third-party API version was selected; these are the actual local application contracts, so no generic dependency-documentation claim substitutes for source evidence.

Not run: UAR or liter-llm builds/tests, provider requests, network API probes, remote database compatibility, credential capture, runtime capability discovery or any deployment changes. No claim of live UAR readiness is made. The paused UAR runtime remains untouched. No blocker to finishing this source assessment; live integration remains an explicit future authorization/evidence boundary.
