# adapter-execution Specification

## Purpose

Execute explicitly authorized profile-scoped remote operations with durable provenance, uncertainty and deletion limits.

## Requirements

### Requirement: Explicit executable remote operations
The service SHALL execute configured UAR and memory operations only through a trusted host with profile-specific authority, current evidence permission and durable operation correlation.

#### Scenario: Unknown upload admission
- **WHEN** an upload response is lost after intent was durably recorded
- **THEN** the operation is uncertain and a second upload is not automatically attempted

### Requirement: Generation and deletion provenance
The service SHALL label runtime-generated output as AI-generated, publish only current mapped results, exclude held-out evidence, and report remote cleanup limits.

#### Scenario: Evidence revoked during generation
- **WHEN** source evidence is revoked after admission
- **THEN** local source-bearing results are withheld and mapped cleanup remains separately observable

### Requirement: Exact remote database compatibility
The memory adapter SHALL observe exactly SurrealDB3.3.0 before any projection and SHALL NOT migrate or substitute embedded storage.

#### Scenario: Different observed version
- **WHEN** the remote version differs from3.3.0
- **THEN** no projection write occurs and compatibility is unavailable
