# Bounded repair plan — permission audit survives source deletion

Status: **executed under continuation-3** (canonical start revision 209,
2026-10-27T12:14:05.878326Z; 60 minutes; one repair round). The owner approved
revision 2 with Q1 = yes (keep the final grant) and Q2 = yes (rollback out of scope).
Results are in `reviews/audit-retention.md`. The rest of this file is the plan as
approved, kept unchanged as history.

Owner decision: `article-composition-audit-retention-on-deletion` (canonical revision 208).
Revision 2 addresses an independent plan critique; the findings are listed at the end.

## Requirement

Deleting an evidence source keeps its permission audit on the revocation tombstone. The
tombstone holds **no source text**: no body, no reviewed-span content, no context
narrative. Permissions are not source text. This clarifies AC-05 "retain provenance and
permission audit". No acceptance criterion is removed, and adoption `fdf749ec` is unchanged.

**One owner question is open (Q1).** Does "permission audit" include the standing grant in
force at deletion: consent, allowed uses, authorization basis?
- History entries exist only when permissions change (`store.rs:330-336`). New evidence
  starts with an empty history (`store.rs:291`).
- A source added and later deleted without an edit, the common case, would therefore
  retain nothing about the permissions it was held under.
- **Recommended answer: yes.** The plan below assumes yes. If the answer is no, drop step
  1b and the related assertions.

## Current behaviour (read at revision 207–208)

- `Store::delete_evidence` (`store.rs:370-425`) removes the `Evidence` record (around line
  392). The tombstone keeps `evidence_id`, `profile_id`, `tenant_id`, `content_sha256`,
  `revoked_by` and the receipt. `permission_history` and `input.permissions` are discarded.
- REST (`rest.rs:185`) and MCP (`mcp.rs:105`) both call this single site. No other code path
  deletes evidence or profiles, and nothing compacts state.
- `Tombstone` is private and uses `#[serde(deny_unknown_fields)]`, and nothing exposes it
  for reading. `validate_state` only uses `tombstones.contains_key`, and tombstones are not
  part of the article corpus hash.
