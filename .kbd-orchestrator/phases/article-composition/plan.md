# Plan: bounded selected-evidence article composition

Status: plan prepared under the explicit post-denial human authorization; contract adoption and readiness are recorded separately. Proposed phase/change: article-composition. Base: dad77da6613959112997968c0959027f1b8c5940. One vertical slice, five tasks. Estimated complexity M; finite budget 120 minutes, two consolidated repair rounds, no more than three consecutive no-progress actions.

## User value and scope

An authorized operator selects a profile's existing prepared article, previews the exact composition request and configured destination, explicitly starts one bounded composition attempt, then receives a current AI-generated draft in the existing evaluation/export path. Default operation remains local preparation/import with composition disabled. No source collection, shared UAR changes, provider activation, deployment or live private inference belongs to this phase.

## Proposed contract

The application owns the operation. The composition input is the current article brief and exact selected eligible excerpts only. It excludes all held-out data, old drafts, other profiles, unselected evidence, memories, KB search, tool definitions and session history. Explicit per-principal/profile configuration pins a qualified destination, provider/model and credential reference plus known retention scope. Production endpoints retain HTTPS policy; synthetic loopback is for synthetic test fixtures only. Credential resolution happens only after authorization and dispatch admission, never on config load or preview.

The HTTP request uses a stateless documented chat-completions interface with one choice, no tools, a bounded completion token value and JSON output. Application limits bound request/response bytes and elapsed transport time; no automatic retries. Such fields are protocol requirements, not proof that an arbitrary gateway honors them. The operator must qualify the actual route before configuration can authorize dispatch. The known legacy UAR cannot be declared compatible by sending unsupported fields.

Preview binds the selected profile/corpus/article revision and exact serialized outbound request hash. Dispatch requires that same identity and hash, eligible source permissions for the destination/use, and an explicit grant. Durable attempt metadata is saved before sending. An interrupted or ambiguous dispatch is uncertain and cannot silently retry after a restart. Metadata contains no prompt, excerpt, draft or secret. Current corpus/revision are checked again before applying a response; revoked or changed inputs cannot install a stale draft. Unknown upstream results remain unresolved rather than declared failed-with-no-effect.

Accept only one complete structured response with the expected sections and source citations. Refusal, truncation, tool/function call, oversized/malformed output or invalid source/claim references cannot install a draft. The host never executes returned code/tools. Set actual AI provenance from execution metadata, keep artifact verification not_run, and do not trust generated claims of human authorship or successful verification. Use the current Store draft/evaluation/export behavior; do not create a parallel article store. Retention and external deletion remain honest limitations.

## Task boundaries and dependencies

1. Freeze this scope, architecture, schema/API names, OpenSpec, identity-bound contract, start receipts and plan readiness before production edits. Integrator owns planning and canonical state.
2. Core owner: canonical composition attempt/request identity, permission/version/revision fences, no duplicate uncertain dispatch, source-safe metadata, successful result handoff and invalidation. Own minimal core article/store/lib changes. Depends 1.
3. Transport owner: bounded stateless HTTP adapter, disabled-default configuration, thin authenticated preview/dispatch/status REST, actual response parsing and provenance, HTTP acceptance fixtures. Own adapter/server/docs for this capability. Depends 1 and frozen task 2 interface.
4. Admin owner: extend the existing article workbench with scoped preview, destination/limits disclosure, explicit dispatch, durable status and uncertainty/error/stale state; existing draft evaluation/export remains the result. Preserve UI authority and no bearer persistence. Own admin and browser acceptance. Depends 1 and frozen REST contract.
5. Integrator: after the complete coherent production path, run one consolidated real-path boundary, then independent artifact-only security and acceptance review. Batch at most two correction rounds, rerun affected gates, record real outcomes, KBD reflection and preservation. Depends 2–4. No early Cargo/test loops or reviewer-driven production probing.

## Task model assignments

