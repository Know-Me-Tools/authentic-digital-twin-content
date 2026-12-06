# Independent acceptance confirmation — multi-profile service

Verdict: **PASS for the reviewed local acceptance scope**, including the corrected service/browser paths and the narrow synthetic standalone onboarding gate walkthrough. The first review's production defect and required public-path negative-control findings are resolved. This is not certification of live author extraction, external integrations, complete accessibility conformance or overall release readiness. The first review remains unchanged at `/tmp/adt-acceptance-review.md`.

Reviewer: independent evaluation-engineer subagent, separate artifact-only context; no distinct-model claim. Workspace `/tmp/adt-multi-profile-service`, base commit `9b1c86d1381aa57f86e4765bbebdba9f8b38ce89` with uncommitted reviewed source. No tests or builds were run by this reviewer. No code was modified. This report is the only new deliverable.

## Resolved findings

1. **Held-out duplicate credit — resolved.** `crates/adt-core/src/store.rs:524` collects active held-out content hashes before assigning credit and excludes matching training exports. `crates/adt-server/tests/service.rs:440` exercises both import orders through actual HTTP and asserts zero inventory credit. The core test additionally covers removal of the conflicting held-out record. The added exclusion addresses the specific duplicate-partition failure identified in the first report.
2. **Interrupted work and stale publication — resolved at the production Store/OS-process boundary.** `run_rebuild` now delegates to the same public `start_rebuild`/`complete_rebuild` operations exercised by the tests. `store_flow.rs:453` launches a child process that durably enters Running and exits without Store destruction/completion; reopening asserts Queued → Running → Blocked and no inventory. The test at `:383` also attempts completion of recovered work and completion after revocation, asserting Blocked/Invalidated and no Completed event. This is a real filesystem/process integration, not a mocked worker. The actual HTTP service restart, persisted event retrieval and MCP restoration/replay remain covered by the server integration. The child process is a test executable using the production Store, not an interrupted Axum executable; no stronger crash-test claim is made.
3. **HTTP invalid input and eligibility — resolved.** `service.rs:213` submits missing consent, missing review confirmation, an interior UTF-8 boundary and overlapping spans to real HTTP, asserts 400, unchanged corpus version and empty evidence. It then verifies exact response text/hash/reviewer identity and inventory credit for mixed original/quote/AI evidence plus held-out, unreviewed and disallowed-use records.
4. **Failed browser mutation — resolved.** `admin-browser.test.mjs:93–110` connects a restricted principal, attempts real profile creation, asserts a non-disclosing 404, an error alert, no success notice and no profile in the rail; an administrator then confirms no persistent profile was created. The captured screen matches these assertions.
5. **Service capability boundary — resolved.** `service.rs:514` asserts disabled and configured-unverified API states, unavailable generation, bounded public configuration details, and pending-not-dispatched deletion receipts. An embedded endpoint causes the actual server process to exit unsuccessfully before creating its data root. This proves the local configuration boundary, not remote compatibility.
6. **Profile-selection copy — resolved.** The rail now asks the operator to check the active author before adding a source; it no longer contradicts automatic selection. The capability heading is “Integration status,” consistent with unverified configuration.

7. **Standalone ADT-08 gate procedure — resolved for synthetic rejection/onboarding scope.** I read `verification/onboarding-walkthrough.json`, the executed script `/tmp/adt-onboarding-walkthrough.mjs`, the updated SKILL/scaffold guide, and the actual synthetic scratch manifest, STATE.md and personality stub. The selected `sample-mira` has 13 Markdown scaffold files, while sibling `sample-dev` is empty. The exact handoff fixture is 41 UTF-8 bytes with hash `2f8f6a5b4415bffa0336a183e4d1c1fccab39df08b2a69c1ca50668a72329a18`; its simulated reviewed original span counts 3 words. The receipt and ledger explicitly block generation at 3/2000 words and 1/2 registers. No traits, authentic human contribution, extraction completion or voice approval are invented. The updated instructions correctly distinguish the two supplied index/state templates from the common numbered-document structure, and allow a pending empty scaffold without claiming usable generation evidence. This is a synthetic procedure walkthrough plus the separately passed HTTP inventory oracle, not a live connector or agent extraction execution. The receipt reports 33 original imported files unchanged; I did not access those private files and do not independently attest that checksum claim.

