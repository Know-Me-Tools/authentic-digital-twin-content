# Design

## Context

See proposal.md and the three capability specs. The baseline is a portable skill with native team tooling and no Rust service. `docs/architecture/source-assessments/` records actual UAR, liter-llm, memory-server and rmcp APIs and their limitations. `docs/architecture/service-contract.md` fixes the initial wire/domain contract.

## Goals / Non-Goals

The first vertical slice makes scoped local evidence administration and durable work usable through React and HTTP MCP. External adapters are explicit optional capabilities, not startup side effects. Preserve standalone skill operation and filesystem substrate authority.

No deployment, credential acquisition, private source ingestion, remote migration, UAR modification, training, publication or automatic human approval. No unsupported claim that an accepted remote task completed, or that local tests establish shared-remote 3.3.0 compatibility.

## Decisions

1. **Three small crates plus admin:** adt-core for scoped durable application/domain behavior; adt-server for Axum/auth/MCP/static serving; adt-adapters for explicit configured external boundaries. This matches separable ownership. One workspace lock and integrator serialize Cargo/dependency mutations.
2. **Canonical filesystem:** atomic durable records under an explicit data root, isolated by verified tenant/profile and generated IDs. Graphs and UAR KBs are projections. UAR-only raw authority was considered but conflicts with current repository authority and lacks ADT consent/span/held-out semantics.
3. **UAR orchestration:** use the existing UAR/liter-llm boundary instead of building another agent runtime. Configured capabilities remain unverified until a real authorized environment proves availability and remote durability attestation.
4. **Service authentication:** explicit opaque-token digest→principal/scopes configuration provides a small local/gateway seam. No token in static assets/browser storage. This is not an OIDC provider; production identity deployment remains outside the local slice. Every profile/job/session/replay access uses current principal authority.
5. **HTTP MCP:** official rmcp 3.7.0 candidate with Streamable HTTP, persistent session/event traits, explicit origin/host policy and a tested revision allowlist. No stdio or legacy SSE endpoint. Modern stateless protocol metadata and legacy initialized sessions require separate acceptance scenarios. SSE frames inside Streamable HTTP are allowed.
6. **Content-free replay:** MCP tools return evidence metadata only; no request body or raw text persistence in transport/job logs. REST authenticated source inspection is no-store. This avoids stale transport copies after deletion. Future source-text MCP tools require a new revocation design.
7. **Reviewed spans:** original-word eligibility uses confirmed, content-hash-anchored, nonoverlapping UTF-8 span reviews stamped with authenticated reviewer/time. Unreviewed/held-out/AI/quoted spans count zero. This records review assertions and never certifies authorship or voice acceptance.
8. **Version fences:** job publication atomically compares input corpus version against current state. Deletion removes canonical payload, retains non-content tombstone and invalidates derived work. Repeated operations are idempotent; uncertain remote effects require reconciliation.
9. **Remote memory:** explicit remote-only 3.3.0 config, no auto migration or silent embedded substitution. Existing memory entity APIs require dedicated trusted profile mapping; retained history means delete is not purge. Optional EdgeQuake internal MCP submit/poll/delete mapping must report admission separately from completion.

## Risks / Trade-offs

- Local filesystem coordination supports one service writer; multi-process/multi-node deployment is not certified. Acquire an exclusive data-root lock or reject a second writer rather than claim distributed transactions.
- A token-digest principal registry is suitable for a bounded local acceptance slice, not a full identity lifecycle. Document rotation/revocation and fail closed; broader identity integration needs an explicit deployment contract.
- Remote libraries and SDK pins do not prove server compatibility. Preserve a NOT RUN external gate and never trigger automatic shared DB migrations to satisfy it.
- Durable job inspection can survive restart without transparently resuming arbitrary external side effects. Mark interrupted external attempts uncertain/blocked; do not repeat them blindly.
- Deletion must include local derived and transport retention. Source-free replay and version fences are required acceptance cases, not optional hardening.

## Migration Plan

Create a new explicit data root and synthetic profiles; never auto-import the bundled Travis substrate or the copied private source archive. Existing Markdown skill remains independently usable. Keep code on the isolated local branch. No runtime service installation or deployment is performed. Rollback is stopping the local service and retaining its explicit data directory; do not delete user evidence or mutate remote storage.

## External evidence gates

Exact shared remote SurrealDB 3.3.0/current memory-server compatibility, installed UAR team/KB binding, optional EdgeQuake runtime semantics and Windows execution remain NOT RUN. These do not become passed through configuration validation or mocks. A later authorized synthetic remote test must prove isolation, restart, idempotency and agreed purge semantics before production claims.
