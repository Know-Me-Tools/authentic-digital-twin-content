# article-workflow Specification

## Purpose

Prepare attributable, situation-specific article drafts and portable exports while keeping held-out evaluation, human approval and artifact verification honest.

## Requirements

### Requirement: Attributable situational writing packet
The service SHALL prepare a profile/version-bound packet from explicitly selected, consented original training spans permitted for voice analysis and generation. It SHALL preserve source hashes/offsets and context fit, exclude held-out duplicate hashes, and report corpus eligibility gaps without asserting authentic voice.

#### Scenario: Mixed source selection
- **WHEN** selected sources include quoted, AI, unreviewed, held-out or foreign-profile evidence
- **THEN** none becomes original voice evidence and the result reports rejection or missing coverage

### Requirement: Local draft and usable-result contract
The service SHALL support local draft import and export without a remote runtime. It SHALL preserve imported/generated provenance, bind citations to packet spans and draft claims, and record problem, stakes, mechanism and a usable artifact with operator-reported verification. Structural checks SHALL NOT certify factual truth or production readiness.

#### Scenario: Restart and export
- **WHEN** an authorized operator prepares a packet and imports a cited draft with artifact instructions
- **THEN** restart preserves current content and export includes disclosure and source/verification provenance

#### Scenario: Invalid attribution
- **WHEN** a draft cites an unknown packet source or claim absent from the draft
- **THEN** import fails without persisting a partial draft

### Requirement: Separate held-out evaluation
Evaluation SHALL bind the current draft and corpus hashes, use only eligible evaluation-permitted held-out originals, and report missing coverage. The service SHALL NOT supply held-out text in packets, evaluation responses, exports or MCP replay; externally imported text is not certified uncontaminated. Descriptive metrics SHALL NOT set a human voice verdict.

#### Scenario: No permitted held-out samples
- **WHEN** a draft is evaluated without eligible held-out evidence
- **THEN** evaluation reports the gap and human voice acceptance remains pending

### Requirement: Derived article invalidation
Corpus mutation SHALL invalidate prior article versions and atomically clear their private brief, excerpt, draft and evaluation payloads. All article operations SHALL enforce current tenant/profile authorization. MCP article responses SHALL contain metadata only; current REST bodies SHALL disable caching.

#### Scenario: Revocation after draft import
- **WHEN** a source is revoked and the service restarts
- **THEN** stale article bodies cannot be inspected or exported and persisted state/replay contains no dependent private payload

### Requirement: Accessible portable article workflow
The admin and portable skill SHALL guide problem and reader stakes through accessible mechanism to an immediately usable result, with source-context selection and separate evaluation. UI controls SHALL be keyboard-operable and render loading, failure and stale states without storing bearer credentials.

#### Scenario: Synthetic author workflow
- **WHEN** another synthetic author uses the article packet and evaluation template
- **THEN** no bundled author identity is inherited and insufficient evidence and unverified artifact claims remain visible
