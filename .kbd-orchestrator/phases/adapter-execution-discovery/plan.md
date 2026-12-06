# Plan: executable adapters and existing-service discovery

Phase: adapter-execution-discovery. Base: local commit c0e20d59c5b53196afb6adb0096ea1d75dbd3a01. One OpenSpec change, seven task boundaries. User authorized continued implementation and explicitly requires reuse of existing launch agents. A separate runtime owner handles shared UAR1.3.0 setup; this task never installs, starts, stops, restarts or reconfigures services.

## Deliverable and uncomfortable limits

Implement actual outbound HTTP execution through the authenticated ADT host, with durable scoped admission/correlation/reconciliation and generated-result handling. Exercise the production Axum/MCP/core/client paths against synthetic local HTTP contract peers. This is implemented-client evidence, not deployed UAR/SurrealDB compatibility or model-quality evidence.

UAR is the only orchestrator; its liter-llm layer supplies inference. Inspected source reports1.1.1; requested live runtime is1.3.0. Check runtime identity/version/capabilities explicitly, and report live1.3.0 compatibility NOT RUN. Team execution has no implicit KB selection: retrieve eligible mapped KB excerpts explicitly and place them in task input. Team artifacts retain content and lack complete purge; require explicit destination-retention consent for generation, never promise global erasure.

Memory projection uses entity/relations APIs and scoped neighborhoods, not raw add_memory/v2 payloads that retain history. A direct read-only database version probe must observe exactly3.3.0; separate gateway isolation mapping remains an operator prerequisite. Remote startup migrations are forbidden. EdgeQuake remains optional and disabled; current lack of a validated executable transport contract must remain visible.

## Seven task boundaries and dependencies