## Observed receipts

I read the actual supplied log files and matched their test names to the inspected source:

| Gate | Observed output | Evidence |
|---|---|---|
| Workspace Cargo tests | adapters 7 passed; core 8 passed, 1 child helper marked ignored; server 2 passed; zero failures | `/tmp/adt-workspace-final.log` |
| Child helper coverage | Parent process test explicitly invokes the ignored helper with `--exact ... --ignored`, checks process success, then validates durable state | `crates/adt-core/tests/store_flow.rs:470` |
| Built React/Axum/Chrome browser acceptance | 1 passed, 0 failed, no skips | `/tmp/adt-browser-names.log` |
| Admin production build | Vite 8.3.5, 18 modules transformed, build completed | `/tmp/adt-admin-build-names.log` |
| Clippy | Finished dev profile, no diagnostics | `/tmp/adt-clippy-final.log` |
| Portable integration | 18 passed, 0 failed | `/tmp/adt-portable-final.log` |

The timestamped initial runner `verification/2026-10-26T11-59-51.280Z/receipt.json` still records a failed admin build and `complete: false`. It is historical failed evidence, not the final pass receipt. This confirmation relies on the later logs above. It does not independently establish every unprovided runner gate, exact Chrome version, native client matrix or release readiness.

## Actual visual review

I opened all four supplied PNGs through the image viewer:

- `verification/browser/admin-empty.png`: clear empty state, no fabricated profile or author evidence.
- `verification/browser/admin-denied-mutation.png`: visible error, retained creation form, zero profiles, no success notice.
- `verification/browser/admin-desktop.png`: source/provenance text, corpus version, completed local inventory and durable event history are readable. Completion text explicitly says semantic graph and human voice acceptance remain unavailable.
- `verification/browser/admin-narrow.png`: 320px stacked surface, wrapped source ID/hash, reachable actions and readable event history; the accompanying browser test passed its horizontal-overflow assertion.

These paths are under `.kbd-orchestrator/phases/multi-profile-service/` in the reviewed workspace. No blocking visual or static accessibility finding remains. The source uses native controls/labels/dialog, focus outlines, a skip link, text statuses and reduced-motion CSS. The successful browser flow runs with reduced motion and asserts visible focus on the remove action plus Enter activation for profile selection/removal. This is **not** full keyboard-only navigation, screen-reader certification, a measured WCAG contrast audit, 200% zoom testing, or a captured review of every transient loading/disabled state. No dark theme is declared. Those narrower accessibility/visual checks remain unverified rather than silently passed.

## Limits and change accounting

Remote SurrealDB 3.3.0, UAR, EdgeQuake, private connectors, Windows/Linux execution, physical power-loss durability and human voice acceptance remain NOT RUN/unverified. The service's own prose does not promote configured endpoints to verified integrations. The standalone skill/template retains AI provenance, private profile selection, UTF-8 review and insufficient-evidence gates; full real-author extraction or generated-voice acceptance is not claimed.

Only this report was added. No new production guards, tests, dependencies or unrelated changes were introduced by the reviewer. Canonical KBD lookup remains unavailable to this sandbox from the initial review; no retry or workflow mutation was necessary for confirmation. No approval-review denial occurred.

## Fresh source hashes

The first confirmation snapshot aggregate was `eb75916a28d74a2d33668acde38081600d61c8d897f6fdbee775c9b02d97cff1`. The final table below updates SKILL.md and adds the three inspected scaffold/template files; the final expanded aggregate is recorded after the table. Hash framing is sorted `path + NUL + bytes + NUL`.

