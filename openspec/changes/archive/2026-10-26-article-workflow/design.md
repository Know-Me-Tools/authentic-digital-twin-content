# Design

## Context

See proposal and the canonical phase plan. Existing canonical Store owns permissioned reviewed spans, profile versions, jobs and external operations. New article state extends this same atomic snapshot; independent shadow storage would weaken deletion consistency.

## Goals / Non-Goals

Enable local preparation/import/evaluation/export with remote integrations disabled. Preserve private source boundaries and multi-profile behavior. No language model, automatic evidence collection, semantic graph, UAR activation, publication or human voice certification is added.

## Decisions

Use explicit source selection and exact context match with transparent warnings instead of pretending to implement semantic retrieval. Only eligible original training spans form the packet; held-out material stays in a separate permissioned evaluation view. Structured draft sections and artifact receipts make the owner's problem→mechanism→usable-result requirement inspectable. Imported provenance stays generated/unknown; validation never establishes human contribution. Descriptive held-out metrics plus pending human verdict avoid a fictitious authenticity score.

Use canonical serde-default article state for backward-compatible loading. Every corpus version change clears prior private article payloads and blocks stale export. REST serves no-store content; MCP only exposes metadata/status so transport replay never retains article text. Follow incumbent React profile-keyed state and render plain text; don't execute artifact code.

Exact proposed DTO/route contract and six acceptance scenarios are in .kbd-orchestrator/phases/article-workflow/plan.md. Owners freeze DTO names before parallel transport/UI work. No new libraries are needed.

## Risks / Trade-offs

- Structural completion is weaker than writing quality → label metrics and operator-reported artifact checks, preserve pending author review.
- Prompts differ from public articles → context selection and explicit coverage warnings; no universal author rhetoric.
- User exports cannot be recalled → disclose this limit; revoke current local derived payloads atomically.
- More data in snapshot → use existing bounded atomic persistence and bounded article inputs.

## Migration Plan

Default empty article map loads prior snapshots. Local development only; no deployment/migration or remote schema changes. Preserve original checkout and evidence import. Rollback code must not be used to read newly written article snapshots without first exporting authorized metadata; no automatic rollback is claimed.
