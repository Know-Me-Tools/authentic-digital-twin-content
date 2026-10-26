VERDICT: defects found

Independent artifact-only review of the completed uncommitted adapter-execution-discovery implementation against base `c0e20d59c5b53196afb6adb0096ea1d75dbd3a01`, the OpenSpec requirements, and adopted contract. Phase: completed implementation review boundary. No generation history, production edits, Cargo invocation, tests, network calls, credential reads, or service mutations were used.

## P1 — Cleanup can be reported confirmed while a late remote upload remains undeleted

Evidence: `crates/adt-core/src/external.rs:746` merges late correlations before processing observations; `:779` recalculates `cleanup_confirmed` only for Deleted/Cancelled observations; the invalidated-operation branch at `:861–862` only sets `cleanup_requested`. `cleanup_complete` at `:1424–1447` examines known correlations but ignores source-bearing commands still dispatching/uncertain. The adopted AX-03 contract requires honest separately observable cleanup after revocation.

Trigger and reproducer for the integration owner: admit a two-source UAR upload. Let document A return its identity; let the peer accept B but delay B's response. Revoke evidence or call cleanup while B is in flight. Confirm deletion of A. The known-target-only calculation can now set `cleanup_confirmed=true` despite B's unresolved write. Release B's valid 202 response afterward. Its new document correlation is accepted, but the flag remains true with no deletion receipt for B. Both delayed receipt and local cleanup are ordinary supported operations; malicious input is unnecessary. The remote peer controls response timing.

Consequence: the durable operation and metadata-only MCP/REST responses certify cleanup while revoked content remains remotely stored. This persists across restart because the stale boolean is serialized. The failure is about the live mapped copy, independent of the explicitly disclosed remote-history limitation.

Smallest correction: derive cleanup completion after every correlation/receipt change, and withhold completion while a potentially accepted source-bearing write lacks a resolved outcome/mapping. A late correlation must invalidate any earlier completion until its own cleanup is confirmed. Preserve honest uncertainty when the remote identity cannot be recovered.

## P2 — Unexpected successful write statuses are recorded as definite failure

Evidence: `crates/adt-adapters/src/http.rs:243–248` sets uncertainty for an unexpected status only when it is 5xx or 408. `crates/adt-server/src/execution.rs:323–340` converts every other such response to Failed; upload supplies no correlation on that branch. The adopted AX-05 contract requires durable uncertainty for possibly accepted requests and truthful remote receipts.

Trigger and reproducer for the integration owner: have the synthetic peer accept/store an upload, but respond 201 instead of the required 202, or accept a task and respond 202 instead of required 201. The response is rejected correctly as a protocol mismatch, but `uncertain=false` makes the durable operation Failed even though an HTTP success explicitly allows the side effect to have happened. No credentials or arbitrary destination control are needed; the peer controls the status.

Consequence: operators see a definite failure rather than an unresolved remote write, and an accepted upload may have no cleanup mapping. The current single-command claim prevents automatic replay of that command; this finding does not claim a demonstrated automatic retry.

Smallest correction: classify unexpected 2xx write responses as uncertain (and any other status whose no-effect meaning is not established by the adapter contract). Only classify a write as definitely rejected when the protocol supplies that guarantee. Preserve the one-dispatch rule.

## P2 — Reconciliation drops the configured generation member check

Evidence: initial admission validates `attempt.member_id == request.member_id` in `crates/adt-adapters/src/uar.rs:660–663`; subsequent `check_attempt` at `:674–681` only validates that member/run IDs are syntactically nonempty while checking other identities. The poll path at `:703–737` does not restore the member comparison. `crates/adt-server/src/execution.rs:679–685` retains only the attempt ID, and `:854–861` passes the returned attempt straight to output validation. The execution grant explicitly selects `uar_member_id`, and AX-02 requires mismatched attempt identities never to publish.

Trigger and reproducer for the integration owner: admit generation for configured member M and receive a queued attempt A. On later reconciliation return A with the same owner/workspace/team/task/attempt IDs but member N, a valid succeeded/confirmed state, and schema-valid output citing the approved context. Both the adapter and host accept that response and can publish it. Restart does not restore the lost member check. The peer controls the response fields.

Consequence: an output attributed to a different execution member passes the boundary that explicitly selected M. This is a receipt-integrity defect, not a demonstrated cross-profile data disclosure. The run ID is likewise not retained for immutable correlation, although a member mismatch alone suffices to reproduce this finding.

Smallest correction: retain the admitted execution identity and compare it during polling/cancellation, including the configured/admitted member and observed run identity where the upstream contract defines it as immutable. Reject mismatches before accepting output or cleanup receipts.

THE UNCOMFORTABLE THING: Revocation can remove every local private payload correctly and still leave the service reporting successful cleanup while an already accepted remote upload arrives late. A clean local snapshot and a successful deletion receipt for the first document do not prove the second remote copy was removed.

## Review evidence and limits

- Read the selected team routing, security-reviewer role, artifact-critic instructions, and `.agents/skills/adt-security-review/SKILL.md`. Inspected core lifecycle, bounded HTTP, UAR/memory clients, REST/MCP integration, discovery authorization, and the compiled-helper source.
- `git diff --stat c0e20d59c5b53196afb6adb0096ea1d75dbd3a01` exited 0. `git status --short -- crates/adt-core/src/external.rs crates/adt-adapters/src/http.rs crates/adt-adapters/src/uar.rs crates/adt-server/src/execution.rs` exited 0 and listed all four files as untracked; they were read directly, not omitted from review because they are absent from the tracked diff.
- `prometheus kbd status --json` exited 1 with `Error: I/O error: Operation not permitted (os error 1)`. Canonical runtime phase could not be independently read; no workflow state was changed.
- These are source-traced defects with integration reproduction recipes, not executed test results. The integrator owns the sole production boundary gate. Native Windows/Linux execution, live UAR/SurrealDB compatibility, and race reproductions remain unverified by this reviewer.
- Changed only this requested report. No unsolicited production changes or guards were added. The three recommended guards trace respectively to the observed lifecycle race, ambiguous accepted HTTP writes, and an untrusted remote receipt identity boundary.
- Next owner: integrator and owning core/HTTP/UAR/server specialists. Perform one batched correction, then return the changed artifacts and actual boundary evidence for the single confirmation review.
