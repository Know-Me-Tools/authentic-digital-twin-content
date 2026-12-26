## MODIFIED Requirements

### Requirement: Remote SurrealDB version boundary
Surreal configuration SHALL name a minimum stable server version, at least 4.0.1 and below 5.0.0, with explicit namespace/database and credential references. Embedded/file/memory substitutions and automatic shared-database migrations SHALL be forbidden. Configuration alone MUST NOT report tested compatibility.

#### Scenario: Embedded URL
- **WHEN** configuration uses an embedded or memory engine
- **THEN** validation rejects it rather than silently replacing the remote target

#### Scenario: Unverified remote target
- **WHEN** a remote endpoint is configured without an authorized compatibility receipt
- **THEN** capability status remains configured/unverified

## ADDED Requirements

### Requirement: Plain HTTP stays on this machine
The service SHALL send plain HTTP only to a numeric loopback address, and only when the operator selects a loopback mode.

#### Scenario: Plain HTTP to another host
- **WHEN** a plain-HTTP endpoint names any other address or a host name
- **THEN** the client is not created and no request is sent
