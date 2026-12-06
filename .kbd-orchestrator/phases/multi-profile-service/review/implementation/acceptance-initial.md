# Independent acceptance review — multi-profile service

Result: **BLOCK** for complete ADT-01–08 acceptance. Read-only source review at the completed implementation boundary. Runtime results and screenshots have not yet been supplied to this reviewer. This is not a failed test receipt; it identifies missing required evidence and one deterministic partitioning defect.

Workspace: `/tmp/adt-multi-profile-service`. Base commit: `9b1c86d1381aa57f86e4765bbebdba9f8b38ce89`. Reviewer: independent evaluation-engineer subagent with artifact-only input. No private evidence or remote service was accessed. No Cargo/npm/browser test was run and no production file was changed.

## Findings

### P2 — Identical held-out bytes can receive training credit through a second source identity

Location: `crates/adt-core/src/store.rs:483` (credit assignment), `:244` (dedupe identity), and its `eligible_words` function.

Reproduction through the existing API: create one profile; add reviewed human-original text with voice-analysis permission, source ID `held`, split `held_out`; add the exact same text/review with source ID `training-copy`, split `training`; rebuild. The second import is accepted because dedupe includes source ID. `eligible_words` returns zero for the held-out record, so it never enters `counted_hashes`; the training copy receives full word credit regardless of iteration order. Thus the same exact sample is simultaneously held out and counted for training. This conflicts with the partition rule in `references/profile-onboarding.md:88–92` and the ADT-08 held-out exclusion intent. The existing mixed-span test uses different held-out bytes and misses the collision (`crates/adt-core/tests/store_flow.rs:227`).

Expected correction: make same-profile, identical-content partition conflicts explicit (reject them or withhold training credit until resolved), with a real HTTP scenario covering both import orders. This is a source-derived reproduction, not an executed result.

### P1 acceptance evidence — ADT-03 never interrupts running service work or exercises a stale publishing worker

Location: `crates/adt-server/tests/service.rs:402–457`; `crates/adt-core/tests/store_flow.rs:298–304`.

The real service test waits for `completed`, deletes the source, and only then restarts. It verifies completed history survives restart, but not interrupted running work. The Store stale-work test deletes before calling `run_rebuild`, so it returns an already-invalidated job without exercising the publication fence after computation starts. Neither test reaches the restart reconciliation at `store.rs:133–146` with running work, or the final corpus-version race in `run_rebuild`.

The adopted ADT-03 oracle explicitly requires interrupted/stale work not to become fabricated completion. A passing current suite cannot establish that oracle. Required evidence: a real-process interruption with an accepted/running job and a controlled real production-path mutation while work is in flight, showing durable blocked/invalidated outcomes and no inventory publication under the wrong version.

### P1 acceptance evidence — Required public-path negative controls are absent

Locations: `crates/adt-server/tests/service.rs:173`, `crates/adt-core/tests/store_flow.rs:250–271`, `tests/service/admin-browser.test.mjs:39`, `crates/adt-adapters/tests/contracts.rs:66`.

- ADT-02: malformed UTF-8 spans, missing review confirmation and missing consent are tested only through Store calls. The real HTTP/MCP test always submits its valid helper. There is no HTTP assertion of validation status/error, unchanged inventory/version, and no partial persisted record.
- ADT-06: the browser has one wildcard principal. Its only negative case is invalid login. It does not attempt a forbidden scoped operation or a failed mutation and assert no success notice/state. It captures only the populated evidence screen, not loading/error/disabled behavior. Keyboard coverage is programmatic focus plus Enter on two buttons, not the complete keyboard-only flow.
- ADT-07: configured/unverified, embedded-endpoint rejection and version checks are adapter-level tests. The service only uses disabled adapters; its startup poll checks that capabilities returns a success status, not capability contents. No real service configuration fixture establishes the required API/config boundary.
- ADT-08: mixed, quoted, AI, held-out and unreviewed word-count cases are Store-only. The browser has a mixed source but never asserts inventory eligible-word totals. The standalone template declares expected outcomes and explicitly says it is not an execution receipt; no standalone synthetic onboarding receipt was supplied.

These are omissions against the adopted scenario matrix, not requests for broad additional test suites. Add the missing assertions to the smallest existing real service/browser acceptance path, or keep the affected scenarios unverified. Adapter-only tests do not certify a remote service; live external calls remain excluded.

### P3 — Profile rail copy contradicts automatic selection

Location: `apps/admin/src/App.tsx:61` and `:83`.

After connecting, the loading effect selects `result.profiles[0]?.id` when no current selection exists. The rail says “No author is selected by default.” With existing profiles, one is selected immediately. Use wording that describes the actual behavior or require explicit selection. This is a narrow copy/state inconsistency; no cross-profile access leak was observed from source.

## Coverage and limits

