# Multi-profile service: local implementation decision

Decision date: 2026-10-26. Change: `multi-profile-service`. This decision follows the owner's request for KBD planning and team implementation. The accepted first slice and exact acceptance scenarios are in the [phase plan](../../.kbd-orchestrator/phases/multi-profile-service/plan.md) and [service contract](service-contract.md). Implementation and verification receipts determine which capabilities are delivered.

> **Status, 2026-12-22.** The first slice is merged. Later phases added the remote
> execution clients, the article workflow and optional composition, all tested against
> synthetic peers only. The live gates named below remain open. See
> [status and expected improvements](../roadmap.md). The text below is the original
> decision.

## Runtime boundaries

Use one Axum application for authenticated REST, Streamable HTTP MCP and the React 19 admin. The MCP transport has no stdio entry point. All application mutations pass through `adt-core`; the transport and browser do not implement a separate evidence policy. An explicit local filesystem data root is canonical. A process lock protects its single writer. Each operation uses a verified tenant and profile grant.

Use UAR as the orchestration boundary. Its source already integrates liter-llm for inference, so a separate liter-llm orchestration mode would duplicate responsibilities. UAR knowledge bases are per-profile projections, not the authority for consent, source attribution or removal. Read the [UAR source assessment](source-assessments/uar.md) for the APIs and gaps actually observed. No paused UAR code or deployment is changed.

Surreal-memory and optional EdgeQuake are projections behind explicit server-owned bindings. SurrealDB must be a stable 4.x release, 4.0.1 or later (changed from exactly 3.3.0 on 2026-12-23), and isolated by namespace/database/profile policy. A configured URL is not compatibility evidence. Existing memory history retains deleted text; a source deletion cannot claim complete downstream erasure without a proven purge receipt. See the [storage assessment](source-assessments/storage.md). Configuration validation never loads a credential value, migrates a database or performs a network call.

## First slice and later gates

The first slice administers profiles, permissioned evidence, reviewed attribution spans and durable local eligibility rebuilds. A rebuild inventories eligible evidence; it does not produce a semantic graph or certify an author's voice. Source acquisition from accounts, real agent extraction/generation, remote projections and downstream erasure require subsequent adapter implementation and authorized live evidence. Their availability must stay explicit in the API and UI.

Opaque bearer-token digests map to service principals for this local slice. This is a gateway integration mechanism, not a production identity provider. Tokens entered in the browser remain in memory. MCP tool output and transport replay exclude source text; authorized REST inspection reads current evidence with no-store caching. Revoked source text must not survive in transport persistence.

Held-out evidence cannot contribute to training eligibility. Only explicitly reviewed human-original UTF-8 spans with authorized `voice_analysis` use count. A reviewer assertion is evidence of a review, not independent proof of human authorship. No bundled reference author becomes a default profile.

## Dependency and platform evidence

The new Cargo workspace uses exact direct dependency pins and a generated lockfile. This does not change `versions.toml`, the skill standard or plugin release version. Toolchain observed locally: Rust/Cargo 1.99.1 and Node 26.5.0. Rust minimum is 1.89 for standard filesystem locking; Node tooling minimum remains 22 and TypeScript remains 7.0.2.

The transport API was checked against [rmcp 3.7.0](https://docs.rs/rmcp/3.7.0/rmcp/) and [Axum 0.8.9](https://docs.rs/axum/0.8.9/axum/). Workspace inheritance follows the [Cargo manifest reference](https://doc.rust-lang.org/cargo/reference/workspaces.html). Direct dependency versions were checked against published package documentation and cached crates.io package manifests; version existence is not a security audit. The [MCP assessment](source-assessments/mcp.md) distinguishes the current protocol from legacy initialization.

The uncomfortable risk is a useful local interface implying that remote retrieval, deletion or voice quality has been verified. SurrealDB 4.x, deployed UAR, EdgeQuake, Windows and Linux execution remain NOT RUN until receipts say otherwise. No inference or remote database operation is authorized by this decision.
