# Tasks

Assignments and scenario coverage: `.kbd-orchestrator/phases/multi-profile-service/plan.md`, scoped by phase/change/backend ordinal. Implement tests with each owner; execute them only at the completed production boundary under repository policy.

## 1. Contracts

- [x] 1.1 Freeze reviewed service and evidence contracts, source-backed architecture and adopted acceptance scenarios; verify OpenSpec validation and KBD readiness.

## 2. Parallel implementation

- [x] 2.1 Implement durable scoped profile/evidence/jobs with reviewed spans, revocation and version fences, plus synthetic integration cases and API documentation; verify through ADT-01 to ADT-04 and ADT-08 at the boundary.
- [x] 2.2 Implement Axum REST and HTTP-only MCP with authenticated persistent session/event recovery and metadata-only replay, plus protocol integration tests and revision matrix; verify ADT-01, ADT-04 and ADT-05 at the boundary.
- [x] 2.3 Implement React 19 administration and its browser acceptance scenarios, accessibility states and surface brief; verify the real server flow in ADT-06 at the boundary.
- [x] 2.4 Implement explicit optional UAR/remote-memory/EdgeQuake adapter contracts, configuration validation and capability receipts with tests/docs; verify local ADT-07 and preserve remote compatibility as NOT RUN.
- [x] 2.5 Update portable multi-profile onboarding, authorized source/team handoffs, span eligibility and held-out evaluation guidance with synthetic worked scenarios; verify ADT-08 and distributable source consistency at the boundary.

## 3. Integration and acceptance

- [x] 3.1 Integrate manifests, shared contracts, static admin assets, configuration examples and a portable acceptance entrypoint; verify all planned production files form one usable service before boundary execution.
- [x] 3.2 Run the consolidated production-path acceptance and independent security/evaluation/UI review; record observed results, bounded corrections, remaining external gates and KBD reflection.

## Workflow follow-up

- Do not push, publish, merge, create a PR or deploy. Local delivery stays on the isolated branch.
- Keep exact shared-remote SurrealDB 3.3.0/current memory-server, UAR installed-binding and optional EdgeQuake runtime evidence NOT RUN until separately authorized.
- Preserve historical author verdict blockers and do not certify human voice acceptance.
