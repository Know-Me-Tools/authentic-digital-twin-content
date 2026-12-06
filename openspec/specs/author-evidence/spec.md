# author-evidence Specification

## Purpose
Manage reusable author profiles and permissioned evidence while preserving authorship, source lineage, isolation and revocation across derived work.

## Requirements

### Requirement: Explicit authorized profile
The system SHALL require verified tenant and profile authorization for every profile, evidence, job and derived-artifact operation. It MUST NOT create or select a bundled reference author implicitly.

#### Scenario: Two isolated profiles
- **WHEN** a principal authorized for profile A requests profile B evidence
- **THEN** access is refused without returning profile B contents

#### Scenario: New author onboarding
- **WHEN** an administrator creates a synthetic author profile
- **THEN** it has its own identity and empty evidence inventory without copied Travis rules or samples

### Requirement: Provenance and permitted use
Evidence SHALL retain exact submitted text and content hash, source identity, authorship classification, context/channel/audience/time, explicit consent and allowed uses. Unknown attribution or time MUST remain unknown. AI output, quotations and derived annotations MUST remain distinguishable from original author evidence.

#### Scenario: Missing consent
- **WHEN** evidence is submitted without explicit consent and source authority
- **THEN** the request fails without persisting a partial source

#### Scenario: Exact source preservation
- **WHEN** authorized text containing original punctuation is submitted
- **THEN** stored UTF-8 bytes and the returned SHA-256 match the submitted text

### Requirement: Profile-local idempotency and versioning
Repeated identical source/content ingestion SHALL reuse the profile-local evidence record. Changed source bytes SHALL create a distinguishable version. Corpus changes SHALL advance the profile version and invalidate dependent results.

#### Scenario: Repeat source
- **WHEN** the same profile submits the same source identity and content twice
- **THEN** one eligible source is counted and the second response identifies reuse

### Requirement: Held-out evaluation boundaries
The system SHALL preserve a held-out assignment and exclude held-out, AI, quoted and uncertain material from original training-sample counts. Voice acceptance SHALL remain a human verdict independent of structural validation.

#### Scenario: Generated held-out input
- **WHEN** AI-generated or held-out evidence is present
- **THEN** it does not increase original training-sample eligibility or imply author acceptance

### Requirement: Revocation and invalidation
Deleting evidence SHALL durably revoke active use, remove canonical source payload, advance corpus version and invalidate dependent artifacts/jobs. It SHALL preserve only non-content audit metadata and report remote cleanup separately until verified.

#### Scenario: Delete during rebuild
- **WHEN** evidence is removed while a job targets its earlier corpus version
- **THEN** the job cannot publish a valid result containing that source

#### Scenario: Repeat deletion
- **WHEN** a previously revoked source is deleted again
- **THEN** the operation remains idempotent and does not resurrect content
