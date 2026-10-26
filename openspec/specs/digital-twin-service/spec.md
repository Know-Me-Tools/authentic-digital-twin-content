# digital-twin-service Specification

## Purpose
Expose shared profile/evidence operations through an authenticated HTTP service and usable administration interface, with durable observable work and safe replay.

## Requirements

### Requirement: HTTP-only MCP
The service SHALL expose standards-compliant Streamable HTTP MCP and SHALL NOT expose stdio or the obsolete separate-endpoint SSE transport. It SHALL advertise only tested protocol revisions and capabilities.

#### Scenario: MCP operation
- **WHEN** an authorized compatible MCP client discovers tools and calls a profile operation
- **THEN** it receives the same application outcome as the administrative HTTP API

#### Scenario: Unsupported protocol
- **WHEN** a client requests an unsupported revision or legacy transport
- **THEN** the service rejects it without claiming compatibility

### Requirement: Principal-bound recovery
Every MCP request, session restore, replay and teardown SHALL recheck the current verified principal and profile permissions. A session or cursor identifier MUST NOT grant access by itself.

#### Scenario: Foreign replay cursor
- **WHEN** another principal attempts to replay an existing session's events
- **THEN** the service refuses without disclosing the events

### Requirement: Durable jobs and resumable progress
Accepted jobs and ordered progress events SHALL persist before success responses. Restart SHALL preserve inspection and cursor replay. Interrupted execution SHALL become explicitly recoverable, blocked or failed; it MUST NOT fabricate successful completion.

#### Scenario: Process restart
- **WHEN** a service with accepted work restarts and the client supplies its last durable cursor
- **THEN** the client can inspect the same job and subsequent events without duplicate effects

### Requirement: Source-free transport retention
MCP evidence responses and persisted transport/job events SHALL contain source metadata only, never raw text or snippets. Administrative source responses SHALL disable caching. Revoked source content MUST remain unavailable after restart and replay.

#### Scenario: Replay after deletion
- **WHEN** distinctive source text is added/listed through MCP, deleted and the service restarted
- **THEN** replay and transport persistence contain no copy of that text and current evidence inspection does not return it

### Requirement: Administrative workflow
The admin application SHALL support profile creation/selection, evidence consent/provenance entry, evidence inspection/removal, rebuild requests and observable job status. It SHALL provide keyboard-operable controls and visible empty/loading/error states, and SHALL NOT persist bearer secrets in browser storage.

#### Scenario: Full administration flow
- **WHEN** an authorized administrator creates a profile, adds synthetic evidence, requests a rebuild and removes evidence
- **THEN** the displayed versions, evidence eligibility and job states reflect actual service responses

### Requirement: Request boundary enforcement
The service SHALL reject unauthenticated requests, untrusted browser origins and oversized inputs before mutation. Errors and logs MUST NOT expose bearer tokens or source bodies.

#### Scenario: Untrusted origin
- **WHEN** a browser sends a mutation from a non-allowed origin
- **THEN** no profile/evidence/job mutation occurs
