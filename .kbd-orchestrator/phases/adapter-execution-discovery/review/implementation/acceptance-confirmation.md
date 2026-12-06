VERDICT: sound — corrected implementation and observed local synthetic integration boundary; full phase closure remains conditional on the outstanding evidence below.

This is the single batched confirmation of `acceptance-initial.md`. Review examined the corrected production artifacts, actual assertions, and recorded boundary outputs. No production changes, tests, builds, live calls, credential reads, or service operations were performed by this reviewer. Only this report was added.

## Delta from the initial review

| Initial finding | Confirmation evidence | Disposition |
| --- | --- | --- |
| Original run/member lost during reconciliation | `crates/adt-server/src/execution.rs:243-260` binds the persisted member/run; admission records the tuple at `695-703`; polling and cleanup use it at `861` and `1053`. `crates/adt-adapters/src/uar.rs:690-696` rejects a changed tuple. Core merge rejects identity replacement at `external.rs:1403-1408`. The host test at `crates/adt-server/tests/external.rs:664-708` independently changes each field after restart and proves failed publication, result conflict, no confirmed cleanup, and one admission. | CLOSED |
| Repeated cleanup erased confirmation | Core derives confirmation from receipts, targets and unresolved writes on each event (`external.rs:1480-1510`, `1557-1560`) and restores consistency at recovery (`1630-1632`). Host returns a confirmed operation without another delete (`execution.rs:1001-1004`). Host tests at `external.rs:737-787` and `846-863` cover late document mapping, repeated document/entity cleanup, restart and stable delete counts. | CLOSED |
| Delayed cancellation could not reconcile | Polling handles cleanup separately from source-bearing result publication and emits the bound task cancellation receipt (`execution.rs:875-890`). Test at `external.rs:712-733` observes cancellation_requested, restarts, transitions to cancelled, confirms cleanup through reconciliation, and retains exactly one cancel POST even after repeated cleanup. | CLOSED |
| Required host acceptance checks absent | Expanded peer checks bearer/workspace at `external.rs:95-108`, typed command schema/revisions/member/reservation at `161-194`, and exact projected content at `245-252`. Added host cases cover pending/indexed restart, foreign-scope zero outbound requests, dropped response/uncertainty, identity mismatch, malformed output, held-out/revoked denial, graph tampering, delayed cancellation and post-revocation retained-body scan. Concrete transport and memory peers provide additional shared-client negative controls. Actual workspace output reports all 17 host tests passing. | CLOSED for the bounded AX coverage described below; not proof of every upstream failure state |
| Accounting state discarded | `attempt_correlation` retains settled/reserved-unknown and maps unrecognized values to explicit unknown (`execution.rs:1220-1235`). Host restart identity test checks reserved-unknown (`external.rs:681`); core test also retains it on a completed generation. | CLOSED |

No new production blocker was found in these corrections. The confirmation does not replace the earlier report or imply that every possible failure has been tested.

## AX acceptance mapping

PASS here means the defined local synthetic boundary is supported by actual passing production-path tests and the inspected shared collaborators. It does not mean a live UAR/SurrealDB deployment passed.

