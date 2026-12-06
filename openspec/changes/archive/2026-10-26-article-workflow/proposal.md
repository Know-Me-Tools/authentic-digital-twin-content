# Proposal

## Why

The owner needs the Digital Twin for usable articles now. Current service can administer evidence and run explicitly configured remote generation, but cannot prepare, review or export an article locally while live UAR qualification is pending.

## What Changes

- Add local source-attributed article packets, draft import, separate held-out evaluation and export.
- Preserve profile/version/consent/deletion fences and source-free MCP metadata.
- Add a small React article workbench and portable problem-to-usable-result writing/evaluation templates.
- Replace rigid rhetorical prescriptions with context-supported options.

## Capabilities

### New Capabilities

- `article-workflow`: locally prepared, attributable article drafts and honest evaluation/export.

### Modified Capabilities

None. Existing evidence isolation and HTTP-only service requirements remain binding.

## Impact

adt-core, authenticated REST/MCP metadata, React admin, portable skill and synthetic tests. No new dependency or live runtime change. The uncomfortable limit: structural checks cannot prove authentic voice, factual truth or production readiness.
