# Changelog

All notable changes to this project are documented here. The standard is versioned separately — standard version changes are noted under each release.

Format: [Semantic Versioning](https://semver.org/). Standard version is noted where it changes.

---

## [Unreleased]

Work merged to `main` since 2.0.0. No release has been cut. The service results come
from synthetic data on macOS; no live provider, UAR or shared SurrealDB has been
verified. Known defects and planned work: [status and expected improvements](docs/roadmap.md).

### Added — authoring skill

- **Author profiles** — every mode now starts by selecting one explicit author profile; the bundled Travis substrate is never a default. New onboarding guide, evidence handoff template and extended index and state templates
- **Article workflow** — evidence packet, separate evaluation, two templates and a synthetic worked example
- **Shadow-pattern detector and effortful-heuristic checks** in Generate mode, with a re-test process for when an author retakes an assessment
- **Worked examples** for Tier 1 (format demo), Tier 2 (LinkedIn post) and Tier 3 (voice prep). Travis James approved the Tier 2 and Tier 3 examples on 2026-12-07
- **Travis reference substrate** — correspondence, short-form social and spoken registers re-extracted from real samples; Big Five (IPIP-NEO-300) results added

### Added — optional local service

- **Multi-profile service** — Rust and Axum server with authenticated REST, HTTP MCP and a React 19 admin, for permissioned evidence, reviewed passages and durable local jobs
- **Article workbench** — prepare a packet from selected evidence, import a draft, evaluate it and export Markdown with a provenance manifest
- **One-request composition** — optional draft generation from the brief and selected excerpts only. Off by default, limited to one approved destination per profile, previewed before sending and never retried automatically
- **Permission editing** — change an existing source's permitted uses without re-importing it. Each change is recorded and invalidates articles built on the earlier version
- **Remote execution clients** for UAR and surreal-memory, off by default, plus read-only discovery of installed services
- **EdgeQuake client** for upload, status, query and delete in one workspace per profile, off by default. It stops if the server version differs or the credential can reach another workspace, and confirms a deletion only for a document that it saw before and a later read reports missing. Tested against synthetic peers only
- **Local HTTP mode** — `local_loopback` allows plain HTTP to numeric loopback addresses and HTTPS elsewhere

### Added — development tooling

- **Specialist team bundle** — twelve roles, companion skills and an installer for Codex, Claude Code, Kimi Code, OpenCode, MiniMax Code and DeepSeek Harness, with Zed instruction routing
- **Portable hooks** — Node.js 22+ replacements for the shell hooks, with CI on Windows, macOS and Linux

### Changed

- **Breaking:** the memory client now needs a stable SurrealDB 4.x release, 4.0.1 or later. It refused everything except 3.3.0 before
- UAR uploads no longer need a team or the team execution capability; generation still needs both, and now checks them before it sends the instruction. A UAR on this machine with sign-in off needs no credential, and `document_owner_key` accepts the longer owner key that UAR 1.4 reports on ingestion jobs
- **Breaking:** an `edgequake` configuration now needs `expected_server_version` and a lowercase UUID for `workspace_id`. Earlier versions accepted the block but never used it
- Memory projection now posts to the address that surreal-memory 1.11.0 serves; a trailing slash made every write fail
- An older service binary cannot open a store that contains an EdgeQuake operation
- Deleting a source now keeps its permission history and final grant, including the operator-entered authorization basis. This changes the stored format one way: an older service binary cannot open a store that contains such a deletion record
- The all-rights-reserved exception now also covers `docs/author-sources/travis/`. The Big Five source PDF lives there, outside the distributed skill
- OpenSpec integrations updated to 2.3.0
- Documentation reviewed against the merged code: README now describes Standard v2 throughout, and the worked-examples guide defines the tiers as the standard does

### Fixed

- A caller that disconnects during composition no longer leaves the article stuck with a pending attempt
- Stores written before permission history existed still open when they contain an active article

### Distribution

- Checked agentskills.io community showcase — skill submissions not currently accepted per CONTRIBUTING.md ("What We're Not Accepting (Yet)"); drafted entry ready for when submissions open; see `docs/DISTRIBUTION-STATUS.md`

---

## [2.0.0] — 2026-05-18

### Added

- **Standard v2** — tiered provenance model for all communication surfaces: full per-block manifest (Tier 1, long-form), compact inline disclosure tag (Tier 2, email/social), channel-level disclosure (Tier 3, voice/video/real-time chat). Full spec: `skills/authentic-digital-twin-content/docs/standards/authentic-digital-twin-content-standard-v2.md`
- **Communication-surface taxonomy** — 35+ surfaces mapped to annotation tier, register, and generation mode: `skills/authentic-digital-twin-content/references/communication-surface-taxonomy.md`
- **Expanded substrate register coverage** — correspondence, ultra-short, and spoken/conversational registers added as first-class inputs in the voice extraction process; Gate 3 (surface-register match) added
- **Annotation scheme v2** — tier selection table, Tier 2/3 operational formats, tri-tier QA checklist: `skills/authentic-digital-twin-content/references/annotation-scheme.md`

### Changed

- `SKILL.md` description expanded to cover all communication surfaces (email, social, voice prep); `metadata.version` bumped to `2.0.0`; "When to use" and "Do not trigger" sections updated for v2 scope; Mode A now surface-aware (selects annotation tier before generating)
- `references/voice-extraction-process.md` — expanded required inputs table; Gate 3 added; v2 re-extraction triggers documented

### Standard version

Implements **Authentic Digital Twin Content Standard v2** (see `skills/authentic-digital-twin-content/docs/standards/authentic-digital-twin-content-standard-v2.md`). Standard v1 articles remain valid at their declared version.

---

## [1.0.0] — 2026-05-18

### Added

- **Plugin packaging** — wrapped as a Claude Code plugin with `.claude-plugin/plugin.json` and `marketplace.json`; skill at `skills/authentic-digital-twin-content/SKILL.md`
- **agentskills.io compliance** — frontmatter conforms to the spec: `license`, `compatibility`, `metadata` (author, version, homepage, repository); `version` relocated from top-level to `metadata.version`; `skills-ref validate` passes
- **LICENSE** — Apache-2.0; `docs/digital-twin-travis/` all-rights-reserved
- **REGISTRATION.md** — step-by-step guide for registering in all major distribution channels
- **CHANGELOG.md** — this file
- **`.gitignore`** — macOS, editor, OS, Node, KBD session artifacts

### Standard version

Implements **Authentic Digital Twin Content Standard v1** (see `skills/authentic-digital-twin-content/docs/standards/authentic-digital-twin-content-standard-v1.md`).
