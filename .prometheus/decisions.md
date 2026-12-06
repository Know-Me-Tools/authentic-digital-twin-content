# decisions

Append-only. Dated entries. Mark superseded entries; do not delete them.

## 2026-10-26
- Initialized by prometheus-context-bootstrap.

## 2026-10-26 — Shared repository context

- Use the default bootstrap layout with the mixed profile: AGENTS.md is canonical
  and CLAUDE.md is a relative symlink. Seven configured clients may use different
  models; no fleet measurement supports omitting the execution scaffold.
- Keep domain and future tooling procedures in `docs/agent-*-workflows.md`, routed
  explicitly from AGENTS.md so non-Claude clients receive the same guidance.
- Filesystem substrates are canonical; optional graph memory is a projection.
  This specializes the bootstrap's generic memory-primary statement.
- Prepare Rust guidance without creating Cargo packages. Future CLI and MCP
  adapters share domain logic and explicit write services alongside the skill.
- Preserve existing KBD review obligations and OpenSpec integration files. This
  context setup does not resolve the historical author-review blocker.
- The invoked bootstrap installed its portable UI catalog into both development
  skill directories. Keep its routing conditional on rendered UI/HTML work; it is
  not part of the distributable content skill under `skills/`.

## 2026-10-26 — Portable specialist team

- Supersedes the shared-context symlink decision above: CLAUDE.md is an ordinary
  file importing AGENTS.md, so installation does not require Windows symlink rights.
- Supersedes shell-based bootstrap hooks: maintain TypeScript 7 runtime sources,
  ship Node.js 22+ .mjs entrypoints, and use direct argument arrays without a shell.
  Small compiler launchers and tests may remain .mjs. Do not rerun the original
  shell bootstrap over these portable replacements.
- Maintain twelve role definitions and six native exports, with Zed instruction
  routing. Roles declare ownership, handoffs and skill bindings; clients retain
  their own permissions, models and concurrency. No unverified model ID is pinned.
- Bundle original project companions and licensed vendor skills inside the content
  skill, including a standalone installer. An installed copy must remain capable
  of installing the same bundle into another project without global dependencies.
- Keep source hash checks strict. Protect distributed text with scoped LF Git
  attributes so Windows autocrlf does not corrupt integrity or repeat-install checks.
- MCP revision and transport support is a future implementation/test contract.
  Current rmcp alone is not evidence of support for historical HTTP+SSE clients.
  Keep raw evidence canonical, with authorized graph/vector projections and receipts.

## 2026-10-26 — Canonical KBD cutover

- Supersedes treating the old waypoint as independently authoritative. The registered
  runtime owns state; JSON waypoint, position and phase progress are derived views.
  Runtime storage resolves through .prometheus/project.json and canonical status.
- Use the current 1.13.1 pack writer contracts with typed runtime mutations. No
  legacy/shadow writers or legacy-read-only phases. Component/schema versions are
  independent; do not stamp every artifact with the pack version.
- Historical unchecked task boxes do not reopen changes whose phase ledgers record
  implementation complete. Preserve exact task snapshots/provenance and the existing
  Change Q author-review blocker; no human acceptance can be inferred by migration.

## 2026-10-26 — Multi-profile local boundary

- Use UAR orchestration with its existing liter-llm inference layer based on actual source inspection. ADT retains canonical consent/provenance and profile authorization; remote knowledge bases are scoped projections. Configuration validation is not connection evidence.

## 2026-10-26 — Adapter execution and installed-service reuse

UAR remains the only orchestrator with liter-llm behind it. Exact release source 774469746fee4de99be41dc1cd231857067e4487 confirms the used UAR 1.3.0 contracts, but does not certify the currently running 1.0.0 service. Remote execution defaults off. Concrete clients use host grants and synthetic peers for this acceptance phase. Launch discovery reads narrow identity fields only; full plist arguments can contain secrets. The native route cannot produce health/compatibility/authorization receipts, so explicit verified configuration remains required for use. No launch agent is installed or changed.

## 2026-10-26 — Adapter execution boundary

Use explicit UAR orchestration with liter-llm behind it; native discovery inventories existing services but does not auto-activate unverified bindings. Exact release source inspection is not live compatibility.

## 2026-10-26 — Local article workflow continuation

User needs the twin for articles while live UAR qualification remains pending. Add a bounded canonical prepare/import/evaluate/export path and portable article packet rather than claim runtime generation. Explicit source selection/context fit is inspectable; no semantic retrieval claim. Holdout metrics expose no excerpts, and human voice approval remains pending. Existing profile/consent/version/deletion rules remain authoritative. Plan and adoption live under article-workflow; native specialists implement disjoint files with one integration owner.

## 2026-10-26 — Article workflow boundary

Article generation remains in an explicitly authorized writing context. Service stores attributable packets, imported drafts and separate descriptive evaluation. It never exposes held-out excerpts in article outputs or equates operator-entered artifact status with independent execution.

## 2026-10-27 — Bounded article composition

The operator explicitly authorized the article-composition phase and its local
implementation after the initial lifecycle denial. Add an optional stateless
composition call to the existing article workflow, disabled by default and bound
to one principal/profile and qualified destination. This is a composition adapter,
not another agent orchestrator: UAR team execution remains separate. Existing
shared agents have unqualified tool/KB/memory access for this selected-evidence
use case and are not changed or silently reused. Endpoint compatibility and live
private transmission remain separate gates.

Only the selected original excerpts and brief enter the outbound request. Host
code executes no model tools, retrieval or generated artifact commands. Durable
metadata-only attempt history survives payload invalidation to preserve unknown
outcome receipts; all private derived content still clears on corpus mutation.
Preview hashes and version checks bind the user's action to the reviewed request,
while a returned model's text cannot certify human authorship or artifact success.
