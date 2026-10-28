## MODIFIED Requirements

### Requirement: Revocation and invalidation
Deleting evidence SHALL durably revoke active use, remove canonical source payload, advance corpus version and invalidate dependent artifacts/jobs. It SHALL preserve only non-content audit metadata and report remote cleanup separately until verified. Non-content audit metadata on the revocation tombstone SHALL include the source's permission history and the final permission grant in force at deletion (consent, allowed uses and the operator-entered authorization basis). Apart from that final permission grant, the tombstone SHALL NOT retain any evidence input field, including source text, source identifier, reviewed spans, context, authorship and dataset split. The operator-entered authorization basis is retained as audit metadata, so any source content an operator places in it survives deletion.

#### Scenario: Delete during rebuild
- **WHEN** evidence is removed while a job targets its earlier corpus version
- **THEN** the job cannot publish a valid result containing that source

#### Scenario: Repeat deletion
- **WHEN** a previously revoked source is deleted again
- **THEN** the operation remains idempotent and does not resurrect content

#### Scenario: Permission audit survives deletion
- **WHEN** a source, edited or never edited, is deleted and the store is reopened
- **THEN** its tombstone retains its permission history and final grant, and the source text no longer appears in persisted state