| Scenario | Disposition | Evidence and practical limit |
| --- | --- | --- |
| AX-01 projected upload/restart | PASS, local synthetic | Exact projected multipart content assertion; pending ingestion → restart → indexed with unchanged command hash and one upload (`external.rs:816-842`); real dropped response remains uncertain after restart with one upload (`919-930`), plus explicit denied repeat execution (`515-534`, `791-812`). The peer is synthetic. |
| AX-02 explicit retrieval/generation | PASS, local synthetic | Real MCP external_execute → concrete search/create/admit → AI-generated no-store REST output (`451-512`); peer enforces bearer/workspace/revisions/reservation and empty artifact selectors; unknown document context excluded; held-out duplicate/revoked evidence denied before outbound dispatch (`989-1003`); run/member restart mismatch and malformed output withheld (`664-708`, `959-985`). Shared no-store middleware is also asserted in the existing service integration test. This does not measure answer grounding quality or voice quality. |
| AX-03 isolation/revocation/cleanup | PASS, local synthetic | Foreign-tenant execution and graph calls leave request count unchanged (`816-831`, `1007-1022`); binding contract tests reject shared team/KB/memory scopes; revoke removes output, then restart and recursive data scan reject original/instruction/output bytes including JSON byte arrays (`537-580`, `866-915`). Core forbids claiming invalidated commands. Delayed and repeated cleanup tests close the prior receipt defects. Complete upstream-history erasure remains explicitly unsupported. |
| AX-04 memory graph | PASS, local synthetic | Host exact-version rejection, create/graph/cleanup, uncertain create reconciliation across restart, and modified mapped-content refusal (`583-622`, `846-863`, `1007-1040`). Nine concrete MemoryClient tests cover gateway assertion/scope, exact reconciliation, version-probe endpoint rules, no gateway credential on DB probe, and wrong version before writes. Graph quality and actual isolated gateway enforcement remain unverified. |
| AX-05 durability/bounds | PASS, local synthetic | Known attempt restart and immutable command-hash continuity; real dropped and unexpected-success upload responses remain uncertain without repost; redirect/oversize/error-body preflight produces exactly one read and zero uploads (`934-955`). Every host child receives synthetic ambient proxy variables (`347-360`); concrete transport tests additionally verify proxy socket receives no connection, chunked bounds, redaction and unexpected status including 409. These tests prove ADT mechanics, not upstream idempotency/revision-conflict semantics. |
| AX-06 discovery | PASS, synthetic inventory | Six compiled CLI tests passed for redaction, configuration precedence, fresh scoped reuse proposal, ambiguity/conflict, unsupported platforms and malformed input. Fixture observations test the resolver; native inventory intentionally leaves health/compatibility/authorization unknown and never activates a runtime. |
| AX-07 admin/regression | PASS, local Chrome | Recorded real Axum/React/compiled-helper browser flow passed authorization, truthful separate states, redaction, ambiguity, failure clearing and 320px layout. Existing profile/evidence/rebuild/revocation browser flow also passed. No duplicate-service startup/install path was added. Native installed-service verification was not exercised. |
| AX-08 disabled/honest claims | PASS, local synthetic | Disabled external admission asserts both zero uploads and zero total peer requests (`external.rs:598-614`); prior local HTTP/MCP/browser suites pass. Docs distinguish configured/unverified, source-backed APIs, runtime checks, permission and retention requirements. Live compatibility and native Windows/Linux execution remain NOT RUN. |

## Observed verification receipts

Read `verification/logs/receipts.ndjson` and the referenced output files. A read-only Node filesystem/SHA-256 audit returned exit 0 and `Receipt hashes match: 17`; every recorded log hash matched. This reviewer did not rerun any gate.

| Recorded command | Actual observed output |
| --- | --- |
| `cargo test --workspace` (`workspace-confirmed`) | exit 0; 55 tests passed across suites, including 17 host scenarios. One pre-existing process fixture is intentionally ignored as a top-level test and invoked by its parent integration test. No failed tests. |
| `cargo clippy --workspace --all-targets -- -D warnings` (`clippy-confirmed`) | exit 0; finished dev profile. |
| `cargo fmt --all -- --check` (`format-confirmed`) | exit 0; empty output. |
| `node --test tests/service/admin-browser.test.mjs tests/service/discovery-browser.test.mjs tests/service/discovery.test.mjs` (`browser-confirmed`) | exit 0; 8 passed, 0 failed; logs identify real Axum/React/Chrome and synthetic inventory. |
| `node scripts/service-discovery/build.mjs --check` | exit 0. |
| `node scripts/portability/build.mjs --check` | exit 0. |
| `node scripts/team-bundle/compile.mjs --check` and `node scripts/team-bundle/build.mjs --check` | both exit 0. |
| `node --test tests/portability/hooks.test.mjs tests/portability/line-endings.test.mjs tests/team-bundle/installer.test.mjs` (`portable-confirmed`) | exit 0; 18 passed, 0 failed. Receipt finished at 2026-10-26T14:05:20.240Z; SHA-256 `4b889f72a6d93a340d450a8abc4462b21f0f6cc7c7dffce423c3dd7dd4995b7e`. |
| `git diff --check` (`whitespace-final`) | exit 0; empty output. |
| `npm --prefix apps/admin run build` (initial consolidated receipt) | exit 0; Vite built 19 transformed modules and the assets subsequently used by the passing browser gate. |
| `gitleaks git --staged --redact --no-banner --report-format json --report-path /tmp/adt-adapter-secret-scan.json` (`verification/preservation-audit.json`) | exit 0; `0 commits scanned; scanned ~894496 bytes (894.50 KB); no leaks found`; empty findings array and no baseline exclusions. Scope is the staged implementation/current verification artifacts before final closure metadata, not historical Git or subsequent files. |

