# service-discovery Specification

## Purpose

Discover existing installed services without creating duplicates or confusing inventory with verified readiness and authorization.

## Requirements

### Requirement: Reuse existing installed services
Discovery SHALL prefer explicit configuration and otherwise report existing compatible candidates without creating or restarting services. Found, running, healthy, compatible and authorized SHALL remain separate states.

#### Scenario: Multiple launch agents
- **WHEN** multiple plausible candidates or conflicting endpoints are found
- **THEN** discovery reports ambiguity and requires explicit operator selection

### Requirement: Redacted read-only discovery
Discovery SHALL expose only allowlisted nonsecret metadata and SHALL NOT load credentials, execute detected binaries, modify launch agents, or infer authorization from a PID.

#### Scenario: Secret environment values
- **WHEN** a candidate plist contains credential environment values
- **THEN** those values are absent from output and logs

#### Scenario: Unsupported platform
- **WHEN** launch-agent discovery is unavailable
- **THEN** ordinary service operation remains available through explicit configuration
