# Existing launch-agent reuse assessment

Date: 2026-10-26. Assessment only; no implementation, network probe, credential lookup, installation, process start/restart, plist edit, load/unload or database operation occurred. Parent owns the next KBD phase and separately assigns any UAR runtime setup to one owner. This assessor must not act as that owner.

## Observed reusable candidates

At 2026-10-26T13:05:36.969Z, read-only `launchctl list` inspection, filtered before output to the four relevant labels, returned:

| Kind | Existing label | Executable | Loaded / PID | Endpoint evidence | Version / health / compatibility |
| --- | --- | --- | --- | --- | --- |
| UAR | `com.prometheus.universal-agent-runtime` | `/Users/gqadonis/.uar/bin/universal-agent-runtime` | Yes / 8088; previous exit status 1 | Plist `--port 1906`; host, scheme and configured path not inferred | UNKNOWN; no binary or HTTP invocation |
| surreal-memory | `ai.prometheus.surreal-memory-native` | `/usr/local/bin/surreal-memory-server` | Yes / 7456; previous exit status 0 | UNKNOWN; no environment values read | UNKNOWN |
| SurrealDB | `ai.prometheus.surrealdb-native` | `/Users/gqadonis/.prometheus/bin/surreal` | Yes / 7460; previous exit status 0 | Whitelisted `--bind=127.0.0.1:28000` argument | UNKNOWN; exact 3.3.0 not established |
| liter-llm | `ai.prometheus.liter-llm-api` | `/Users/gqadonis/.config/liter-llm/liter-llm-api-launch.sh` | Yes / 23926; previous exit status 0 | UNKNOWN; wrapper not executed or read | UNKNOWN |

All four active plists exist under `/Users/gqadonis/Library/LaunchAgents`. Their executables exist. No matching active `.plist` for EdgeQuake was found in the user LaunchAgents directory, `/Library/LaunchAgents` or `/Library/LaunchDaemons`. Backup/deprecated filenames were not treated as installed active candidates. This is not a system-wide claim that EdgeQuake is absent.

UAR's executable file is 232570640 bytes with modification time 2026-09-05T10:30:08.431Z. This metadata does **not** establish version 1.3.0. A loaded PID does not establish healthy HTTP service, available team execution, or that a paused UAR deployment has been resumed. Nothing was resumed by this assessment. The recorded last exit status is a previous launch exit value, not current health.

Plist identity digests (for detecting later changes, never configuration truth):

- UAR: `52a4292ec7214882dd0d1f2eb6abcbac90f14ab1210b65a46f1a3db0b8ca6638`
- surreal-memory: `406f19484cecdb5945a17a017ab3731c6aca45e1d5abb36017f513654b999e8c`
- SurrealDB: `be6a3e40b152d71be82e6c78be610b410d0246519615fc7cee5c779d2d0e7e6e`
- liter-llm: `c9a5c10b15c5ed8d3b66eb85109afd11d631142ad50cceab7ecf7c9f10071f3e`

## What was actually read

- Existing waypoint: `multi-profile-service`, Reflect COMPLETE, generated revision 63. This subagent's unprivileged canonical status lookup was unavailable (exit 1); the integrator owns authoritative transitions.
- Selected `authentic-digital-twin` team and release-engineer instructions; bound `adt-portable-delivery` and `adt-team-operations` skills.
- Current Axum config/REST capability boundary and React `CapabilitiesPanel`; UI protocol and existing `apps/admin/SURFACE.md` preserve the current Operate design.
- Directory entry names, then only selected active plists' `Label`, `Program` and `ProgramArguments` through `plutil -extract`. Argument arrays remained process-local; only executable path and strict whitelisted listen flags were output. `EnvironmentVariables` was not extracted. No credential/config/env files or wrapper scripts were opened.
- `launchctl list` outputs only PID/previous-exit/label columns. The first sandboxed call failed (exit 1), so states remained UNKNOWN. An approved read-only inspection then succeeded (exit 0). No entire service dump or process argument/environment listing was used.

The scratch inspection script `/tmp/adt-inspect-launch-agents.mjs` is assessment tooling, not a shipped implementation. Its initial generic listen-value regex did not capture an equals-form bind argument; the final narrow inspection explicitly handled `--bind=127.0.0.1:28000`. Production tests must include both flag forms.

## Proposed bounded implementation

Release-engineer owns a new `scripts/service/src/discovery.mts`, compiled to shipped `scripts/service/discovery.mjs` using the existing TypeScript 7.0.2 toolchain. Use Node 22 filesystem/process APIs, executable-plus-argument arrays and `shell: false`. No Bash/Python/PowerShell script, shell expansion, chmod or symlink prerequisite.

This is an OS-specific macOS inventory adapter behind a portable interface. On macOS it may call the already installed native `plutil`/`launchctl` read-only interfaces; these are not prerequisites on Windows/Linux, which return `unsupported_platform` and an explicit-configuration route. If the native utilities are absent or inaccessible, report `inspection_unavailable` and preserve manual configuration. The core ADT service must still function.

Separate the pure resolver/redactor from native IO. Inject a directory/plist/launch-state reader into synthetic tests. A real native run accepts no executable names, shell fragments or arbitrary plist paths from an HTTP caller. It uses bounded known directories, exact `.plist` suffixes, relevant label/filename patterns, regular files, symlink rejection, bounded output and strict field allowlists. Never execute the service binary or wrapper to discover its version: even a plausible `--version` can start a service if unsupported.

