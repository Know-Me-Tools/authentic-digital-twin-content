# Local phase verification

Final disposition: local implementation acceptance evaluator **CLOSED PASS** for eight scenarios. Formal phase transition is **BLOCKED** at the canonical after-boundary precommit guard: `boundary multi-profile-service has no matching start receipt`. The phase remains pending; tasks/change/reflection are complete. No historical start receipt was fabricated. See [exact final disposition](verification/final-disposition.json). External reflection analysis was denied before execution; native artifact-only wording review passed.

Date: 2026-10-26. Workspace: `/tmp/adt-multi-profile-service`, branch `codex/adt-multi-profile-service`, base `9b1c86d1381aa57f86e4765bbebdba9f8b38ce89`.

## Observed results

| Command / check | Observed result |
|---|---|
| `cargo test --workspace` | PASS: 7 adapter, 8 core and 2 real HTTP/MCP tests; 17 total. One ignored child fixture is deliberately invoked by the passing subprocess recovery test. |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS, exit 0 |
| `cargo fmt --all -- --check` | PASS, exit 0, no output |
| `npm --prefix apps/admin run build` | PASS: TypeScript 7.0.2 and Vite 8.3.5; React 19.3.1 |
| `node --test tests/service/admin-browser.test.mjs` | PASS: actual Axum and installed Chrome, 1 complete browser scenario |
| Portable hook, line-ending and team installer tests | PASS: 18 tests, 0 failed |
| Portable compiler, team compiler, service runner consistency | PASS |
| Team bundle consistency after final onboarding clarification | PASS: 309 files, 15 skills, 6 native targets, no drift/obsolete paths |
| OpenSpec strict validation | `Change 'multi-profile-service' is valid` |
| `git diff --check` | PASS, no output |

Exact commands, exit statuses and output hashes are in [command receipts](verification/command-receipts.json). Initial failures are preserved. Final logs are under [verification/logs](verification/logs/). Browser captures: [desktop](verification/browser/admin-desktop.png), [320px](verification/browser/admin-narrow.png), [empty](verification/browser/admin-empty.png), [denied mutation](verification/browser/admin-denied-mutation.png).

## Adopted scenario evidence

- ADT-01: real HTTP/MCP credentials and tenant/profile isolation, including forbidden mutations and unsupported transport routes.
- ADT-02: exact bytes/hash, consent, reviewer stamp, dedupe and invalid UTF-8 spans through HTTP with no partial mutation.
- ADT-03: durable application/job events and actual HTTP/MCP restart; a separate child process invokes the production Store claim operation and exits before completion, proving blocked recovery. Production claim/completion tests prove stale publication is fenced. This does not claim an Axum worker was killed at a particular instruction.
- ADT-04: local payload removal, version invalidation and metadata-only persisted MCP replay; distinctive text absent after deletion/restart/replay. Configured downstream cleanup stays pending.
- ADT-05: official rmcp 3.7.0 client, explicit Discover lifecycle for 2026-07-28 and Initialize for 2025-11-25, both Streamable HTTP; principal-bound session/cursor replay.
- ADT-06: actual React/Chrome add/review/rebuild/remove flow, separate profiles, denied create with no success or persisted record, empty/error states, keyboard controls, reduced motion, narrow overflow and no token in browser storage.
- ADT-07: disabled and configured-unverified adapters through real server startup/capabilities; embedded configuration rejected before storage creation. This is not a deployed SurrealDB test.
- ADT-08: mixed original/quoted/AI spans, unreviewed and held-out exclusion, identical-content held-out collisions in both import orders; [standalone synthetic walkthrough](verification/onboarding-walkthrough.json) creates a separate 13-file scaffold and blocks generation at 3/2000 words and 1/2 registers. No real authorship or voice acceptance is asserted.

## Independent review

Fresh-context security and evaluation/UI reviewers inspected artifacts and supplied runtime evidence. Both confirmation reviews pass the local scope. Their initial reports are retained under [review/implementation](review/implementation/). Distinct-model independence is not claimed. Full screen-reader, keyboard-only, contrast and zoom conformance are not certified by the bounded browser scenario.

Corrections addressed observed capacity rejection poisoning shared state, held-out duplicate leakage, incomplete negative controls, a Rust borrow error, current SDK lifecycle requirements, test loader/route assumptions, accessible control names and Clippy diagnostics. No validation was weakened to make a test pass. Two onboarding instructions were clarified after a real synthetic walkthrough found an absent-template ambiguity.

## Preservation and limits

All 33 prior imported source/control/supplement files in the original checkout still match their exact receipt hashes. Both import roots remain Git-excluded; the original checkout is clean. No private corpus was copied into this worktree or fixtures. Existing historical author-review obligations remain untouched.

UAR-only orchestration is the source-backed architectural choice, with its existing liter-llm inference layer. Adapters currently validate configuration and prepare scoped metadata; they do not execute remote work. Live UAR orchestration, generation/extraction, remote SurrealDB **3.3.0** compatibility, semantic graph rebuilds, EdgeQuake and downstream erasure are **NOT RUN / not implemented in this slice**. No credentials, provider calls, database migrations, deployment, commit, push, PR or publication occurred.

Observed platform: local macOS, Rust/Cargo 1.99.1, Node 26.5.0 and installed Chrome. Windows/Linux and minimum-toolchain execution remain unverified. New local configuration uses explicit data paths and bearer digests; production identity-provider/gateway operations remain outside this acceptance claim.

The initial repair estimate was amended from two to eight through a superseding canonical contract decision; earlier history is retained. Approximately six diagnostic/correction groups were consumed, including compiler/review, SDK/loader, route/select naming, core lint, server lint and stable text-field naming. Acceptance, time/tool ceilings and remote restrictions were not changed. No unrequested production feature was added; supporting tests, receipts, docs and safeguards trace to adopted requirements or observed failures.
