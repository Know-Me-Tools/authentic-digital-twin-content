## MODIFIED Requirements

### Requirement: Local draft and usable-result contract
The service SHALL support local draft import and export without a remote runtime. It SHALL preserve imported/generated provenance, bind citations to packet spans and draft claims, and record problem, stakes, mechanism and a usable artifact with operator-reported verification. Structural checks SHALL NOT certify factual truth or production readiness. A complete current composition result MAY enter this same draft/evaluation/export path; host-observed AI provenance and NotRun artifact verification SHALL override any model-generated claim of human authorship or successful verification.

#### Scenario: Restart and export
- **WHEN** an authorized operator prepares a packet and imports a cited draft with artifact instructions
- **THEN** restart preserves current content and export includes disclosure and source/verification provenance

#### Scenario: Invalid attribution
- **WHEN** a draft cites an unknown packet source or claim absent from the draft
- **THEN** import fails without persisting a partial draft

#### Scenario: Composition result
- **WHEN** a complete validated composition response matches the current admitted attempt and corpus/article version
- **THEN** draft, evaluation and successful attempt metadata commit atomically with AI attribution and artifact verification not_run