Candidate fields should be bounded and explicit: opaque candidate ID, kind, launchd domain, label, executable identity, safe endpoint hint, `found`, `running` (`true`/`false`/`unknown`), `health` (`unknown`/`healthy`/`unhealthy`), observed version and source, `compatibility` (`unknown`/`compatible`/`incompatible`), `authorization` (`not_granted`/`granted_for_scope`), discovery timestamp and reasons. Do not collapse these into one ready flag. Never return `ProgramArguments`, environment maps, raw plist text, config paths containing secrets, subprocess stderr or arbitrary endpoint credentials/query strings.

Explicit validated endpoint configuration wins over auto-detection. An explicit stale or incompatible override is an error; do not silently fall back to a different service. Without an override, prefer a detected existing instance only after there is exactly one compatible, healthy, authorized candidate for that integration and profile. A found candidate alone is a suggestion, not an execution binding. Distinct services sharing an endpoint, duplicate labels/domains, or multiple compatible instances are ambiguity, not an arbitrary first-match selection.

Separate inventory from verification and execution. Inventory never issues an HTTP request, resolves credentials, creates a launch agent or changes runtime state. A later permitted verification request uses an allowlisted endpoint and read-only identity/capability/health probes, bounded timeout/body, no redirects or implicit proxies, and no credentials unless that exact destination/scope is authorized. Wrong-service responses on a familiar port are a conflict. Cached state has an observation time; revalidate before use. A running process is not a capability proof. UAR 1.3.0, SurrealDB 3.3.0 and profile-specific binding compatibility are separate checks.

Use the existing explicit per-profile UAR workspace/team/KB and memory gateway/database mappings. Reusing one installed process does not authorize reusing one profile's data partition for another. Discovery must not import credentials from a plist, from another profile or from launchd environment. Shared UAR may be reused through separately verified profile bindings; no standalone liter-llm orchestration choice is introduced. EdgeQuake remains optional and disabled unless explicitly bound and accepted.

## Proposed service/admin contract

The integrator should freeze route/DTO names in the next OpenSpec plan before implementation. Recommended read-only setup route: authenticated host-administration `GET /api/v1/integrations/discovery`. Do not expose host-wide service paths or other tenants' bindings to ordinary profile principals. Add an explicit host-setup permission or an equivalent existing verified gateway capability; `can_create_profiles` alone is not proof of host-administration authority.

The route returns the redacted inventory/resolution report and reasons. The Axum host invokes the shipped Node helper at a server-configured path with bounded JSON parsing; HTTP request data cannot choose helper arguments or filesystem paths. Cache only redacted metadata with an observation timestamp. Server config override remains authoritative. No MCP source/replay payload should contain raw native discovery output or secrets.

Extend the existing Integration status panel without redesign. Show an explicit “Inspect existing services” action, discovery/loading/unavailable/ambiguous states, label/endpoint and distinct status text. Use a separate authorized verification action only when permitted by the host; do not label inventory “connected.” Selection should produce a reviewable configuration/binding choice, never a plist mutation or implicit credential read. Display paused/unavailable UAR as unavailable; no start/restart/install button belongs in this slice. Unsupported platforms receive manual endpoint/reference instructions. The runtime setup owner is responsible for any separately authorized shared UAR installation/start work.

## Finite acceptance gates

1. Synthetic active, stopped, missing, backup-only and malformed plist fixtures; unknown launchctl status must remain UNKNOWN, not stopped.
2. Plain flag and equals-form listen arguments, shell-wrapper executable, missing executable, hostile label/path/argument, symlink and bounded-output cases. Service binary invocation count stays zero.
3. Secret canaries in env maps, argument values, URL userinfo/query, raw stderr and malformed JSON never appear in CLI JSON, HTTP response, logs or admin DOM. Environment values are not extracted by default.
4. Explicit override precedence; rejected override does not fall back. Multiple candidates/duplicate endpoint/port conflict produce ambiguity or conflict. Missing/bad health/version/capability evidence never produces ready/authorized.
5. Two profiles sharing one process but distinct data bindings remain isolated; inventory does not change either binding or credential references.
6. Non-macOS and absent utility tests preserve core service/manual setup; no promise of actual Windows/Linux execution until run there.
7. Real Axum/admin test with injected synthetic native reader: inspect services, view statuses, deny ordinary profile principal, show ambiguity/stale endpoint, and confirm no mutation or network call during inventory. Local fake HTTP peers may test the separately authorized verification transition; those results are not live compatibility evidence.
8. At the completed boundary, independent security/UI review plus source/output consistency. Keep live shared UAR 1.3.0, real memory gateway auth, exact remote DB 3.3.0 and external compatibility NOT RUN until the sole runtime owner supplies authorized evidence.

## Current gaps and next owner

No current candidate is certified reusable yet: health, version, capability and ADT profile authorization are UNKNOWN/not granted. The UAR label points at an existing September binary; no evidence establishes the requested 1.3.0. Memory and liter endpoints were not extracted from environment/config; explicit nonsecret endpoint metadata is needed. SurrealDB bind is local loopback, while the desired shared remote topology still needs an explicit approved mapping; do not equate this local candidate with the target remote database.

The uncomfortable failure is silently connecting to a similarly named old service on a familiar port and reporting success. Identity/version/capability verification must precede execution, and service discovery must not become an alternate secret reader or deployment engine.

Next owner: integrator freezes the plan/DTO and assigns disjoint helper, Axum and admin ownership; the sole runtime setup owner verifies or updates the existing shared UAR under their separate authority. No implementation was performed here.
