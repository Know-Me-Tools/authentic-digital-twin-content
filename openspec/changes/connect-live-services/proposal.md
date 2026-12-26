# Connect live services

## Why

The service has remote clients, but they refuse the services its operator runs: SurrealDB 4.0.1, a UAR 1.4 release candidate on plain-HTTP loopback, and EdgeQuake, which has settings but no client.

## What Changes

- Accept stable SurrealDB 4.x releases from 4.0.1. Refuse 3.x, 5.x and prereleases. **BREAKING:** a configuration that expects 3.3.0 no longer validates.
- Add a `local_loopback` HTTP mode: HTTPS to any host, plain HTTP only to a numeric loopback address.
- Let UAR document operations run without a team or the team execution capability. Generation still needs both.
- Add an EdgeQuake client for upload, status, query and delete in one workspace per profile.

## Capabilities

### Modified Capabilities
- adapter-execution: version range, document-only UAR operations, EdgeQuake operations.
- knowledge-projections: version boundary, local HTTP boundary.

## Impact

adt-core, adt-adapters, adt-server, documentation. No new dependency, database migration or change to UAR, EdgeQuake or the shared memory service. An older binary cannot open a store that contains an EdgeQuake operation.
