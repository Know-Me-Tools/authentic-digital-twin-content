# Article composition value scenarios

Boundary: completed local production implementation. The user requested sequential VLBV/BDD behavior verification after the original integration run. No VLBV-specific installed skill was found; the stated user method and adopted AC-01–06 remain authoritative. These scenarios reuse production application entry points and existing acceptance fixtures, without a new framework. Synthetic responder output is not a real generated article or voice acceptance.

## Prioritized outcomes

1. **P0 — Select only this profile’s evidence (AC-01/02/04).** Given eligible selected, unselected, held-out and foreign-profile originals, when the authorized operator previews and dispatches once, then only selected excerpts and the current brief reach the responder; evaluation and export preserve AI attribution and omit held-out text. Restart and exact replay must not send again. Executable: selected_composition_evaluation_export_and_exact_replay_survive_restart.
2. **P0 — Deny unapproved use (AC-01/06).** Given local-only evidence or a changed destination/limit binding, when compose is requested, then no outbound request occurs. Disabled configuration, ungranted subject and foreign tenant are also exercised in scenario 1. Executable: missing_permission_and_changed_binding_do_not_dispatch.
3. **P0 — Reject unusable output without hidden retries (AC-02/03).** Given tool calls, refusal, truncation, malformed JSON, false verification or invalid citations, when the responder returns, then no draft is installed and uncertainty survives restart without redispatch. Executable: incomplete_tool_refusal_and_invalid_results_block_redispatch_after_restart.
4. **P0 — Respect revocation and uncertain transport (AC-03/04/06).** Given a delayed request or evidence revoked during a request, when the attempt finishes, then timeout stays uncertain and revoked output cannot be committed/exported; source payload disappears and metadata receipt survives restart. Executable: timeout_and_inflight_revocation_preserve_uncertainty_without_committing_a_draft.
5. **P0 — Enforce explicit transport and credential limits (AC-06).** Given configured request/response caps, redirect/drop responses or an absent isolated credential reference, when an admitted attempt runs, then the production transport bounds apply, no second send follows and no credential lookup occurs during preview/denied use. Final repair group 2 adds the omitted actual-route acceptance coverage; pending its receipt.
6. **P1 — Complete the visible article workflow (AC-05).** Given unchecked intake consents and a prepared selected profile, when the operator explicitly grants synthetic uses, reviews the request and activates Generate once by keyboard, then a draft can be evaluated and Markdown/provenance exported. An uncertain next attempt stays disabled after reload; switching profiles clears the previous article and browser storage holds no bearer token. Executable: tests/service/composition-browser.test.mjs. Receipt: browser-repair-2/receipt.json, exit 0, one real-browser scenario passed.

## Unmet real-world outcome

A fresh article from a qualified real model, approved private transmission, a usable artifact verification and Travis’s voice acceptance remain pending. These checks do not establish gateway retention enforcement or remote deletion.

## Final observed disposition

The five P0 real application scenarios ran sequentially and each exited 0; see vlbv-sequential/receipt.json and scenario-1.log through scenario-5.log. This supersedes scenario5 pending status above. The final P1 browser scenario also passed after adding disabled/permission-denied zero-send assertions; see vlbv-browser/receipt.json and captures.

Independent review found the full AC05 criterion still FAIL because existing-source permission editing is absent. Passing intake/removal behavior does not establish editing. Overall adopted-contract closure remains BLOCKED; real-model/voice outcomes remain pending independently.