The project model policy is inherit-authorized-client; registry empty. Native Codex collaboration is observed available. No gateway/model change or invented exact model identity is permitted. Inherited OpenAI Codex model and effort remain the configured session values (exact ID/effort not asserted). This is policy-constrained routing, not a claim that a catalog entry was tested.

| Phase path | Change ID | Backend ID | Requirements | Provider/model and effort | Route and handoff | Evidence/prerequisites |
|---|---|---|---|---|---|---|
| article-composition | article-composition | 1 | Source-backed scope, lifecycle, finite gates | OpenAI/native Codex inherited; exact ID/effort unknown | Integrator/planner in this worktree; plan/contract back to root | 2026-10-27 exposed collaboration tools; actual canonical phase start passed after supported projection repair |
| article-composition | article-composition | 2 | State, authorization, concurrent invalidation reasoning | Same inherited route | Core role; owned files and source references to root | Frozen DTOs and plan readiness |
| article-composition | article-composition | 3 | HTTP/protocol, credentials, structured result | Same inherited route | Server/adapter role; no shared runtime mutation | Frozen DTOs, verified current protocol docs |
| article-composition | article-composition | 4 | Existing React flow and accessibility | Same inherited route | Admin role; UI protocol, owned files to root | Frozen REST shape, existing design |
| article-composition | article-composition | 5 | End-to-end verification and independent criticism | Same native route, fresh critic context | Root serializes Cargo; separate reviewers at boundary | Complete production set; reviewers receive artifacts, not generation history |

Parallel work starts only after task 1 readiness. Tasks 2–4 may implement independent files against frozen interfaces, with one integration owner. No native alternative is needed; a failed native invocation does not authorize external inference.

## Bound acceptance and practical limits

The proposed contract lists AC-01 through AC-06 and maps them to task ownership. One boundary command packet uses the existing service acceptance runner, then managed OpenSpec strict validation and git diff --check. The runner is inspected before execution; any new composition acceptance target must be included without removing existing applicable gates. Synthetic upstream responses do not certify live inference. Current private article packet remains untouched and unsent.

Human voice acceptance, actual provider compliance/retention and live request authorization are external pending gates, not implementation failures or falsely completed work. The uncomfortable limit is that correct request isolation does not establish a good article or prove what a remote provider does with its data.

## Frozen API and implementation detail

The owner-approved [composition contract](composition-contract.md) fixes the DTOs, Store APIs, route shapes, response schema and UI boundaries. It specializes the summary above. Explicit permissions are generation, external_generation and remote_retention. Attempt identity must survive manual import/revision; uncertain/pending attempts block redispatch. No provider result can set human authorship or a passed artifact check.

## Review refinement

The independent plan critic found payload invalidation would erase attempts if history lived inside ArticlePayload. The integrator accepted a minimal correction: bounded metadata-only history lives on ArticleRecord outside cleared private payloads. Invalidated articles already refuse dispatch; retained metadata preserves unknown-outcome/audit visibility and request identity. No private bodies survive invalidation. Explicit initially unchecked external_generation/remote_retention controls allow source permission entry through the existing evidence UI; they never auto-grant permission or substitute for a destination grant. AC-01 through AC-06 now state zero-call denials, credential timing, bounded transport/no redirects/retries, manual-import protection and hostile provenance rejection.

Root owns accompanying operator/API documentation under task 3 coordination; task 5 begins only at the completed production-set boundary.

## Adopted contract binding

Path: .kbd-orchestrator/phases/article-composition/adopted-contract.json
SHA-256 under frozen normalization: 78d46f05a2b92f180b9f325c6595e4902a462b751b130681ae5625bd968274d6
Canonical decision: contract-adoption-article-composition-78d46f05; plan revision 1. Scenario ownership AC01–AC04: tasks2+3; AC05:4+5; AC06:3+5. Freshness binds source/fixture/binding/corpus/article identities as recorded in the contract.
