# Proposal

## Why

The existing skill cannot administer reusable author profiles or enforce evidence provenance, isolation and deletion through a stateful service. The owner requests a multi-profile Axum/React application with HTTP-only MCP and optional remote knowledge integrations, implemented through KBD and the specialist team.

## What Changes

- Add authenticated profile/evidence operations, explicit permissions and attribution, durable jobs and invalidation, with synthetic fixtures.
- Add Axum HTTP endpoints, official Streamable HTTP MCP only, and React 19 administration.
- Add explicit remote-only SurrealDB 3.3.0/memory and optional EdgeQuake integration boundaries; retain file authority and report unverified external capabilities honestly.
- Adopt UAR as the orchestration integration candidate with its existing liter-llm inference layer; keep service authentication outside UAR.
- Update portable author onboarding and profile selection without treating the reference author or generated samples as universal defaults.

## Capabilities

### New Capabilities

- `author-evidence`: scoped profile onboarding, permissioned evidence, provenance, versioning, held-out evaluation and deletion consistency.
- `digital-twin-service`: authenticated HTTP/MCP administration, durable jobs/sessions/progress and React admin behavior.
- `knowledge-projections`: explicit optional UAR, remote memory and GraphRAG adapters with scoped state and observable verification gaps.

### Modified Capabilities

None. OpenSpec capability inventory was empty before this change.

## Impact

New Rust workspace and React application, synthetic integration tests, service configuration examples, and targeted skill/reference updates. Existing private imports, historical author files, license exceptions, native client settings and prior review blockers remain intact. No remote DB writes, private evidence ingestion, deployment, installation of services, publication or push is included. Exact remote compatibility and real author acceptance remain separate evidence gates.
