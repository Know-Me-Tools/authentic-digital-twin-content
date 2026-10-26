# Assessment — multi-profile service

The repository has a portable Markdown skill, team definitions, Node/TypeScript tooling and 18 passing baseline integration checks. It has no Cargo service or admin application. Baseline commit: 9b1c86d1381aa57f86e4765bbebdba9f8b38ce89. Work is isolated on codex/adt-multi-profile-service at /tmp/adt-multi-profile-service. The original project and its private imported evidence remain untouched.

The canonical KBD runtime is authoritative. The new phase was created and activated through typed commands; the old phase-3b author verdict remains blocked. OpenSpec 1.15.0 refresh verified registry freshness and changed no authored paths. There are no existing capability specs. The implementation phase requires an adopted finite contract, scenario-to-task coverage, task begin/end transitions, independent plan vetting and a completed-phase production-path verification packet.

## Observed gaps

- Current skill examples use Travis-specific defaults and mix voice preference with authorship. The copied corrected audit requires distinct original, quoted, AI and derived layers, explicit permissions and held-out evaluation. These are requirements, not authentic examples to redistribute.
- The team tooling guide prefers stdio and embedded storage; the owner's current request explicitly overrides those defaults with HTTP-only MCP and configurable remote SurrealDB exactly 3.3.0.
- UAR code has owner/workspace team dispatch, cancellation/recovery and knowledge-base jobs. It already embeds liter-llm as inference. Its KB identity is not the missing ADT tenant/profile/consent contract. Remote durable operations require a supervisor attestation; configuration alone cannot establish durability.
- surreal-memory-server pins 3.3.0 but defaults to embedded/root and initializes schema during connection. Its delete path retains content in history. These semantics do not establish cross-profile authorization or erasure.
- rmcp 3.7.0 exposes persistent session/event store extension points. In-memory defaults do not satisfy restart recovery. Domain jobs and evidence versions must be independent of MCP wire sessions.

## Evidence and limits

Relevant imported source: original project's docs/research/2026-10-26-authentic-digital-twin/documents/current/Authentic-Digital-Twin-Audit-and-Improvement-Proposal-2026-10-26.md and detailed audit. Their older hold language is superseded only by the current implementation request, not by publication or private-ingestion authorization. Detailed source API assessments will accompany the architecture decision; no remote services or databases were contacted.

The uncomfortable failure is a UI that says evidence was deleted while a model, graph, history table or queued job still uses it. Local authoritative revocation must immediately deny reads/generation; downstream purge remains observable and cannot be reported complete on admission alone.

## Baseline

node --test tests/portability/hooks.test.mjs tests/portability/line-endings.test.mjs tests/team-bundle/installer.test.mjs: 18 passed, 0 failed. Initial source-output check could not find the isolated TypeScript dependency; pinned npm ci --ignore-scripts completed, and source-output checks are being repeated. No baseline Cargo command applies because Cargo.toml does not yet exist.
