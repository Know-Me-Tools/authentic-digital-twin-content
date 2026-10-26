# PLAN: multi-profile-service

Project: authentic-digital-twin-content. Date: 2026-10-26. OpenSpec: YES. One coherent implementation change: `multi-profile-service`. This is a local first vertical slice, not production deployment certification.

## Outcome and architecture

An administrator can create multiple synthetic author profiles, record explicit consent and provenance for evidence, inspect a profile independently, request a rebuild, observe durable job events across restart, remove evidence, and verify that stale derived work is excluded. The same application operations are available through authenticated Streamable HTTP MCP and a React 19 admin application served by Axum. No stdio endpoint or implicit reference-author profile exists.

Filesystem records remain canonical under the repository's current architecture decision. Remote memory/graphs and UAR knowledge bases are scoped projections with explicit destination permissions; no automatic remote upload. Prefer UAR orchestration with its existing liter-llm inference layer. Do not introduce a second competing orchestrator or modify UAR authentication. Runtime availability/remote durability is checked and reported, not inferred from the source inventory.

Implement bounded adapter contracts/configuration and capability checks for UAR, remote-only SurrealDB 3.3.0/surreal-memory and optional EdgeQuake. Core onboarding and administration work with adapters disabled. Live shared DB compatibility and external side effects remain NOT RUN until separately authorized. That external evidence gate must stay visible; local fixture tests do not certify 3.3.0 deployment compatibility.

## Ordered tasks and ownership

All tasks belong to phase `multi-profile-service`, change `multi-profile-service`; IDs below are intended backend ordinals and must be reconciled with kbd-apply list before registration.

1. Freeze service/evidence/API and completion contracts, source-backed architecture and synthetic acceptance scenarios. Integrator owns root manifests, shared contracts and planning state.
2. Implement profile/evidence/version/permission operations, durable filesystem jobs/event cursors, idempotency and revocation/invalidation. Ingestion engineer owns `crates/adt-core/**` and domain integration cases; no transport policy duplication.
3. Implement Axum REST and official rmcp Streamable HTTP, service authentication/profile authorization, persistent session/events and static admin serving. MCP engineer owns `crates/adt-server/**`, `tests/service/**`, `docs/mcp/**`; depends on frozen contract, integrates task 2.
4. Implement React 19 profile/evidence/jobs administration with explicit consent/provenance, empty/error/loading states and keyboard access. UI implementer owns `apps/admin/**`; depends on frozen API and integrates task 3.
5. Implement remote projection/orchestration configuration and source-backed adapters with explicit disabled/unavailable/not-verified states, remote-only 3.3.0 checking, deletion/outbox receipts and optional EdgeQuake. Storage engineer owns `crates/adt-adapters/**`, `docs/storage/**`; depends on task 1 contract. No live remote test or credential loading.
6. Update standalone skill onboarding/multi-profile selection and provenance rules using synthetic examples; document authorized connector/team handoffs and held-out voice evaluations. Skill maintainer owns package SKILL.md, relevant references/templates and `docs/agent-content-workflows.md`; preserve historical author files and standards. Depends on task 1; claims match implemented service at integration.
7. Integrate all production paths, documentation and portable build assets. Single integrator owns shared manifests/locks/config examples, consolidated boundary packet and source consistency. No simultaneous Cargo commands or dependency mutation.
8. Execute consolidated production-path acceptance; independent security/evaluation/UI review; one batched correction/confirmation cycle; KBD reflection and exact local delivery report. Reviewers remain dormant until task 7 is complete. Failed required scenarios stay failed/blocked; remote/Windows tests not run stay explicit.

Round 1: task 1. Round 2: tasks 2, 3, 4, 5, 6 on disjoint paths with frozen contracts. Round 3: task 7. Round 4: task 8. Only the integrator runs Cargo/dependency installs and writes canonical KBD state. Agents inherit the authorized current model. No external issues, PRs, push, merge or deployment. Local issue identity is the OpenSpec change plus task ordinal; no external tracker ID has been invented.

## Task model assignments

Each task key is `multi-profile-service / multi-profile-service / <ordinal>`. Provider/model: inherited current OpenAI Codex model for builders; fresh-context native Codex reviewer for independent review. Exact runtime model identifier/reasoning setting is not exposed and remains UNKNOWN; no provider override or inferred catalog availability. The verified worker route is this session's native collaboration API. Configured team difficulty tiers are guidance, not concrete model IDs. Billing remains the existing session; no new model endpoint or gateway credential is configured.