- The canonical spec `openspec/specs/author-evidence/spec.md` ("Revocation and
  invalidation") says deletion "SHALL preserve only non-content audit metadata".
- The core test `permission_noop_withdrawal_and_deletion_preserve_exact_audit_semantics`
  (`composition.rs:715-795`) asserts the audit is erased. It uses one source, which is
  edited, and never reopens the store after deletion.

## Change set (one coherent production set)

1. `store.rs` `Tombstone`, both fields with
   `#[serde(default, skip_serializing_if = ...)]`:
   - a. `permission_history: Vec<EvidencePermissionChange>`, skipped when empty;
   - b. `final_permissions: Option<EvidencePermissions>`, skipped when `None`. This field
     depends on Q1 being yes.
2. `delete_evidence`: move `evidence.permission_history` into the tombstone and set
   `final_permissions = Some(evidence.input.permissions)`. Copy nothing else from `input`.
   Leave unchanged: the idempotent re-delete early return, invalidation, version advance
   and the receipt.
3. Core test (rework the existing test; add a second source):
   - Source A is edited and then deleted. Drop and reopen the store. Assert structurally:
     - `snapshot["tombstones"][A]["permission_history"]` equals the serialized history from
       before deletion (it includes `SYNTHETIC-PERMISSION-AUDIT-ONLY`);
     - `final_permissions` equals the last `updated`.
   - Source B is never edited, then deleted. Assert there is no `permission_history` key, and
     that `final_permissions` equals B's ingested permissions.
   - Assert `SYNTHETIC-LOCAL-SOURCE` and both sources' text appear nowhere in `state.json`.
   - Keep the re-delete assertion as a regression guard only. It cannot detect this defect.
4. Server test (`crates/adt-server/tests/composition.rs`, deletion section around line
   1153):
   - give the deleted source a **unique** authority marker (the fixtures share
     "Synthetic test fixture");
   - restart the server, then index `tombstones[<id>]` structurally for `permission_history`
     and `final_permissions`;
   - assert the body is absent.
   No new routes.
5. Specs and docs:
   - Add a MODIFIED delta for `author-evidence` "Revocation and invalidation" under
     `openspec/changes/article-composition/specs/author-evidence/spec.md`. It should state:
     - the tombstone retains the permission audit and the final grant;
     - the operator-entered authorization basis is retained metadata;
     - source content is not retained.
   - Update the deletion paragraph in `docs/storage/composition.md` (around line 96).
   - Run managed OpenSpec `validate article-composition --strict`.

## Compatibility

- **Forward:** existing `state.json` files load (`serde(default)`). Tombstones with no
  audit stay byte-identical (`skip_serializing_if`). No corpus hash is affected.
- **Rollback is not supported.** After this change, a binary from before the change fails
  to open any store that holds a tombstone with these fields, because of
  `deny_unknown_fields` (`store.rs:141`, generic `Error::Storage`). The change is a one-way
  additive format change, with no schema version bump. **Owner confirmation requested
  (Q2):** is rollback out of scope? If rollback must be supported, this plan needs a
  versioned migration instead and the allowance below is not enough.

## Explicitly out of scope

- No read path. The retained audit is local storage only, because the requirement is
  "survive", not "be readable". A REST or admin view is a separate decision.
- No new validation of tombstones in `validate_state`; there is no observed failure.
- Other review findings stay unchanged: no-op ordering, error wording, persisting on a
  no-op, the unbounded history size, the edit form's initial state.
- `external.rs` private clearing has not been checked for copies of permissions. It is
  listed as unverified, not changed.

## Verification at the boundary

1. One run of `RUST_TEST_THREADS=1 npm --prefix apps/admin run verify:service` (11 gates,
   synthetic and loopback only, about 5 minutes).
2. Managed OpenSpec strict validation.
3. Independent `artifact-critic` review of the diff and the specs, without generation
   history.
4. Canonical `prometheus kbd decision record`, a session-log entry, and a gotcha if one
   arises.

## Requested allowance

- **60 minutes** from a newly recorded canonical continuation-start event. The plan's
  first draft said 45. Two gate runs, OpenSpec validation, a critic review and recording
  all have to fit, and a critic finding after the repair round would otherwise leave no
  time.
- **At most 1 consolidated repair round** after the first boundary run. The change set
  above is the production set, not a repair round.
- Excluded, as before: live private inference, external evidence transmission, shared UAR
  changes or restarts, new services, credential or security changes,
  push/PR/deploy/publication, and automatic retry of uncertain outcomes.

## Risks

- **Retained authorization text could contain source content.** The audit's
  `source_authority` values are operator free text (up to 4 KiB each) and persist after
  deletion. The base spec's "non-content audit metadata" is amended to cover them. If an
  operator pasted source content into the authorization basis, that text survives deletion,
  and this repair cannot detect it.
- **Earlier deletions are unrecoverable.** Tombstones written before this change lost their
  audit, and nothing can bring it back.

## Plan critique dispositions (revision 2)

| Severity | Finding | Disposition |
|---|---|---|
| HIGH | Never-edited sources keep no grant; "no source text" had been widened to "no `EvidenceInput` fields" | Steps 1b and 2 add `final_permissions`, pending Q1 |
| MEDIUM | The canonical deletion rule lives in `author-evidence` | Step 5 adds a MODIFIED delta |
| MEDIUM | The server assertion could pass on a shared fixture string | Step 4 uses a unique marker and a structural index |
| MEDIUM | Rollback breaks the store | Compatibility section; Q2 |
| LOW | The re-delete assertion cannot fail for this defect | Kept as a regression guard only |
| LOW | The test needed a second source and a reopen | Step 3 |
| — | 45 minutes too tight | Raised to 60 |
