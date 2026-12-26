# Local multi-profile service

The service combines authenticated Axum REST and Streamable HTTP MCP with a React 19 admin. Evidence files remain canonical. Explicit host operations can execute UAR, memory and EdgeQuake clients; optional configuration alone does not activate a connection, upload a source or establish compatibility. Consult the phase verification receipts for observed acceptance results.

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
5. Edit a source's permissions when its permitted uses change. The text and its review are kept, the change is recorded, and articles built on the earlier version are invalidated.
6. Remove evidence to revoke its local payload and invalidate dependent work. Configured downstream cleanup stays pending until a real purge receipt exists. No remote erasure is claimed by local deletion.

Raw source inspection is authenticated REST with no-store caching. MCP tools and persisted replay return metadata only. This prevents transport history from retaining deleted source bodies. Source text is still sensitive while actively stored; directory backup and host access policy remain the operator's responsibility.

For articles, use the [local writing workflow](article-writing.md): prepare a situation-specific evidence packet, import a draft and usable artifact, inspect its separate evaluation, and export Markdown with provenance. It works with remote integrations disabled. By default it does not run a language model; an operator can enable [one-request composition](storage/composition.md) for a specific profile and destination. It does not certify voice, factual truth or production readiness. The [article API](mcp/article-workflow.md) documents current fields and permissions.

## External integration decision

Use UAR for orchestration with its existing liter-llm inference integration. Keep consent, provenance, profile authorization and deletion policy in this service. The [architecture decision](architecture/decision-multi-profile-service.md) links source assessments. The [executor guide](storage/adapters.md) documents concrete UAR upload, search, task admission, result reconciliation and cleanup, plus memory entity projection and scoped graph reads. These operations require explicit per-profile grants and current evidence permissions. The service does not install teams, migrate SurrealDB or ingest account data automatically.

SurrealDB must be a stable 4.x release, 4.0.1 or later. The memory client probes its actual version before writes; namespace/database/profile isolation requires an authenticated, isolated gateway. EdgeQuake is optional; its client needs a credential limited to the profile's own workspace. An admitted remote task is not a completed index or deletion. Credentials are references in configuration and are not resolved at startup. UAR team history has no complete purge contract: generation requires explicit remote-retention permission and never promises global erasure.

The admin's **Inspect installed services** action is available only to explicitly configured host operators. It inventories existing launch agents without creating, starting or changing services. Found, running, healthy, compatible and authorized remain separate states. See the [discovery guide](../scripts/service-discovery/README.md) for configuration precedence, ambiguity and manual setup. A discovered PID never enables execution. The runtime owner remains responsible for the UAR installation.

To expose inventory, add an optional `discovery` object to the private server configuration with absolute `node_executable` and `helper_path` paths, an `allowed_operators` array of exact `{tenant_id, subject}` pairs, and optional `overrides` containing `{kind, endpoint}`. The helper path points to this checkout's `scripts/service-discovery/discover.mjs`; use the Node executable actually installed on that host. Empty operator grants deny inspection. Ordinary profile creation permission does not grant access to host inventory. Overrides identify existing instances and preserve their configured endpoint paths; they do not activate adapters.

On macOS, do not set `ProcessType` to `Background` in the service's launch agent. It throttles child processes, and the inventory helper can then exceed its 10-second limit. Use `Standard`.

## Verification

After installing the portable compiler dependencies with `npm ci --prefix scripts/portability --ignore-scripts`, regenerate the runner using `node scripts/service/build.mjs`. Its compiled `.mjs` is shipped for ordinary use.

```text
npm --prefix apps/admin run verify:service
```

This runs the finite local acceptance commands serially and writes timestamped logs and a JSON receipt under the canonical active phase's `.kbd-orchestrator/phases/<phase>/verification/` directory. It stops at a failed gate. Rust acceptance starts the real service against synthetic UAR/memory HTTP peers; browser acceptance uses installed Chrome through Playwright and a temporary local server with synthetic data. It does not download a browser or connect to providers. A successful run does not certify remote systems, Windows/Linux execution on a Mac, or a human author's voice acceptance.

The latest recorded full run was on 2026-12-06, on macOS with synthetic data. All 11 gates passed: 83 Rust tests (one more is a helper that its parent test starts), 10 browser and discovery tests, and 18 portability tests. See the [receipt](../.kbd-orchestrator/phases/article-composition/verification/2026-12-06T14-48-06.462Z/receipt.json). The repository's CI does not run this suite. [Status and expected improvements](roadmap.md) lists known defects and remaining gates.

The uncomfortable limitation is that a working executor can look like a verified remote digital twin. Live UAR, SurrealDB and EdgeQuake, provider inference, semantic quality, full downstream erasure and human voice acceptance remain separate unverified gates. Discovery proposes reuse; it does not grant access or change an installed runtime.
