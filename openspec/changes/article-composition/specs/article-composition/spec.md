## ADDED Requirements

### Requirement: Explicit selected-evidence composition
The host SHALL compose only from the current profile-bound article brief and selected eligible excerpts, under an explicit qualified destination grant. It SHALL exclude held-out/unselected/foreign data, tools, KB retrieval, conversational memory and session history. Composition SHALL be disabled by default and preview SHALL have no external effect.

#### Scenario: Exact preview admission
- **WHEN** an authorized operator confirms a current request hash and destination grant
- **THEN** only that bounded request can be admitted for one dispatch

#### Scenario: Missing source permission
- **WHEN** a selected source lacks the required destination/use permission or the profile is foreign
- **THEN** dispatch is refused before network activity

### Requirement: Durable bounded execution
The host SHALL persist attempt metadata before dispatch, bound requests and responses, avoid automatic retries and preserve uncertain outcomes across restart. It SHALL not retain private source/draft/credential bodies in attempt metadata or MCP replay.

#### Scenario: Interrupted response
- **WHEN** a request may have executed but no complete valid response is confirmed
- **THEN** the attempt remains uncertain and restart does not automatically resend it

### Requirement: Current complete draft result
Only complete structured responses without refusal, truncation or tool calls SHALL enter the existing draft/evaluation/export path. The host SHALL recheck corpus/article identity and source citations, label prose AI-generated, and leave artifact verification and human voice acceptance pending.

#### Scenario: Revoked evidence during inference
- **WHEN** source revocation or revision change occurs before result installation
- **THEN** the stale result is not installed and no revoked derived payload is retained

### Requirement: Explicit admin composition
The existing article workbench SHALL show destination and bounds before an explicit dispatch, expose durable status and uncertainty, and reuse current evaluation/export controls without storing browser bearer credentials.

#### Scenario: Disabled runtime
- **WHEN** no qualified composition grant is configured
- **THEN** local prepare/import/evaluate/export remains available and the UI does not claim generation readiness

### Requirement: Existing evidence permission administration
The trusted host SHALL permit scoped, version-checked permission edits on existing evidence. It SHALL preserve original content and identity, append a permission audit, advance corpus version and invalidate derived articles, external operations and jobs atomically. It SHALL not create a destination grant.

#### Scenario: Existing source permission change
- **WHEN** the operator changes use permissions of an existing source at the current expected version
- **THEN** the updated permissions, append-only audit and new corpus version are visible and old derived work is invalidated without changing original evidence identity

#### Scenario: Stale or foreign edit
- **WHEN** a permission edit supplies a stale expected version or a foreign profile scope
- **THEN** the host refuses it without source, audit, version or derivative mutation

#### Scenario: Retained source with no allowed uses
- **WHEN** collection consent remains true and the operator removes all allowed uses
- **THEN** the source stays collected with its body, hash, authorship, context, review and dataset split unchanged; collection withdrawal instead requires deletion
