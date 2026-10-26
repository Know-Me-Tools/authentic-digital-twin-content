# Local multi-profile service

The `multi-profile-service` change adds a local administration slice alongside the portable skill. It is an Axum application with authenticated REST and Streamable HTTP MCP, plus a React 19 admin. Evidence files remain canonical. Optional remote configuration does not activate a connection, upload a source or establish compatibility. Consult the phase verification receipt for observed acceptance results.

## Build and run

Requirements: Rust 1.89 or newer, Node 22.12 or newer, npm, and writable private storage. The lockfiles pin dependencies. The service is separate from the skill/plugin release; installing the Markdown skill does not start a server.

From the checkout root:

```text
npm ci --prefix apps/admin --ignore-scripts
npm --prefix apps/admin run build
cargo build --locked -p adt-server
```

Copy [service.example.json](../config/service.example.json) to a private configuration location. Replace both path placeholders with absolute local paths. `admin_root` points to this checkout's `apps/admin/dist`; `data_root` must be a separate private directory outside the distributable skill. Replace tenant and operator identifiers. Configure a strong operator token through your local secret-management process and store only its lowercase SHA-256 digest in `token_sha256`. The placeholder configuration intentionally fails validation. Do not commit credentials, real source data or an operator configuration.

`profile_ids: ["*"]` grants access to every profile in that principal's tenant. Use explicit profile IDs for a restricted principal; `can_create_profiles` is a separate grant. Requests cannot choose their tenant in a JSON body. Service authentication is a local gateway mechanism, not a production identity provider.

```text
cargo run --locked -p adt-server -- --config /absolute/path/to/private-service.json
```

On Windows, supply an absolute Windows configuration path. Open `http://127.0.0.1:39101/` and enter the operator token. The UI keeps it in memory; reloading requires entering it again. MCP is at `/mcp`, using the same authorization. There is no stdio transport. Keep host and origin allowlists aligned with the selected bind address. Production network exposure, TLS/gateway configuration and deployment are outside this local acceptance slice.

## Operator workflow

1. Create a profile for an explicitly authorized author. There is no default author and no copied Travis substrate.
2. Add source text with source identity, authorship labels, context, permissions and training/held-out split. Preserve original text; unknown dates remain unknown. Adding evidence records the operator's assertions, not independently certified authorship.
3. Review attribution spans before counting original training words. Only confirmed human-original spans with `voice_analysis` permission count. Unreviewed, quoted, AI-generated and held-out text count zero.
4. Request a local rebuild and inspect its durable job events. This rebuild produces an eligibility inventory, not a semantic graph or a voice verdict. Changed evidence invalidates results based on an older profile version.
5. Remove evidence to revoke its local payload and invalidate dependent work. Configured downstream cleanup stays pending until a real purge receipt exists. No remote erasure is claimed by local deletion.

Raw source inspection is authenticated REST with no-store caching. MCP tools and persisted replay return metadata only. This prevents transport history from retaining deleted source bodies. Source text is still sensitive while actively stored; directory backup and host access policy remain the operator's responsibility.

## External integration decision

Use UAR for orchestration with its existing liter-llm inference integration. Keep consent, provenance, profile authorization and deletion policy in this service. The [architecture decision](architecture/decision-multi-profile-service.md) links exact source assessments. Adapter preparation is a local contract; this slice does not execute UAR jobs, generate prose, build a remote graph, migrate SurrealDB or ingest account data.

Shared remote SurrealDB must be exactly 3.3.0. Its namespace/database/profile isolation and full history purge must be proven through authorized live testing. EdgeQuake is optional and does not block local operation. An admitted remote task is not a completed index or deletion. Credentials are references in configuration and are not resolved at startup.

## Verification

After installing the portable compiler dependencies with `npm ci --prefix scripts/portability --ignore-scripts`, regenerate the runner using `node scripts/service/build.mjs`. Its compiled `.mjs` is shipped for ordinary use.

```text
npm --prefix apps/admin run verify:service
```

This runs the finite local acceptance commands serially and writes timestamped logs and a JSON receipt under `.kbd-orchestrator/phases/multi-profile-service/verification/`. It stops at a failed gate. Browser acceptance uses an installed Chrome through Playwright and starts only a temporary local server with synthetic data. It does not download a browser or connect to providers. A successful run does not certify remote systems, Windows/Linux execution on a Mac, or a human author's voice acceptance.

The uncomfortable limitation is that a working local console can look like a completed remote digital twin. Generation, extraction, semantic graphs and downstream erasure remain unavailable or unverified until their actual adapters and evidence gates are completed.
