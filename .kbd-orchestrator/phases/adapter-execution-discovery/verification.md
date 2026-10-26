# Adapter execution and discovery verification

Status: PASS for the local production boundary after the bounded correction cycle. Formal KBD closure, final preservation scan and commit are recorded separately. Base implementation is preserved at local commit c0e20d59c5b53196afb6adb0096ea1d75dbd3a01. Remote execution, credentials, runtime setup and live DB testing are not authorized by this gate.

## Observed initial gate

- `npm --prefix apps/admin run verify:service`: discovery compiled-output check PASS; admin TypeScript/Vite build PASS. Cargo stopped on sandbox access to the existing T7 build-cache lock. The original receipt and output remain under verification/2026-10-26T13-41-18.862Z/.
- After approved access to that existing cache, `cargo test --workspace` compiled all crates. Adapter contract tests 8 PASS, memory-client HTTP tests 9 PASS, external core tests 3 PASS, prior core tests 8 PASS plus one child-process fixture intentionally ignored at top level. Six new host tests failed before startup because the synthetic reservation used snake_case instead of the actual camelCase DTO. No new host scenario passed in this attempt. Exact output: verification/logs/cargo-first.log.
- `node --test tests/service/admin-browser.test.mjs tests/service/discovery-browser.test.mjs tests/service/discovery.test.mjs`: 7 PASS, 1 FAIL. Prior real Axum/React/Chrome workflow and six compiled discovery CLI cases passed. Discovery browser asserted focus visibility after pointer/scripted focus; correction uses actual keyboard Tab. Exact output: verification/logs/browser-first.log.

## Independent review and correction boundary

Two fresh native artifact-only reviewers reported concrete findings, retained in review/implementation/security-initial.md and acceptance-initial.md. Corrections cover late/repeated cleanup aggregation, immutable execution identity, asynchronous cancellation reconciliation, uncertain successful-status mismatches, observed accounting metadata, and missing real-host negative controls. Initial reports remain unchanged. Both single confirmation reviews passed; see security-confirmation.md and acceptance-confirmation.md beside them. These findings were resolved through real-host regression assertions, not waived by component tests.

The uncomfortable failure is accepting passing synthetic happy paths while a delayed remote receipt makes local cleanup status false. Confirmation must inspect the negative controls and retained artifact scans, not only counts.

## Explicitly unverified

Live UAR 1.3.0, provider/model execution or quality, shared remote SurrealDB 3.3.0, gateway isolation, optional EdgeQuake, complete downstream erasure, native Windows/Linux execution, minimum supported toolchains and human voice acceptance are NOT RUN. Existing runtime discovery did not enable or contact a service. Source inspection of exact UAR release commit 774469746fee4de99be41dc1cd231857067e4487 is separate source compatibility evidence.

## Final commands and observed results

| Command | Actual output/result | Log under verification/ |
|---|---|---|
| cargo test --workspace | 55 passed, zero failed; one worker fixture ignored at top level and invoked by its parent | logs/workspace-confirmed.log |
| cargo clippy --workspace --all-targets -- -D warnings | exit 0, no warnings | logs/clippy-confirmed.log |
| cargo fmt --all -- --check | exit 0, empty output | logs/format-confirmed.log |
| npm --prefix apps/admin run build | TypeScript/Vite build passed | 2026-10-26T13-41-18.862Z/admin-build.log |
| node --test tests/service/admin-browser.test.mjs tests/service/discovery-browser.test.mjs tests/service/discovery.test.mjs | eight passed, zero failed | logs/browser-confirmed.log |
| node --test tests/portability/hooks.test.mjs tests/portability/line-endings.test.mjs tests/team-bundle/installer.test.mjs | 18 passed, zero failed | logs/portable-confirmed.log |
| node scripts/service-discovery/build.mjs --check | compiled tooling matches sources | logs/discovery-confirmed.log |
| node scripts/portability/build.mjs --check | compiled hooks match sources | logs/portable-build.log |
| node scripts/team-bundle/compile.mjs --check | compiled installer matches sources | logs/team-compile.log |
| node scripts/team-bundle/build.mjs --check | 309 files, 15 skills, six targets; no drift | logs/team-bundle.log |
| OpenSpec validate --specs --strict via supported wrapper | five specifications passed, zero failed | wrapper receipt 2026-10-26T14:11:02.145Z |
| Local guide link check | 12 checked, zero missing | service/MCP/storage guides |
| gitleaks git --staged --redact | no findings, no exclusions; final metadata rescan separately recorded | preservation-audit.json |