```text
7ed43c8cda397b56e758a7dc60d1127f3e08cf2b06f3a853e205b2eb29419798  .kbd-orchestrator/phases/multi-profile-service/adopted-contract.json
58f0ee141e4543d9b8e78d8fd4512c24dedc5dc8698bf2f67844325cc06a544e  apps/admin/src/App.tsx
7e988f5ddcb2cc459c4aa2aa959bedf486c0e0ec13508faa373bc4c0cae3d281  apps/admin/src/EvidenceForm.tsx
4fe260ea38c1b66783ea78ccf1ca2ee6a7bb3b309faa4f7833d689ef82908771  apps/admin/src/api.mts
0b1e8754033583c2f763f20d4f958d60190cc7da0a7eb0f8aba42cf7b81b2fda  apps/admin/src/style.css
684fee839ca9d613277fd43fcfca856d52f11c8719085d971f9cc29a566c20cc  crates/adt-adapters/tests/contracts.rs
416937ad8dac37f532cfb098a6b91af5ca51eb20d2b814c055eceadf57a9fe48  crates/adt-core/src/models.rs
073f5c7735dd67d3199270592f363f2336558303f989b1e20e7447c34ed4141f  crates/adt-core/src/store.rs
8da53a9dd506e8f610a100554eddc7ebd88ee8affde40e8160ab25bb55715eb5  crates/adt-core/tests/store_flow.rs
27c704d04349d293be117e44d2ec7bcb0f318dbbeb303360a4a563bffda173e2  crates/adt-server/tests/service.rs
1084be52f9c4d0b7aa0de081e0a1bce1f22ca8c79a35f62c35d1fa49be948959  docs/architecture/service-contract.md
53ed351023c21313a994b6b4ace41d2e61b50308cb76683374367aef8ff31d89  docs/service.md
b025db5888b6b68d2bb00ba8fb9ed0068cb26c37a3de2e14d658dba21eb5c517  skills/authentic-digital-twin-content/SKILL.md
bfcc1fec80cd3035b7f82dd4fde26766b127b51e16c1d91ad51539345688a3e6  skills/authentic-digital-twin-content/references/profile-onboarding.md
d48630b0d006b933d658e8439e8745893215b5838815b990d259f56cd765bf0b  skills/authentic-digital-twin-content/references/voice-extraction-process.md
3461256e07e95bf621b0076a8b1c6303868b045d114113b308d1cd91134a9298  skills/authentic-digital-twin-content/references/substrate-template.md
ca56cce226950ee175709dc633cbc0072da2332af9ebc76bd6c4a2acfa3be1ac  skills/authentic-digital-twin-content/templates/00-INDEX.template.md
54a1a7c09a9a01657c4c0a5f534e45e0839c2cc3cfb485d79bd566aa7509b54a  skills/authentic-digital-twin-content/templates/STATE.template.md
1ab72b31df1db5e75e23946d59b0aea4a482ec0328f1749fb3e79ed555f79cdf  skills/authentic-digital-twin-content/templates/evidence-handoff.template.md
49f9744444714fb6b3b054c724d4490f3a4665065e3106ca1c2e4bf177557b51  tests/service/admin-browser.test.mjs
```

Final expanded source aggregate: `15c7738ca0717794bc958f2521b2a60d7d1e8e12445f0b8d7950e3a699901f33`.

## Evidence hashes

```text
ed7096f476878d07f6a1337383a865c16784e01cb739cd2dde1c35d3699344cb  verification/onboarding-walkthrough.json
0a6dfee33a17ca69aa2d0767c200db3f0cb26e4ae2ead143052a3410cecb76d8  /tmp/adt-workspace-final.log
7f26f449572e75146ace3b7a3780907ce6540c7e96b9f684b0ea2c85182f7826  /tmp/adt-browser-names.log
78dd5dd583abfea587295797d5628d33f6b91edc4ba05c4dde0b5d85ae109192  /tmp/adt-admin-build-names.log
eded4641816362728b7cef2132871028cba33abd3c6e30f570bfae22a0d2ac0e  /tmp/adt-clippy-final.log
1280100a95267306ad3d9d512a1b1b970df47043b085cef2dbf1365ce5e6d5a3  /tmp/adt-portable-final.log
07ef084decfde5becf3f023c8012576c11f1e832b42355727a849363c706a90b  verification/browser/admin-empty.png
0f6baedf1c908603a9e19b95af0a4ee3e9c519ae0d65181c11cd28d702d89eb6  verification/browser/admin-denied-mutation.png
67e2e114525f4fa29ef08ae6fdc8374e4b90bad18ad116a733022ab191de24e2  verification/browser/admin-desktop.png
c377d944db582ad78b3c3716aae6b9e6df9defe6ba9de999b455d33a3d1228be  verification/browser/admin-narrow.png
```
