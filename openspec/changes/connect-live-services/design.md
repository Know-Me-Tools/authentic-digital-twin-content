# Design

## Rules

| Rule | Evidence | Excluded or unknown |
|---|---|---|
| Memory writes need an observed SurrealDB at or above the configured minimum, within stable 4.x | Local and cloud servers report 4.0.1 | Version alone does not prove durability or isolation |
| Plain HTTP goes only to a numeric loopback address | UAR advertises `http://127.0.0.1:1906` | Host names, including `localhost`, are refused because they depend on name resolution |
| UAR uploads need the exact version, instance, owner, placement capability and knowledge base | Live capability record of 1.4.0-rc.7 | Generation stays unavailable while the instance does not advertise team execution |
| EdgeQuake calls need the configured server version and a credential that the server limits to the profile's workspace | 0.34.0 returns HTTP 403 for any other workspace; another release may not | The operator confirms that the workspace holds one profile only |
| EdgeQuake deletion is confirmed only if this service saw the document before and a later read reports the exact document as missing | Deletion is asynchronous. A credential for another tenant gets the same message | 0.34.0 removes metadata before its last internal purge. Provider logs and backups are outside this evidence |

## Decisions

**Team is optional.** Upload bindings do not record a team. If they did, adding a team later would change the binding and block cleanup of earlier uploads. Uploads recorded by an earlier version with a team stay usable while owner, workspace and knowledge base are unchanged.

**EdgeQuake error codes are not evidence.** Version 0.34.0 labels every failed tool call `eq/not_found`. The client treats a document as missing only when the message is exactly `Document not found: <id>`.

**The workspace limit is tested, not assumed.** Before each upload, query, status read or cleanup pass the client matches the server version, reads its own workspace and then asks for one it must not reach. If the second read is not refused, it stops. EdgeQuake writes to the credential's workspace, not the one named in the call, so an unrestricted key could put text in a shared workspace.

**Queries return only stored text.** A query sends the operator's words to EdgeQuake. The host returns a passage only if it belongs to the operation's documents and appears in the authorized projection; it counts what it withheld. The query is REST-only, so source text does not enter MCP replay.

**One spelling per workspace.** EdgeQuake resolves `default` and differently cased UUIDs to the same workspace. Configuration accepts only a lowercase UUID, and addresses are normalized before comparison. Two host names for one server cannot be detected.

**One copy of each text.** EdgeQuake deletes its earlier document when the same text arrives again. Identical text is sent once per operation, and a second operation is refused while the first copy may exist.

**The operator can state that text is gone.** A lost or rejected upload has no document ID, so nothing can prove its removal. The statement is recorded separately from deletion receipts, releases the text, and is withdrawn if the document appears later.

**Commands are reused.** Each operation is limited to 256 commands. Waiting reuses one status command and one deletion command per document, so cleanup cannot be refused for that reason.

## Limits

If the response to an upload is lost, the operation stays uncertain and its document ID is unknown. Plain HTTP on this machine trusts whichever program holds the port. Local tests use synthetic peers and do not certify the live services.