These results supersede the initial failed Cargo/browser/portability observations for the affected corrected artifacts. They do not erase those historical failures.

The portability test adjustment is consistent with the artifact: root `.gitattributes` appends only a checkout verification-log whitespace rule after the exact distributable policy. `tests/team-bundle/installer.test.mjs:47-55` now compares that exact prefix and still checks its manifest digest; subsequent assertions still require every installed native/skill `.gitattributes` to equal the distributable bytes. It no longer claims that checkout-only policy is installed downstream. The completed 18-test rerun includes conflicting attributes, manifest tampering and installed-byte checks, so this is not removal of the distribution-integrity oracle.

## Remaining closure conditions and limits

- The adopted staged secret-scan gate now has a successful actual receipt in `verification/preservation-audit.json`, with the bounded scope shown above. That receipt explicitly requires a rescan after final manifest/closure metadata is staged. The final intended staged set is therefore still PENDING that rescan; this is not an unresolved implementation defect. No scan was attempted by this reviewer.
- Preservation audit records that the first staged whitespace check exited 2 for an extra EOF blank line in seven newly added planning documents. The parent reports those blank lines were normalized; the final staged whitespace receipt remains pending. The earlier passing unstaged `git diff --check` is not substituted for that staged check. The audit also records 33 imported/supplemental files rehashed successfully and a clean original checkout; these are integrator preservation receipts, not checks rerun by this reviewer.
- The parent-owned `verification.md` still records the earlier partial boundary; it must be reconciled with the final receipts and independent reviews before a full phase-complete claim. This confirmation certifies neither canonical KBD closure nor a future commit. Initial canonical-status access was denied by the sandbox; it was not retried or bypassed here.
- UAR 1.3.0 exact Git-source evidence remains separate from execution against a synthetic peer now advertising 1.3.0. No actual shared runtime, model provider, SurrealDB 3.3.0 deployment, authenticated isolation gateway, private corpus, EdgeQuake execution, native Windows/Linux run, minimum toolchain run, or human voice acceptance was verified. Earlier source/API rationale remains valid subject to those limits.
- The gate demonstrates observed mechanics, identity fences and retention handling. It supplies no retrieval-quality metric or semantic graph-quality benchmark. No automatic service reuse/connection is claimed from inventory, and no global erasure claim follows from entity/KB deletion.

THE UNCOMFORTABLE THING: all observed local checks can pass while the separately operated UAR or memory gateway remains incompatible, misconfigured, unavailable, or unauthorized for the intended profile. The corrected code and synthetic peers establish a defensible local implementation boundary; they cannot confer deployment identity, data permission, provider quality, or human authorship.

## Reviewed artifact fingerprints

Read-only SHA-256 snapshots taken during confirmation:

```text
9ae1836f7f56c0f91223bb2880f3e46b2d19992b67c151c81f87ca6934d976ce  crates/adt-server/src/execution.rs
b0d90f0414323b5fae805abb9107b9ba30585fe1698d9eec409f9bcf99f6be09  crates/adt-server/tests/external.rs
215d2e7c56f4934bc17c621bd28d01a774ccd6a46602b870e8dd1bf8fd838d19  crates/adt-core/src/external.rs
9af74dbd22fdc6147dbb6dff94875dd877dd45ceb5c85568f92f038cc8d90b07  crates/adt-adapters/src/uar.rs
60f70ed6d321a69d55a590c101c90b27a66ac27de09b05dd7509903865d3c57f  crates/adt-adapters/src/http.rs
3b40f5f59be09f3345533a24e2f88bd0329d7edb549f693f2323c2c4dacc70d9  tests/team-bundle/installer.test.mjs
```

No unrequested production changes or guards were added by this review. The reviewed identity/cleanup changes directly address the initial observed defects. Outbound bounds and scope checks remain named trust-boundary controls. Next owner: integrator for the final staged rescan/whitespace receipts, evidence summary, and canonical closure. No commit or phase transition is asserted here.
