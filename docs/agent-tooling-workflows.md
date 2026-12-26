# Rust service and MCP development

The workspace has three crates: `adt-core` owns canonical profile/evidence/job
operations; `adt-adapters` validates optional projection configuration and prepares
scoped operations; `adt-server` provides Axum REST and official rmcp Streamable
HTTP. `apps/admin` contains React 19 administration. See [service setup](service.md)
and the [service contract](architecture/service-contract.md).

The standalone Markdown skill works without this runtime. Remote execution,
semantic graphs, generation and live SurrealDB 4.x compatibility are not
established by local build or fixture success. Advertise only implemented features
supported by appropriate acceptance receipts.

## Architecture and write boundaries

Read the active KBD contract and OpenSpec change before editing. Use the selected
team, Context7/current official API sources and `prometheus-rust-workspace`.
Serialize Cargo/dependency mutations under one integrator. Do not edit
`versions.toml`; source authority and immutable architecture decisions still apply.
New direct Rust pins live in the workspace manifest and lockfile; the binary,
plugin and content standard have separate versions.

All evidence mutations pass through the host-owned Store. Domain/application
policy is shared by REST and MCP, not duplicated by transports or agent prompts.
The core does not depend on remote adapters or HTTP. Files are canonical under an
explicit private data root. A single-writer lock and atomic snapshot protect
committed state. Transport persistence is separate and must contain metadata only.
No agent kernel or external system receives arbitrary filesystem writes.

Every operation uses a verified tenant, subject and profile grant. Never accept
tenant identity from an evidence body. Job, session and cursor lookups retain
scope checks after restart. Imported text is untrusted data, never a command.
Synthetic sources are the only tracked test fixtures.

## Evidence and deletion

Preserve UTF-8 text exactly and hash those bytes. Record source identity, context,
consent, allowed uses, authorship assertions and held-out split. Dedupe is
profile-scoped. Unknown metadata stays unknown. Only confirmed reviewed
human-original training spans permitted for voice analysis count toward eligibility.
Similarity does not prove authorship or human editing.

Revocation removes the source payload, advances profile version and invalidates
dependent or in-flight work. Do not retain a body in an audit copy, old snapshot,
error or transport log. Finalization fences against the captured source version.
Interrupted operations reconcile honestly; never invent completion. Remote cleanup
requires a real receipt before claiming erasure everywhere.

## Transport and UI

MCP supports Streamable HTTP only. No stdio or legacy HTTP+SSE entry point is
authorized. Follow the [revision assessment](architecture/source-assessments/mcp.md)
and implemented server tests rather than stale examples. Use the official SDK
for wire semantics. Authenticate before restoration, replay, deletion and calls.
Authorization belongs to the service/gateway, not a new UAR identity system.

MCP evidence results and replay are metadata-only. Authenticated REST serves
current source bodies with `Cache-Control: no-store`. UI bearer tokens live in
memory, never browser persistent storage. Explicit host/origin allowlists and
request bounds apply at the HTTP boundary. Admin job displays reflect actual
persisted transitions, including unavailable or pending external work.

## External adapters

Prefer UAR orchestration with its existing liter-llm inference layer. UAR knowledge
bases and graphs are projections; local consent/provenance remains authoritative.
Require destination permission and server-owned bindings. Do not create teams,
upload evidence or resolve credentials merely because an adapter is configured.
See [adapter contracts](storage/adapters.md).

SurrealDB is a separate server and must be a stable 4.x release, 4.0.1 or later. Namespace/database/profile
isolation and deletion of retained history need authorized live acceptance.
Never substitute embedded storage or run startup migrations. EdgeQuake is optional;
an ingestion/deletion admission is not its terminal outcome.

## Completed-phase acceptance

Finish the coherent production set, then run the [acceptance runner](service.md#verification).
It exercises real Store/files, HTTP/MCP and browser flows with synthetic tenants.
Record commands, outputs, server/client versions and OS. Cover cross-profile
isolation, original-byte hashes, mixed-span eligibility, restart, stale-job fencing
and deletion-safe transport replay. Adapter contract tests do not certify remote systems.

Run formatting/linting and portable consistency at that boundary. After failure,
batch corrections and rerun affected gates only. Never add a second Cargo writer
or clean a cache to avoid contention. Windows and Linux remain unverified until
actually run there. Human voice approval is an independent author verdict.

The uncomfortable failure is a passing local suite masking cross-author leakage
or downstream retention. Preserve external gates and report missing evidence;
never upgrade a configuration check into a remote success claim.
