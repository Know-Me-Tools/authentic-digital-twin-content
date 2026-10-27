# Independent article-composition acceptance review

Date: 2026-10-27. Review at completed-production verification boundary; canonical phase remains Execute. Verdict: **BLOCK**.

The delivery does not meet the adopted AC-05 requirement for explicit source-permission edits to trigger corpus-version/invalidation behavior. The completed local composition paths have passing synthetic integration evidence. Those passes do not remove the missing requirement.

This report supersedes the reviewer's earlier response that left final transport and browser coverage unverified during a temporary execution-environment outage. The environment was restored, and the final receipts and captures listed below were read. No tests, builds, network calls, private-corpus reads, or KBD mutations were performed by this reviewer.

## Independence and scope

Reviewer: harness-native `composition_acceptance_critic`, separate artifact-only context; generator reasoning was not supplied. Exact cross-model distinction is unverified. Applied the selected evaluation-engineer role, adversarial-review principles, prometheus-ui-review, better-accessibility, incumbent UI protocol, React guidance, and retrieval-evaluation guidance. No external review gateway was used.

Authority: [adopted contract](../adopted-contract.json), digest `78d46f05a2b92f180b9f325c6595e4902a462b751b130681ae5625bd968274d6`. Scope is local macOS Axum/Store/files, bounded synthetic HTTP collaborator, and built React/browser. The incumbent admin is an operational surface; no redesign was proposed.

## Acceptance findings

| Criterion | Assessment | Evidence and limits |
| --- | --- | --- |
| AC-01 selected evidence and preview | PASS for exercised local cases | Real-route assertions cover disabled/missing grant, foreign scope, stale hash/binding, selected-only payload, held-out/unselected exclusions, and each missing external-generation/retention permission independently. Config/preview succeed with an absent synthetic credential; admitted dispatch alone reaches credential resolution. |
| AC-02 bounded draft to export | PASS for exercised local cases | Captured outbound request equals the preview; controlled fields and forbidden payload absence are asserted. Installed/exported draft remains AI-generated, artifact verification is `not_run`, and human voice is pending. Tool/refusal/truncation/malformed/fabricated-verification/invalid-citation candidates cannot install a draft. |
| AC-03 durable attempt and uncertain outcome | PASS for exercised local cases | Real process restart preserves successful replay without redispatch and uncertain attempts without blind retry. Core Store tests cover request identity mismatch, terminal-ID reuse protection, and pending/uncertain manual-replacement rejection. |
| AC-04 revocation and isolation | PASS for exercised local cases | In-flight source deletion fences installation/export, persisted private payload is cleared, and metadata-only uncertainty survives restart. Store tests cover private brief/draft/source canaries and foreign profile scope. |
| AC-05 admin value path and disabled default | **FAIL** | Success, evaluation/export, disabled destination, permission-denied source, uncertain/reload, scoped clearing, and unchecked intake permissions have passing browser evidence. Existing-source permission editing and its required invalidation behavior are absent. |
| AC-06 bounded transport and credential timing | PASS for exercised local cases | Final real-route scenario verifies absent credential local failure/zero dispatch, oversized request before admission, oversized response, redirect and dropped connection with one dispatch/no draft/persisted uncertainty/no replay. The timeout scenario passes separately. Production source supplies the exact bounded request object, including `response_format`; captured request equality binds it to the preview. |

**Blocking finding AC05-EDIT:** The adopted oracle states, “explicit edits trigger existing corpus-version/invalidation behavior and do not create a destination grant.” `apps/admin/src/EvidenceForm.tsx` supplies intake-only permission controls; `apps/admin/src/App.tsx` exposes inspection/removal, not permission editing. `crates/adt-core/src/store.rs:249` rejects changed input for an existing source/hash instead of updating its permissions. Intake consent, deletion, and a separately installed host grant do not establish the missing edit behavior. The contract must not be silently weakened to call this complete.

## Observed execution evidence