Source inspection supports that the implemented service uses shared Store authorization, hash-anchored UTF-8 reviewed spans, explicit reviewer subject/time, profile-scoped dedupe, version invalidation, metadata-only MCP evidence, and honest external capability status. The changed skill explicitly separates AI generation from human contribution and removes the bundled author's identity as a default. Local rebuilds are consistently described as eligibility inventories rather than voice or graph approval.

UI source uses native labels/buttons/details/dialog, visible focus styles, a skip link, text status labels, an in-memory token, aborts for profile fetches and reduced-motion overrides. No actionable high-severity accessibility defect was established from static inspection. Visual contrast, screen-reader behavior, complete keyboard navigation, loading/error/disabled states and screenshots remain **unverified**. The browser test source includes desktop/320px captures and an overflow assertion, but source inspection is not browser proof.

No claim is made for live SurrealDB/UAR/EdgeQuake, Windows/Linux execution, power-loss durability, or human voice acceptance. Those remain outside the observed evidence.

## Read-only verification performed

- `prometheus kbd status --json`: exit 1, `Error: I/O error: Operation not permitted (os error 1)`. This action is blocked by environment access, not by an automatic approval-review rejection. No workflow mutation was attempted. Generated waypoint navigation and adopted contract were read.
- `rg`, `cat`, `nl`, `sed`, and `git diff -- <skill paths>`: inspected source, role instructions, protocol and test assertions. Source reads completed; no tests were invoked.
- `git rev-parse HEAD`: `9b1c86d1381aa57f86e4765bbebdba9f8b38ce89`.
- Node SHA-256 over the sorted path, NUL, file bytes, NUL sequence listed below: aggregate `de5d14b3be8d7affcc99586d8c5b0b6f3082417bd7dd0c426d0cda49d83a9d40`.

Skills read: adt-retrieval-evaluation, adt-mcp-compatibility (including compatibility reference), prometheus-ui-review, better-accessibility, vercel-react-best-practices, prometheus-rust-workspace. Design authority: `.agents/UI_UX_PROTOCOL.md`, `apps/admin/SURFACE.md`, service contract. No taste/redesign skill was applied.

## Reviewed source hashes

```text
2b76ecf82ff0cbafa1fab8257c03d2146f3c121b7c8b9e2f12f7fefd2da5b8b9  .kbd-orchestrator/phases/multi-profile-service/adopted-contract.json
6b0dc5043523b1887a588077cd6009faba1b6ea445588128cd76f58c96b29230  apps/admin/src/App.tsx
87dcfffc97a95bc259a65da427fd349e687da1e8f70974bf56a3fb25fc4dcc3f  apps/admin/src/EvidenceForm.tsx
4fe260ea38c1b66783ea78ccf1ca2ee6a7bb3b309faa4f7833d689ef82908771  apps/admin/src/api.mts
0b1e8754033583c2f763f20d4f958d60190cc7da0a7eb0f8aba42cf7b81b2fda  apps/admin/src/style.css
684fee839ca9d613277fd43fcfca856d52f11c8719085d971f9cc29a566c20cc  crates/adt-adapters/tests/contracts.rs
416937ad8dac37f532cfb098a6b91af5ca51eb20d2b814c055eceadf57a9fe48  crates/adt-core/src/models.rs
f6355d1c9c507a99d499e0154c3981f6eb8c5faee55565a89b7cf5fee4aae09c  crates/adt-core/src/store.rs
f7bf9223947efe05118736e37fcab4f674743ddbcc83c9f1dfe1981bb1ae6f85  crates/adt-core/tests/store_flow.rs
fe442522a24ab3c8127765d77278ef79dc5c6477b1deb54b8ae977d3078a3235  crates/adt-server/tests/service.rs
1084be52f9c4d0b7aa0de081e0a1bce1f22ca8c79a35f62c35d1fa49be948959  docs/architecture/service-contract.md
53ed351023c21313a994b6b4ace41d2e61b50308cb76683374367aef8ff31d89  docs/service.md
64c1648aca487a601823f47c740ed5bad5e3fe60c68795de8c26a508d1a9fd8b  skills/authentic-digital-twin-content/SKILL.md
bfcc1fec80cd3035b7f82dd4fde26766b127b51e16c1d91ad51539345688a3e6  skills/authentic-digital-twin-content/references/profile-onboarding.md
d48630b0d006b933d658e8439e8745893215b5838815b990d259f56cd765bf0b  skills/authentic-digital-twin-content/references/voice-extraction-process.md
1ab72b31df1db5e75e23946d59b0aea4a482ec0328f1749fb3e79ed555f79cdf  skills/authentic-digital-twin-content/templates/evidence-handoff.template.md
9d46ab431620a11a66cf67bbc8ced8b8e86c747ec357e3914bb7aeb9bd2e3b3d  tests/service/admin-browser.test.mjs
```

Change accounting: only `/tmp/adt-acceptance-review.md` was added, as authorized. No implementation, tests, guards or unrelated improvements were added. Next owner: integrator for one batched correction and affected production-path verification; then reviewer confirmation against the changed source hashes and actual receipts/captures.
