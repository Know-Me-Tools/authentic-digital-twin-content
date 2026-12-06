# AC-05 post-repair boundary and independent review

Continuation: `article-composition-permission-continuation-2-start` (canonical revision 205,
2026-10-27T11:26:24.136945Z; 60 minutes; at most 1 new consolidated repair round).
Adoption `contract-adoption-article-composition-fdf749ec` unchanged. The digest was
re-derived under the contract's declared `jq -S -c` normalization and matched.

## Delta between plan and delivery

The evidence_snapshot concurrency correction was already in place from the previous
continuation. The first boundary run in this continuation
(`verification/2026-10-27T11-28-38.401Z`) **failed at cargo-format** on the two repair test
files. cargo-integration had passed by then. The runner stops at the first failure, so
browser integration and the later gates did not run.

An independent artifact-critic, given only the artifact and the contract, found a HIGH
defect that the passing tests could not catch:

- Adding `Evidence.permission_history` changed how unedited evidence serializes.
- Article corpus hashes are taken over the serialized Evidence.
- So a store written at 701775a with an active article would fail `validate_state` on open.
- The existing "legacy" test built its article under the new code and never reproduced a
  legacy hash.

The one permitted repair round was used for all of the following, applied together:

- `models.rs`: `permission_history` now has `skip_serializing_if = "Vec::is_empty"`. Unedited
  evidence serializes exactly as it did before the field existed. `permission_history` was
  the only field added to `Evidence`.
- Core test `prior_evidence_snapshot_without_permission_history_remains_readable` now
  asserts the actual invariant: unedited evidence persists with no key, and a store with an
  active Prepared article reopens.
- New core test `withdrawn_generation_source_is_refused_for_fresh_work_until_re_permissioned`:
  - the server refuses prepare after generation is withdrawn;
  - no bytes change on that refusal;
  - fresh work after re-permission binds to the current version.
- `cargo fmt --all` applied. It changed formatting only and left `store.rs` byte-identical.

## Boundary evidence (post-repair)

Receipt `verification/2026-10-27T11-38-09.586Z/receipt.json`. Command:
`RUST_TEST_THREADS=1 npm --prefix apps/admin run verify:service`, run from 11:38:09Z to
11:43:04Z, exit 0. All 11 gates passed: discovery-build, admin-build, cargo-integration,
cargo-format, cargo-clippy (`-D warnings`), browser-integration, portable-build,
team-compile, team-bundle, portable-integration and diff-whitespace.

- Cargo: 81 passed, 0 failed, 1 ignored.
- Browser: 10 tests, 10 passed.
- Managed OpenSpec 1.15.0 `validate article-composition --strict`: valid.

All data was synthetic. The data root was temporary, the server was loopback only, and the
provider was a deterministic loopback fixture.

## Critic findings and dispositions

| Severity | Finding | Disposition |
|---|---|---|
| HIGH | An existing store with an active article fails to open (corpus hash mismatch) | Fixed in the repair round; covered by the revised test |
| MEDIUM | Deleting a source erases its permission audit, and a test asserts the erasure | **Owner decision needed**: should the audit survive revocation, or is erasure intended privacy behaviour? Left unchanged |
| MEDIUM | No server test showed fresh work refusing a withdrawn source | Fixed: new core test |
| LOW–MED | The no-op check compares an ordered list and allows duplicates, so an API caller can create equivalent revisions | Not fixed. The UI preserves order. Owner can decide whether to normalize |
| LOW | Concurrency HTTP test is non-forcing | Not fixed. The guarantee is structural (one guard). The test is weak evidence |
| LOW | A 400 is shown as "could not be confirmed" and the edit is discarded | Not fixed. Wording only, and there is no retry |
| LOW | A no-op edit still persists identical bytes | Not fixed |
| LOW | Permission history is unbounded | Not fixed |
| Ambiguity | The oracle says controls "start unchecked", but the edit form shows current uses | **Owner decision needed**: does the oracle cover the edit form? |

## Not verified

- Upgrade compatibility is shown by an invariant test (key absent; reopen with an active
  article). It was not shown by opening a store actually written by 701775a.
- Windows and remote execution were not run.
- Live provider qualification, private transmission, real generation and author voice
  acceptance remain separate pending gates. They are not implied here.
