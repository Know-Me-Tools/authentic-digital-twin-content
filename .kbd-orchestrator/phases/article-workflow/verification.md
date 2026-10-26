# Article workflow verification

Boundary: completed production set, local macOS synthetic authors only. 90 distinct tests passed: 63 Rust, nine browser/discovery, 18 portable. This is local workflow acceptance, not live inference or human voice acceptance.

## Commands and observed results

| Command | Observed output | Receipt |
|---|---|---|
| npm --prefix apps/admin run verify:service | Discovery and React TypeScript/Vite builds passed; first 63 Rust tests passed; strict lint found two unused unit expressions and stopped | verification/2026-10-26T23-21-57.169Z/receipt.json and logs |
| cargo test --workspace | 63 passed, zero failed after correction | verification/logs/workspace-final.log |
| cargo clippy --workspace --all-targets -- -D warnings | exit 0 after removing two unused unit expressions | verification/logs/clippy-confirmed.log |
| cargo fmt --all -- --check | exit 0 after formatting the same correction | verification/logs/format-final.log |
| node --test tests/service/admin-browser.test.mjs tests/service/article-browser.test.mjs tests/service/discovery-browser.test.mjs tests/service/discovery.test.mjs | Eight regression tests passed; article test failed at restored textarea label lookup | verification/logs/browser-first.log |
| node --test tests/service/article-browser.test.mjs | 1 passed, zero failed; corrected accessible-name locator and persisted-value assertions, no production change | verification/logs/article-confirmed.log |
| node scripts/portability/build.mjs --check | PASS: TypeScript 7 sources match compiled .mjs hooks | verification/logs/portable-build.log |
| node scripts/team-bundle/compile.mjs --check | PASS: TypeScript 7 installer sources match committed output | verification/logs/team-compile.log |
| node scripts/team-bundle/build.mjs --check | 309 files, 15 skills, six native targets; drift [] and obsolete [] after refreshing one authoring manifest | verification/logs/team-bundle-confirmed.log |
| node --test tests/portability/hooks.test.mjs tests/portability/line-endings.test.mjs tests/team-bundle/installer.test.mjs | 18 passed, zero failed | verification/logs/portable-integration.log |
| git diff --check | exit 0, empty output | verification/logs/whitespace.log |

Exact command timestamps, exits and SHA-256 values are in verification/logs/receipts.ndjson; earlier failed attempts remain evidence. Three repair groups: unused units/formatting, test accessible-name correction, generated bundle hash refresh. No weakened oracle or new feature.

## What the real boundary established

AR-01: real Store/files/HTTP select exact reviewed original training spans with consent, source offsets/hashes and channel/audience reasons; held-out duplicate hashes cannot train. A 2,000-word check and register-unverified status remain explicit.

AR-02: real Axum supports authorized preparation, draft import, evaluation and Markdown/manifest export with remote integrations disabled. Restart preserves current content. Citations must identify a packet span and claim text in a section; no entailment or authorship certification.

AR-03: held-out descriptive metrics require evaluation permission and bind draft/corpus hashes. Service never supplies held-out excerpts through article outputs. Revision replaces evaluation; missing coverage and independence remain unverified.

AR-04: tenant/profile/version failures reject access. Corpus mutation atomically removes dependent private article payloads; revoked source bytes disappear from canonical snapshot. Unrelated active originals remain intact. REST is no-store; MCP exposes metadata only and no private article replay.

AR-05: built React/Chrome/real Axum completes prepare/import/evaluate/download/revise/profile-switch/revoke/stale-clear/sign-out. Desktop and 320px captures were independently inspected. Test covers limited Tab/Shift-Tab/Enter use, not exhaustive keyboard or screen-reader certification. Bearer remains memory-only.

AR-06: portable procedure, templates and tiny fictional worked example preserve authorship labels and fail insufficient-corpus gates. Independent worksheet desk exercise rejects a hypothetical itinerary whose return deadline fails; another unknown necessary condition remains inconclusive. Package installation in isolated temporary destinations passes; this does not install the skill in user clients.

## Limits and uncomfortable result

A polished draft can cite valid spans while misunderstanding them or sounding unlike the author. Text metrics, form completeness and an operator-entered artifact pass cannot settle that. Human voice review, factual entailment, evaluator independence and actual artifact execution remain separate.

No live UAR/provider inference, remote SurrealDB 3.3.0/gateway isolation, optional EdgeQuake, semantic retrieval quality, downstream erasure, Windows/Linux execution, minimum toolchains or full accessibility audit ran. Existing services were inventoried read-only. Official UAR v1.3.0 remains pre-release/verification pending; no service, launch agent, credential or database changed. The earlier missing-start KBD phase remains historically blocked; this phase has actual start receipts.

Final managed OpenSpec, KBD closure and staged secret scan receipts are recorded separately under verification/. Delivery is a local commit and excluded project review copy; no publication.
