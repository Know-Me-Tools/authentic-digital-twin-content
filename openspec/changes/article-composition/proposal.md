# Bounded article composition

## Why

The article workbench can prepare, import, evaluate and export but cannot turn a selected evidence packet into a draft. Shared UAR agents are not currently qualified for selected-evidence-only composition. A local host integration can implement the request/result lifecycle without changing those agents or sending private material during development.

## What Changes

- Add disabled-default stateless composition configuration, request preview and explicit profile-scoped dispatch.
- Bind attempts to exact request/corpus/article identity and preserve uncertain outcomes without automatic retry.
- Accept only complete structured AI drafts into existing evaluation/export behavior.
- Add an existing-design admin path and one consolidated local acceptance boundary.

## Capabilities

### New Capabilities
- article-composition: bounded selected-evidence composition admission, request and result lifecycle.

### Modified Capabilities
- article-workflow: accept a verified composition result through the existing draft/evaluation/export contract.

## Impact

Existing adt-core, adt-adapters, adt-server and React admin. No dependency additions planned. No shared UAR mutations, server installation, live inference approval, publication or new private corpus. A passing synthetic provider test does not establish actual model suitability.
