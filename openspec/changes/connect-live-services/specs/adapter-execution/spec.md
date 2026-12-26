## MODIFIED Requirements

### Requirement: Exact remote database compatibility
The memory adapter SHALL observe a stable SurrealDB 4.x release, at least 4.0.1 and at least the configured minimum, before any projection. It SHALL NOT migrate a database or substitute embedded storage.

#### Scenario: Unsupported observed version
- **WHEN** the server reports 3.3.0, 5.0.0 or a prerelease
- **THEN** no projection write occurs and compatibility is unavailable

## ADDED Requirements

### Requirement: UAR document operations without a team
UAR document operations SHALL verify the exact version, instance, owner, placement capability and knowledge base. They SHALL NOT require a team or the team execution capability. Generation SHALL require both.

#### Scenario: Instance without team execution
- **WHEN** the bound instance does not advertise team execution
- **THEN** an authorized upload can complete and generation creates no task

### Requirement: Workspace-bound EdgeQuake operations
EdgeQuake operations SHALL use one workspace per profile and SHALL stop before sending source text unless the server reports the configured version and refuses the same credential access to another workspace. Deletion SHALL be reported only when this service saw the document before and a later read reports the exact document as missing. One failed deletion SHALL NOT prevent the others.

#### Scenario: Credential not limited to one workspace
- **WHEN** the server lets the credential read another workspace
- **THEN** no source text is sent

#### Scenario: Different server version
- **WHEN** the server reports another version
- **THEN** no source text is sent and the operation can be run again

#### Scenario: Document missing before any deletion
- **WHEN** a document cannot be found and this service never requested its deletion
- **THEN** cleanup stays unconfirmed

#### Scenario: Same text in a second operation
- **WHEN** another operation's copy of the text may still exist
- **THEN** the second operation is refused

#### Scenario: Operator states that the text is gone
- **WHEN** cleanup was requested and the operator confirms absence
- **THEN** the text can be sent again and cleanup stays unconfirmed

#### Scenario: Deletion accepted but not finished
- **WHEN** EdgeQuake accepts a deletion and the document can still be read
- **THEN** cleanup stays unconfirmed

#### Scenario: Unrelated failure labelled as not found
- **WHEN** a read fails with the not-found code but a different message
- **THEN** the document is not reported as deleted