The [initial boundary receipt](../verification/2026-10-27T09-40-53.303Z/receipt.json) records `cargo test --workspace`, admin build, format and clippy exits of 0. The composition suites reported 6 core and 4 server tests passing. Its browser gate failed; browser-repair-1 also failed. Those failures remain in the record.

The final [sequential receipt](../verification/vlbv-sequential/receipt.json) records five exits of 0. Each command invokes the compiled composition integration executable with `--exact <scenario-name> --nocapture --test-threads=1`; each [scenario log](../verification/vlbv-sequential/scenario-5.log) reports `1 passed; 0 failed; 4 filtered out`. These are supplementary real Axum/process/files/HTTP scenario runs, not a replacement claim that the whole repository boundary passed.

Scenario 5 output includes:

```text
AC-06 credential timing: absent credential permits startup/preview; stale POST has no attempt; admitted POST fails locally with zero dispatches.
AC-06 request bound: oversized selected request has no admission and zero dispatches.
AC-06 response_large: one dispatch; no draft; persisted uncertainty blocks redispatch after restart.
AC-06 redirect: one dispatch; no draft; persisted uncertainty blocks redispatch after restart.
AC-06 drop: one dispatch; no draft; persisted uncertainty blocks redispatch after restart.
AC-06 missing external_generation: preview unavailable; no admission; no dispatch.
AC-06 missing remote_retention: preview unavailable; no admission; no dispatch.
```

The final [browser receipt](../verification/vlbv-browser/receipt.json) records `node --test tests/service/composition-browser.test.mjs`, exit 0. Its [log](../verification/vlbv-browser/browser.log) reports `tests 1`, `pass 1`, `fail 0`, with no live model inference. Assertions cover zero calls for disabled/denied states, a single successful call, exported provenance, no status-refresh redispatch after uncertainty, browser reload protection, profile clearing, and empty local/session storage.

The [final static receipt](../verification/final-static/receipt.json) records exits of 0 for `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `git diff --check`. This receipt predates this review document; it is not represented as a check of the new report.

## UI review

No blocking rendering defect was observed in the inspected desktop, 320-pixel narrow, uncertain, disabled, or permission-denied captures. The final [disabled capture](../verification/vlbv-browser/captures/composition-disabled.png) explains the missing destination and disables generation without exposing a request. The final [permission-denied capture](../verification/vlbv-browser/captures/composition-permission-denied.png) explains the missing source permissions, disables generation, and preserves local import. Earlier browser-repair-2 desktop/narrow/uncertain captures were inspected directly. The narrow layout reflows without horizontal page overflow; pending/uncertain copy explains why generation and replacement are blocked.

Nonblocking evidence limits: keyboard assertions cover focus visibility and activation of Generate once, not a complete keyboard-only walk. Screen-reader behavior, measured contrast, forced colors, and 200% zoom are unverified. Reduced-motion preference is set in the browser fixture and respected in source CSS; no comparative motion capture was reviewed. The current CSS has no separately supported dark theme to certify. Existing saved-article rows show corpus/revision/status/time rather than titles, so same-minute records can look alike; this is incumbent behavior, outside the composition change.

## Uncomfortable limitation and handoff

A deterministic synthetic responder can pass this workflow while providing no evidence that a real model writes a useful, factually supported article in the author's voice. Citation identity checks do not establish semantic entailment. Live provider compatibility/retention, real article quality, human voice acceptance, and Windows/Linux execution remain unverified. No author approval is certified.

Changed by this reviewer: only this requested report. Added beyond request: nothing. Guards added: none. Reviewed guards trace to explicit authorization, provenance, replay, revision/revocation, and transport trust boundaries. The earlier canonical-status read returned `Operation not permitted`; it was not retried or treated as canonical workflow evidence. The temporary environment outage is resolved and is no longer a verification blocker.

Next owner: root integrator. Preserve the completed implementation and receipts, retain AC05-EDIT as an unmet requirement, and do not close the adopted contract as PASS.
