# knowledge-projections Specification

## Purpose
Connect explicitly authorized author evidence to optional orchestration, memory and GraphRAG backends without weakening profile isolation or confusing configuration with verified completion.

## Requirements

### Requirement: Optional scoped integrations
Core local profile and evidence administration SHALL work with integrations disabled. Integrations SHALL use server-owned tenant/profile bindings, explicit destination permissions and observable disabled, configured/unverified, unavailable or verified status.

#### Scenario: Unconfigured backend
- **WHEN** an administrator inspects an unconfigured backend
- **THEN** the service reports disabled and local evidence operations remain available

### Requirement: Remote SurrealDB version boundary
Surreal configuration SHALL target remote server version exactly 3.3.0 with explicit namespace/database and credential references. Embedded/file/memory substitutions and automatic shared-database migrations SHALL be forbidden. Configuration alone MUST NOT report tested compatibility.

#### Scenario: Embedded URL
- **WHEN** configuration uses an embedded or memory engine
- **THEN** validation rejects it rather than silently replacing the remote target

#### Scenario: Unverified remote target
- **WHEN** a remote endpoint is configured without an authorized compatibility receipt
- **THEN** capability status remains configured/unverified

### Requirement: UAR orchestration boundary
Agent work SHALL use an explicit UAR binding and correlation identity when enabled. liter-llm SHALL be treated as UAR's inference layer rather than a competing orchestrator. Missing durable execution capabilities SHALL block agent-dependent work without fabricated results.

#### Scenario: UAR unavailable
- **WHEN** extraction or generation requires UAR and no verified authorized binding exists
- **THEN** the service reports unavailable or blocked and produces no claimed agent result

### Requirement: Observable projection completion
Remote admission SHALL remain distinct from indexed/rebuilt/deleted completion. Evidence revocation SHALL immediately invalidate local use while per-backend purge receipts remain pending or failed until confirmed. Optional EdgeQuake SHALL not become a core dependency.

#### Scenario: Accepted remote deletion
- **WHEN** a backend accepts a deletion task without a completion receipt
- **THEN** the administrator sees pending cleanup, not erased-everywhere success

### Requirement: Explicit remote side-effect authorization
Loading configuration or starting the service SHALL NOT automatically install teams, create knowledge bases, transmit source evidence, resolve secret values for probes or migrate shared databases.

#### Scenario: Configuration load
- **WHEN** endpoint and credential reference configuration is loaded
- **THEN** validation and capability inspection occur without remote side effects or credential transmission