Total reported test cases: 81. The Rust total includes a proxy child entrypoint that returns immediately outside its parent's isolated subprocess; the parent performs the actual assertion. Tests ran on macOS with Rust 1.99 and Node 26.5. Timestamped command receipts and hashes are in logs/receipts.ndjson; browser images are in browser/browser-confirmed/.

The portable gate initially exposed an overly broad test assumption that repository-only log attributes must also appear in the distributed skill. The corrected assertion preserves the exact distributable prefix and all manifest/installed-byte checks. Strict lint found narrow conditional/helper/lock-lifetime issues, corrected before the final 55-test run. Failed logs are retained.

## Adopted scenario and OpenSpec mapping

| Scenario | Observed production-path result | Disposition |
|---|---|---|
| AX-01 | Exact approved multipart text, headers, pending-to-indexed restart, dropped/ambiguous response with one POST | PASS |
| AX-02 | Scoped retrieval, exact task/admit revisions/reservation, held-out/revoked rejection, malformed output refusal, immutable run/member, unknown provider/model, visible accounting | PASS |
| AX-03 | Foreign execution sends nothing; delayed second upload prevents premature cleanup; repeated cleanup and asynchronous cancellation reconcile; revoked private bytes absent after restart | PASS |
| AX-04 | Exact 3.3.0 probe, entity projection/reconciliation, mapped graph filtering, wrong version/content/profile refusal | PASS |
| AX-05 | Durable command hashes, no blind replay, no redirect/proxy forwarding, bounded bodies, sanitized errors, state/transport scans including encoded byte arrays | PASS |
| AX-06 | Shipped CLI covers explicit precedence, fresh scoped proposal, ambiguity/conflict/staleness, unsupported platforms and redaction | PASS |
| AX-07 | Real React/Chrome/Axum/helper: explicit inspection, host ACL, separate unknown states, keyboard focus, narrow layout and prior CRUD/rebuild/deletion | PASS |
| AX-08 | Disabled integrations send nothing, local service remains usable, live prerequisites remain explicit | PASS |

Completeness/correctness: five added requirements across adapter-execution and service-discovery map to these scenarios; no removals or renames. All seven task implementations and their final integration work are complete, with canonical completion recorded through guarded transitions. Coherence: explicit host writes, canonical files, UAR orchestration and private projections match the design. Main specs preserve Purpose and requirements from the deltas; strict validation passed all five main specs. Independent confirmation reports contain detailed line-level mappings.

## Limits and additions audit

Native discovery does not produce verified health/authorization receipts or auto-activate bindings. Explicit verified operator configuration remains necessary. Production clients require HTTPS; the existing plain HTTP UAR endpoint needs an authorized TLS gateway or a separately designed local transport policy. Unknown remote IDs need operator reconciliation. Already transmitted bytes and retained UAR team history cannot be recalled by a local tombstone.

No unrequested feature remains. Guards trace to tenant/source/credential boundaries, observed delayed-receipt and preflight-revocation races, uncertain writes, receipt identity, bounded host subprocesses and untrusted remote bodies. No private corpus, real credential, provider request, migration, launch-agent mutation, push, PR or deployment occurred. All 33 prior imported files remain hash-exact and Git-excluded. The earlier phase's missing historical start remains blocked; this phase has valid independent start receipts.