| Task ID | Requirements | Agent/route | Ownership and handoff | Verification / prerequisite |
|---|---|---|---|---|
| 1 | Architecture, privacy, API contracts | Integrator + source-assessment roles; native inherited | Planning, shared contract; artifact digest handoff | Source paths/commits; plan review before execution |
| 2 | Durable evidence and isolation | ingestion-engineer; native inherited | adt-core; typed API and file list | Task 1; synthetic production scenarios |
| 3 | MCP protocol, HTTP auth, persistence | mcp-server-engineer; native inherited | adt-server; revision matrix and entrypoint | Task 1; task 2 API; official current SDK docs |
| 4 | Accessible React 19 operations | UI implementation role with project UI skills; native inherited | apps/admin; API consumer and surface brief | Task 1 API; task 3 integration |
| 5 | Scoped remote adapters/deletion | surrealdb-engineer; native inherited | adt-adapters; capability/error receipts | Task 1; exact remote version gate remains NOT RUN |
| 6 | Portable multi-author onboarding | skill-maintainer; native inherited | package skill/reference/template changes | Task 1; no private corpus fixtures |
| 7 | Dependency/build integration | Integrator; native current | root manifests/locks, docs, boundary | Tasks 2–6; serialized Cargo |
| 8 | Independent acceptance/security/UI | Fresh-context native reviewers; same model family possible | Findings only, no competing implementation | Complete production artifact; cross-model distinction unverified |

## Finite acceptance scenarios

- ADT-01: authenticated profile create/list and two-profile/tenant isolation through real HTTP; unauthorized credentials and mismatched scope fail without leakage.
- ADT-02: evidence add/list with original bytes hash, source identity, authorship, channel/audience/time, explicit permissions, dedupe and held-out split; malformed or unauthorized evidence leaves no partial record.
- ADT-03: durable job/event progress and profile/evidence state survive process restart; stale queued work cannot publish results after evidence revocation/version changes.
- ADT-04: evidence deletion immediately excludes source and dependent artifacts; repeated deletion is idempotent; downstream purge status remains pending/failed until actual receipts. MCP tools and durable transport replay contain metadata only: after add/list/delete/restart/replay, distinctive source text must be absent from replay responses and transport persistence files.
- ADT-05: official MCP client performs initialize/discovery and mutation/query through supported Streamable HTTP revisions; no stdio; authorization binds sessions/event replay and calls to the principal/profile.
- ADT-06: browser administrator completes profile/evidence/rebuild/delete flow against real Axum; empty/error/loading/keyboard states; no secret persisted in browser storage.
- ADT-07: disabled optional adapters leave core usable; invalid/embedded Surreal configuration rejects; configured but unverified remote target does not claim connected or compatible. Exact shared-remote 3.3.0 test is an external gate, NOT RUN without authorization.
- ADT-08: synthetic author onboarding selects its own substrate, counts only confirmed reviewed human-original UTF-8 spans with valid nonoverlapping boundaries and permitted voice_analysis use, preserves quotes/AI/derived labels and held-out evidence, and never inherits Travis identity or certifies human acceptance. Unreviewed and held-out records count zero. A mixed human/quoted/AI fixture proves only the reviewed original spans are counted.

## Plan review corrections

Independent fresh-context review identified source retention in MCP replay and missing reviewed-span counting semantics. The service contract now limits MCP outputs/replay to metadata and defines confirmed content-hash-anchored byte spans with authenticated reviewer stamps. ADT-04 and ADT-08 exercise those boundaries. This is native-context isolation; distinct-model review is not claimed.

## Evidence, budgets and completion boundary

Freeze `.kbd-orchestrator/phases/multi-profile-service/adopted-contract.json` with source hashes and scenario/task map before production edits. Bind its SHA-256 through the canonical adoption writer and identity-bound plan handoff. Changes to API, fixtures, relevant source, dependencies or contract invalidate affected receipts. Never overwrite prior evidence.

Budget: 240 minutes implementation/verification, 400 tool calls, 2 batched repair attempts, 3 no-progress iterations; token budget UNKNOWN, use time/tool/no-progress limits. Exhaustion checkpoints BLOCKED, never silently drops an adopted scenario. A single post-implementation boundary packet will run real HTTP/MCP/browser integration, Cargo fmt/clippy, portable checks and skill consistency. Commands are frozen in the adopted contract after concrete test paths are selected. External remote DB and Windows execution remain NOT RUN, separate from local correctness.

The uncomfortable outcome is a passing local demo that hides unverified remote erasure or deployment compatibility. Delivery must separate implemented behavior, observed local acceptance, external evidence gaps and pending human voice verdicts.

## Implementation estimate revision

2026-10-26: initial two-repair estimate proved insufficient for observed compiler, SDK lifecycle and browser accessibility failures. Integrator raises the bounded repair allowance to eight, with all consumed attempts retained. Time (240 minutes), tool calls (400), no-progress ceiling (3), two independent-review rounds, adopted scenarios and remote restrictions are unchanged. This is an implementation-estimate revision under the existing authorization, not new scope or a weaker acceptance gate. The earlier contract is preserved in history/adopted-contract-v1.json.
