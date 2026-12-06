# Article composition boundary — BLOCKED

The implemented local composition path passes the exercised application behaviors. The adopted phase contract is **not complete**: AC-05 requires changing existing evidence permissions and invalidating derived articles, but the current admin/API supports intake and removal only. Intake consent controls do not satisfy permission editing. The two consolidated repair groups are consumed; the criterion is retained for a bounded follow-up, not waived.

## Delivered behavior

The host previews an exact selected-profile request and explicit configured destination. Dispatch requires matching current corpus/article identity, source permissions and a principal/profile grant. Durable metadata precedes sending. The bounded stateless adapter rejects unsafe/incomplete results and installs a draft through existing evaluation/export with host-observed AI provenance and artifact verification `not_run`. Pending/uncertain attempts cannot silently resend. Composition is disabled by default; no existing shared service was configured or changed.

## Actual boundary evidence

| Command / production path | Observed result | Receipt |
|---|---|---|
| `npm --prefix apps/admin run verify:service` | Build, discovery build, Rust workspace, format and clippy passed. Rust: 73 passed; one fixture entry intentionally ignored because its parent invokes it as a child process. Browser: 9 passed, new composition scenario failed on asynchronous form reset. | `verification/2026-10-27T09-40-53.303Z/receipt.json` |
| Browser repair 1 | Failed focus assertion: programmatic focus after mouse input did not invoke keyboard `:focus-visible`. | `verification/browser-repair-1/receipt.json` |
| Browser repair 2 | 1 passed, 0 failed after real Tab/Shift+Tab and active-element assertion. | `verification/browser-repair-2/receipt.json` |
| Five VLBV/BDD application scenarios, executed individually in priority order | All passed through actual local Axum processes, canonical Store/files and synthetic HTTP collaborators. Covers isolation/export/restart, permission/hash denial, unsafe output, timeout/revocation, credential timing/byte limits/redirect/drop. This is application-boundary evidence, not isolated function assertions. | `verification/vlbv-sequential/receipt.json` and `scenario-1.log` through `scenario-5.log` |
| `node --test tests/service/composition-browser.test.mjs` after final negative-state additions | 1 passed, 0 failed. Real React/Chrome/Axum: disabled and permission-denied states have zero sends; explicit generation, evaluation, export, uncertainty reload and profile clearing passed. | `verification/vlbv-browser/receipt.json`, `browser.log`, five screenshots |
| Portable build/checks, team compile/bundle, portable integration | All exit 0; portable integration 18 passed, 0 failed. | `verification/remaining-gates/receipt.json` |
| Final `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `git diff --check` | All exit 0. | `verification/final-static/receipt.json` |
| Managed OpenSpec `validate article-composition --strict` | `Change 'article-composition' is valid`. Run receipt `1793094370440-d2afd0db-6a11-474c-a3af-21e841685f4f.json`. | Installed managed OpenSpec receipt store |
| Private import byte/size/exclusion comparison | 33 of 33 passed; original project checkout status empty at inspection. | `verification/private-preservation.json` |

The original failed runs remain evidence. Final group 2 added the missing route/negative-UI coverage without changing production behavior. The temporary environment outage prevented one browser patch; its known-not-executed edit resumed only after the environment returned. No uncertain command was blindly repeated.

## Acceptance disposition

- AC-01 through AC-04: PASS for the adopted synthetic local application boundary.
- AC-05: **FAIL**. Successful and denied browser paths pass, but existing-source permission editing is absent. Revocation tests demonstrate removal invalidation, not editing.
- AC-06: PASS for the synthetic local route. The new scenario verifies absent credential startup/preview, zero-send stale admission, admitted local failure, request/response limits, no redirect, dropped response uncertainty, restart replay protection and independent source-use permissions.
- Overall: **BLOCKED**. Do not archive or mark the phase complete.

## Scope and remaining risk

No unrequested production feature, new dependency, service or private fixture was added. Guards address the real authorization, source provenance, stale/revoked response, uncertain dispatch, bounded HTTP and untrusted model-output boundaries. The generation request can include useful artifact text, but the application never executes it or asserts successful verification.

The uncomfortable limit is that synthetic responders prove workflow isolation and mechanics, not useful writing. Real provider compatibility and retention, authorized private inference, a fresh article, production-artifact behavior and Travis's voice acceptance remain unverified. Windows/Linux execution and a comprehensive accessibility audit were not run. No shared UAR agent, launch agent, credential configuration or remote database was changed.

## Boundary repairs — 2026-12-06

Appended after an independent artifact-only review of HEAD `e7c3361` (static reading; verdict: no critical or high defect, four medium, six low). The owner authorized repairs in the Claude Code session ("Yes, repair them"). Earlier sections above are unchanged history.

### Repaired

- OpenSpec 2.3.0 strict validation rejected two requirement texts over 500 characters. "Local draft and usable-result contract" and "Revocation and invalidation" were split into shorter requirements with the same sentences and scenarios, plus one scenario for the authorization-basis sentence. `validate article-composition --strict`: exit 0.
- `crates/adt-server/tests/composition.rs`: fixed-value assertion on `response_format`; exact top-level request field set; exactly two messages (system, user); `/compose` POST as an ungranted same-tenant subject and as a foreign tenant dispatches nothing; the timeout case asserts `uncertain`.
- `crates/adt-server/src/composition.rs`: the compose route runs dispatch in a detached task. New test `caller_disconnect_during_dispatch_still_reaches_a_terminal_attempt`. With the handler reverted to HEAD the test failed (`left: "pending"`, `right: "succeeded"`); with the fix it passes. The defect was therefore observed, not only inferred.

### Rerun (affected scenarios only)

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 (after formatting the two edited files) |
| `cargo test -p adt-server --test composition` | 7 passed, 0 failed |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `node --test tests/service/composition-browser.test.mjs` | 1 passed (AC-05), after `npm ci --ignore-scripts` in `apps/admin` |
| `git diff --check` | exit 0 |

Not rerun: `cargo test --workspace` in full, the other four browser/discovery tests, the admin, portable and team-bundle builds. Their last results are the 2026-10-28 receipt.

### Review findings left open

- No test composes on an article that already holds a draft, so absence of draft material in the request is not exercised.
- Fabricated top-level `provenance`/`authorship` fields are not exercised over HTTP (rejected in code by `deny_unknown_fields`).
- No test runs with a credential present; bearer handling and credential absence from retained metadata are untested on that path.
- The export manifest attaches the last composition attempt, not the one bound to the exported draft (`article.rs:696`); after a later manual revision the receipt's draft hash can describe a different draft.
- The "no draft or response body retained" assertions check a canary that was never committed; no test inspects persisted state after invalidating an installed composed draft.
- Host-supplied `NotRun` verification is labelled operator-reported.
- A server stop during dispatch still leaves the attempt pending; every non-success outcome is terminal for the article, and a new packet from the same evidence can be sent once more by explicit operator action.
