# Audit retention on deletion — boundary and independent review

Continuation-3 started at canonical revision 209, 2026-10-27T12:14:05.878326Z, with an
allowance of 60 minutes (ending 13:14:05Z) and one repair round. The owner approved plan
revision 2 with Q1 = yes (keep the final grant) and Q2 = yes (rollback is out of scope).
Synthetic data only. The private corpus was not read.

## Delta between plan and delivery

The production set matched the plan:

- `Tombstone` gained `permission_history` (omitted when empty) and `final_permissions`
  (omitted when `None`). Both fields are defaulted.
- `delete_evidence` moves the history to the tombstone and sets the final grant. Nothing
  else from `input` is copied.

Tests:

- The core deletion test now covers an edited source and a never-edited source, reopens the
  store, checks the tombstone structurally, and searches the whole file for the body text.
- The server test adds a real HTTP edit with a unique authority marker, then deletes,
  restarts, and checks the tombstone structurally.

Specs and docs:

- A MODIFIED delta for `author-evidence` "Revocation and invalidation".
- An updated deletion paragraph in `docs/storage/composition.md`.

The first boundary run passed. The independent critic still found gaps, and the one repair
round addressed them:

- A test that tombstones in the old format load and are not rewritten. Before this, it was
  only argued.
- Spec and doc wording made precise. The earlier text said "no evidence input field" while
  the tombstone keeps `input.permissions`, and the scenario claimed more than the tests
  check.
- The plan status updated to match the delivered state.

The repair budget for this continuation is now used up.

## Boundary evidence

| Run | Receipt | Window (UTC) | Result |
|---|---|---|---|
| Production set | `verification/2026-10-27T12-19-56.675Z` | 12:19:56–12:26:03 | 11/11 gates pass; cargo 81/0/1; browser 10/10 |
| After repair | `verification/2026-10-27T12-36-21.183Z` | 12:36:19–12:43:09 | 11/11 gates pass; cargo 82/0/1; browser 10/10 |

Command: `RUST_TEST_THREADS=1 npm --prefix apps/admin run verify:service`. Managed OpenSpec
1.15.0 `validate article-composition --strict` reported the change valid after the
production set and after the wording repair (12:36:45Z).

## Critic dispositions

| Severity | Finding | Disposition |
|---|---|---|
| MEDIUM | Loading old-format tombstones was untested | Fixed: `tombstones_written_before_audit_retention_still_load_and_stay_unchanged` |
| MEDIUM | Plan status contradicted the delivered state | Fixed |
| LOW | Spec and doc wording imprecise or overclaiming | Fixed |
| LOW | The field-absence loops cannot fail (structural guard only) | Kept as a regression guard; the whole-file body search is the real check |
| LOW | Retained history is never freed (unbounded, 64 MiB state cap) | Not fixed; no observed failure; history cap remains a separate decision |
| Not checked | Whether `external.rs` operation records or invalidated articles keep non-text input fields of a deleted source | Unverified |

## Remaining risk

**Authorization-basis text now outlives deletion.** Operator-entered authorization-basis
text (up to 4 KiB) is kept permanently for every deleted source, including sources that
were never edited. Before this change that text was erased on deletion. If an operator
pastes a quote from the source into that field, the quote outlives the deletion, and
nothing detects or warns about it at the point of entry. The risk is disclosed in the spec
and the storage doc but not mitigated in the UI. This is the owner-approved trade-off
(authorization-basis text treated as operator audit metadata).

## Not verified

- Rollback to older binaries is out of scope, and is documented as a one-way format change.
- Windows and remote execution.
- Live provider behaviour and author voice acceptance.
- The `external.rs` question above.