1. Freeze API/source contracts, host ownership, finite acceptance and KBD adoption. Integrator owns workspace manifests, shared interface contract, planning and commits. Dependencies: actual source assessment and plan critic.
2. Implement bounded outbound HTTP and UAR KB upload/status/search/delete plus team create/admit/poll/cancel/result decoding. UAR engineer owns crates/adt-adapters/src/http.rs and uar.rs, with adapter tests. Dependson1.
3. Implement remote memory entity projection, exact-version probe, reconciliation/neighborhood/delete without migration. Memory engineer owns crates/adt-adapters/src/memory.rs and its tests/docs. Dependson1 and shared outbound interface from2.
4. Implement durable host-owned external-operation records, approved span projection, source mappings, exact command bodies, version/consent fences, uncertainty and deletion invalidation. Core engineer owns crates/adt-core/**. Dependson1.
5. Integrate the concrete clients with authenticated REST and metadata-only MCP operation entrypoints, durable polling/reconciliation and safe result retrieval; own end-to-end synthetic HTTP-peer acceptance. Server engineer owns crates/adt-server/** and tests/service adapter scenario. Dependson2–4; may scaffold against frozen interfaces.
6. Implement safe existing launch-agent discovery and an admin discovery surface. Discovery engineer owns scripts/service-discovery/**, discovery tests and apps/admin discovery UI. Server integrator supplies discovery endpoint. Dependson1; never inspect secret values or execute detected service binaries. Run capabilities/health only under explicit probe authorization, otherwise unknown.
7. Integrate examples/docs; one completed-production boundary of Cargo/real HTTP-MCP/browser/discovery checks, independent security and acceptance reviews, bounded corrections, KBD verification/reflection, local commit and target-project delivery index. Dependson2–6. Reviewers dormant until implementation complete.

## Host contract

Remote execution is disabled by default, independent of adapter configuration and discovery. Only server-owned tenant/profile bindings and explicit per-profile execution grants can admit calls; client JSON cannot select endpoints, credentials, tenant, team, KB, namespace/database or arbitrary remote IDs. Host loads credential references only when execution is explicitly enabled; acceptance supplies synthetic in-memory values or test-process variables, never reads real credentials. Production requires HTTPS; an explicit synthetic-loopback mode permits only numeric loopback addresses and synthetic peers. Redirects and environment proxies are disabled; request/response sizes and deadlines are bounded at the outbound trust boundary. No automatic retries of uncertain writes.

Canonical Store retains external-operation state, immutable command IDs/bodies, stage, selected source IDs/version, remote correlations and sanitized events. Original canonical evidence remains exact. Remote projection consists only of permitted reviewed human-original training spans, excluding any held-out duplicate hash. Record original and projected hashes/offsets separately. Require remote_projection permission; UAR ingestion and memory embedding also require remote_embedding, and generation requires generation plus remote_retention. Configuration alone never grants consent.

Persist admission intent before every side effect. After crash, a known remote mapping may be polled; a possibly admitted uncorrelated upload stays uncertain and is never blindly posted again. UAR task-create/admit replay retains exact command IDs, revisions and body; conflicts need explicit reconciliation. A shared team/KB across profiles is rejected. Every result is checked against bound owner/workspace/team/task/attempt and current source/corpus version. Unsupported status never becomes completed.

Revoke locally immediately, remove generated/source-bearing local artifacts, invalidate stale results, and retain metadata-only cleanup correlations. Mapped KB/entity deletes and cancellation are explicit cleanup operations that remain permitted after upload consent withdrawal. Report per-target confirmed deletion/cancellation separately from unpurgeable team history. Transport replay and job events never contain source, prompt, upstream error bodies or generated text. Only authenticated no-store REST returns a current generated result, labeled AI-generated with unknown model/provider unless actually observed.

Source-bearing immutable request bodies exist only in the canonical private snapshot while their captured source/corpus version remains current. Any source revocation/version invalidation atomically removes those bodies, cached retrieved context, user instruction and generated output from affected operations; retain only command/payload digests, IDs, source hashes and cleanup correlations. Persistence keeps no previous snapshot or source-bearing event log. After invalidation, command replay is prohibited even if an upstream idempotency key exists; only metadata-only poll/cancel/delete reconciliation is allowed. AX-03/05 must scan canonical state and transport artifacts after revocation and restart for distinctive source/instruction/output strings and prove no write replay.

Proposed REST paths are new ADT API, not claimed upstream APIs: POST /api/profiles/{profile}/external-operations; GET list/detail/events; POST /{operation}/reconcile; DELETE /{operation} for cancellation/cleanup intent; GET /{operation}/result for current source-bearing output. MCP mirrors admission/metadata/status/reconciliation only. Existing local administration and legacy snapshots remain compatible.

## Discovery contract

Explicit operator configuration overrides detection. Otherwise inventory relevant user/system launch-agent plist candidates; retain only allowlisted label, executable path, nonsecret endpoint flags, running PID/status and provenance. Parse environment field names only; do not expose values. Do not execute service binaries, load credentials, modify plists or run launchctl load/unload/bootstrap/kickstart. Reading label state is allowed. Unsupported platforms return manual configuration guidance; do not require macOS tools for ordinary service operation.

Keep found/running/healthy/compatible/authorized separate. A PID is not health; package source is not runtime version. A configured/stale endpoint or port conflict is not a selected compatible instance. Multiple candidates are ambiguous; do not arbitrarily choose. An unambiguous compatible candidate can be proposed for reuse, but execution still requires matching tenant/profile bindings and authorization. Defaults never create duplicate services. Discovery API is authenticated and redacted; bounded operator-triggered probes use the same trusted endpoint policy and send no private evidence or real credentials during this task.

## Finite acceptance (production boundary)

AX-01: real host + UAR HTTP peer uploads approved bytes; pending/indexed mapping persists across restart. Lost response makes uncertain with exactly one POST.
AX-02: real host generation explicitly searches scoped KB, rejects unknown/revoked/held-out mappings, creates/admit with exact revisions and approved reservation, and returns only mapped confirmed schema-valid AI output through no-store REST. MCP replay is metadata-only.
AX-03: two profiles cannot share team/KB/memory bindings, cross-scope calls make zero outbound requests; revoked/stale generation cannot publish and cleanup status stays narrower than global erasure.
AX-04: real host + memory HTTP/DB-version peers observes exactly3.3.0, creates/reconciles entities and reads scoped neighborhood; wrong version, unexpected identity and forbidden endpoints cause no writes.
AX-05: restart and uncertain outcomes retain immutable command bodies/correlation; no automatic write retry; response/error bodies are bounded and redacted.
AX-06: real discovery entrypoint with synthetic plist/launch-state fixtures proves explicit override, compatible-single-candidate reuse proposal, ambiguity/port-conflict/stale/unsupported states, and zero secret output/service mutation.
AX-07: React/admin shows actual discovery state and manual configuration gaps without claiming connected/authorized from found/PID; prior create/evidence/rebuild/delete browser flow remains functional.
AX-08: all integrations disabled preserves prior local behavior; exact current-version/API/consent prerequisites are documented; remote live verification and Windows/Linux stay NOT RUN.

## Verification and limits

Single integrator serializes Cargo and dependency mutation. Finish coherent production edits, then run cargo test --workspace; cargo fmt --all -- --check; cargo clippy --workspace --all-targets -- -D warnings; npm --prefix apps/admin run build; node --test tests/service/*.test.mjs and new discovery tests; relevant portable compiler/bundle checks; git diff --check and staged secret scan. Only rerun affected gates after bounded corrections. Independent native artifact-only reviewers verify security/acceptance at boundary; do not retry the denied external reflection service.

No live credentials/network database operations/private evidence uploads/provider spending/remote schema changes/deployment/push/PR/merge. Runtime setup remains a separate owner. Historical missing-start defect is preserved; this phase has actual canonical before receipts and in-progress status. Local commit after acceptance and copy versioned user-facing docs/manifest into the original project's excluded research area.


## Implementation reconciliation (2026-10-26)

The exact UAR 1.3.0 source object became available during execution; sources/uar-1.3-source-confirmation.md supersedes the earlier source-only gap. Live compatibility remains NOT RUN. REST uses the existing /api/v1/profiles prefix, separate explicit POST execute/reconcile/cleanup operations, and no mutation on admission or restart. Native discovery does not read full ProgramArguments or EnvironmentVariables: these can contain secrets. It extracts only Label and Program/ProgramArguments.0; endpoints require explicit configuration or a separately verified observation. The pure resolver supports fresh scoped verification receipts, but the native route returns inventory only and cannot attest or automatically authorize reuse. These details preserve the adopted side-effect and permission boundaries.
