VERDICT: sound

All three findings in `security-initial.md` are resolved in the corrected artifacts. No remaining concrete blocker was found in this single batched confirmation. This is a scoped confirmation of those corrections, not certification of a live deployment.

## Confirmed corrections

1. **P1 late-upload cleanup race — resolved.** `crates/adt-core/src/external.rs:1480` now checks unresolved source writes before confirming cleanup. `source_write_resolved` distinguishes dispatched/uncertain writes from mapped, observed outcomes. Every event recalculates cleanup completion at `:1557–1560`; recovery also repairs stale completion at `:1630`. Consequently, a late correlation cannot preserve an obsolete successful-cleanup flag. The real-host test `ax03_late_second_upload_invalidates_cleanup_until_its_delete_receipt` (`crates/adt-server/tests/external.rs:737`) actually delays the second accepted upload, cleans the first, asserts false before and after releasing the delayed response and after process restart, then requires the second deletion before true. Repeated cleanup must remain true without another delete. The inspected peer implementation gates the response after recording the second request (`:231–287`), so this exercises the reported ordering rather than merely mocking a boolean.

2. **P2 unexpected successful write status — resolved.** `crates/adt-adapters/src/http.rs:243–248` now preserves write uncertainty for every unexpected response status; it no longer assumes an undocumented no-effect guarantee. `ax05_accepted_unexpected_success_remains_uncertain_with_one_dispatch` (`crates/adt-server/tests/external.rs:791`) supplies accepted upload status 201, asserts uncertain before and after restart, requires a second execute to return conflict, and asserts exactly one upload. The adapter-level `unexpected_write_statuses_are_uncertain_and_never_replayed` (`crates/adt-adapters/tests/http_client.rs:111`) additionally covers 201, 202, 204, 302, 401, 409, 429 and 500. The real-host scenario is the completion evidence; the transport test supports its broader status coverage.

3. **P2 member/run receipt identity — resolved.** The host now persists the admitted attempt's member and run (`crates/adt-server/src/execution.rs:1220–1230`). `bind_attempt` at `:244–260` requires both durable identities and checks the member against the configured grant before polling or cancellation. `crates/adt-adapters/src/uar.rs:691–695` compares both returned identities; core correlation merging also rejects their replacement (`crates/adt-core/src/external.rs:1403–1409`). `ax02_restart_rejects_changed_admitted_member_or_run` (`crates/adt-server/tests/external.rs:664`) independently changes each identity after restarting the actual server, asserts failed reconciliation and a conflict on result retrieval, and refuses cleanup confirmation. It also checks the durable identities and exactly one admission.

## Observed verification evidence

Read the actual corrected source, fixture handlers, process launch/restart implementation, and assertions—not only reported test counts. `App::start` launches `CARGO_BIN_EXE_adt-server` and calls authenticated HTTP endpoints; the scenarios use concrete outbound clients against local synthetic peers.

The recorded `cargo test --workspace` receipt named `workspace-confirmed` exited **0** at 2026-10-26T14:02:58.045Z. Its log records **55 passed, 0 failed**, plus one deliberately ignored child-process fixture, including **17 real-host external scenarios**. All three named correction scenarios appear individually as `ok`. The same suite records asynchronous cancellation across restart, dropped upload response without repost, and revocation/replay checks. The recursive retained-artifact marker scan at `crates/adt-server/tests/external.rs:892–916` checks original, generated and instruction markers; it is broader than inspecting only `state.json`.

Also inspected the recorded commands `cargo clippy --workspace --all-targets -- -D warnings` and `node --test tests/service/admin-browser.test.mjs tests/service/discovery-browser.test.mjs tests/service/discovery.test.mjs`. Their `clippy-confirmed` and `browser-confirmed` receipts both exit **0**; the browser log records **8 passed, 0 failed**. These are existing integrator executions, not tests rerun by this reviewer.

A read-only Node SHA-256 comparison of those three log files against `verification/logs/receipts.ndjson` returned:

```json
{"name":"clippy-confirmed","exit_code":0,"sha256_matches":true}
{"name":"workspace-confirmed","exit_code":0,"sha256_matches":true}
{"name":"browser-confirmed","exit_code":0,"sha256_matches":true}
```

THE UNCOMFORTABLE THING: An uncorrelated accepted remote upload can still require operator investigation and may not be remotely erasable through the available API. The corrected implementation now preserves uncertainty and withholds cleanup confirmation instead of claiming that this limitation is solved. Synthetic peers do not establish live UAR/SurrealDB compatibility, remote erasure, or native Windows/Linux behavior.

Only this requested confirmation report was added; no production changes, new guards, tests, network calls, credential reads, or service mutations were performed. The production guards reviewed above each trace to one of the initial concrete findings. Initial canonical KBD access was unavailable due to an operating-system permission error; this confirmation makes no new canonical-state claim. No additional review round is requested. Next owner: integrator for final delivery and accurate deployment limitations.
