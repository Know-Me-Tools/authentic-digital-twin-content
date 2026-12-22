# Authentic Digital Twin Content

A Claude Code plugin and Agent Skill for writing in a named human author's voice — articles, email, social posts and voice prep — with explicit provenance disclosure, so readers can tell which content is human-authored, which is AI-drafted-then-human-edited, and which is AI verbatim.

The optional [local multi-profile service](docs/service.md) adds an Axum HTTP MCP
server and React 19 administration for permissioned evidence, durable local jobs
and an [article workflow](docs/article-writing.md): prepare evidence, import or
optionally generate a draft, evaluate it and export it with provenance. Remote
integrations are off by default and have not been verified against live services.
The portable skill works without the service.

See [status and expected improvements](docs/roadmap.md) for what works today, known
defects and what is planned.

## Installation

### Claude Code (plugin — recommended)

```bash
/plugin install https://github.com/Know-Me-Tools/authentic-digital-twin-content
```

The skill is available as `/authentic-digital-twin-content:authentic-digital-twin-content` after installation.

### Claude Code (standalone, dev/local)

```bash
git clone git@github.com:Know-Me-Tools/authentic-digital-twin-content.git
claude --plugin-dir ./authentic-digital-twin-content
```

### OpenCode

OpenCode discovers skills from `.claude/skills/` automatically. Copy or symlink the skill directory:

```bash
cp -r authentic-digital-twin-content/skills/authentic-digital-twin-content ~/.config/opencode/skills/
```

Or point OpenCode at `.claude/skills/authentic-digital-twin-content` if you have the repo checked out in your project.

### Other agents (Cursor, Goose, Gemini CLI, Junie, etc.)

This skill conforms to the [Agent Skills](https://agentskills.io) open format. Install per your agent's skill discovery mechanism, pointing it at `skills/authentic-digital-twin-content/SKILL.md`.

---

## What this is

Modern published writing is increasingly co-produced by a human author and one or more AI tools. The reader has no way to tell, from the surface of an article, which sentences carry the author's certification and which are AI output passing under their byline. This skill closes that gap.

Disclosure has three tiers, matched to where the content appears: a full per-block manifest for long-form work (Tier 1), one compact tag for email and social posts (Tier 2), and a channel-level statement for voice, video and live chat (Tier 3).

In a Tier 1 article, every block of substantive content declares its authorship via an italic eyebrow line:

- `_— Author Name._` for original prose by the human author
- `_— Author Name ← AI: <Provider> <Model> via <Tool>._` for AI-drafted content the author edited substantively
- `_— AI verbatim: <Provider> <Model> via <Tool>._` for AI output reproduced without editorial intervention

A **content provenance manifest** at the article footer reports every block, its category, and (for AI-involved blocks) the model provider, model name, and authoring tool used to produce it.

This is the **Authentic Digital Twin Content Standard v2**. Full specification: [`authentic-digital-twin-content-standard-v2.md`](skills/authentic-digital-twin-content/docs/standards/authentic-digital-twin-content-standard-v2.md).

---

## Repository layout

| Path | Purpose |
|---|---|
| `.claude-plugin/plugin.json` | Claude Code plugin manifest |
| `skills/authentic-digital-twin-content/SKILL.md` | The skill definition |
| `skills/authentic-digital-twin-content/docs/standards/` | Standard v2 (current) and v1 specifications |
| `skills/authentic-digital-twin-content/references/authenticity-standard.md` | v1 category definitions and manifest rules, still used by v2 Tier 1 |
| `skills/authentic-digital-twin-content/references/communication-surface-taxonomy.md` | Which tier and register each surface uses |
| `skills/authentic-digital-twin-content/references/profile-onboarding.md` | Setting up an author profile, permissions and evidence handoffs |
| `skills/authentic-digital-twin-content/references/article-workflow.md` | Article packet, drafting and separate evaluation |
| `skills/authentic-digital-twin-content/references/voice-extraction-process.md` | How to build a new author's substrate from raw inputs |
| `skills/authentic-digital-twin-content/references/annotation-scheme.md` | Operational playbook for applying annotations |
| `skills/authentic-digital-twin-content/references/surreal-memory-schema.md` | Graph schema for persistence (optional) |
| `skills/authentic-digital-twin-content/references/substrate-template.md` | Directory structure for a new author's twin |
| `skills/authentic-digital-twin-content/zed-workspace-article.md` | Worked example: rewritten article under the standard |
| `skills/authentic-digital-twin-content/docs/digital-twin-travis/` | Worked example: complete substrate for Travis James |
| `skills/authentic-digital-twin-content/docs/authentic-digital-twin-conversation-transcript.md` | Decision history for this skill |
| `crates/` | Optional Rust service: `adt-core`, `adt-adapters`, `adt-server` |
| `apps/admin/` | React 19 administration for the service |
| `docs/` | Service, article workflow, integration, team and distribution guides |
| `docs/roadmap.md` | Current status, known defects and expected improvements |
| `openspec/` | Behavior specifications and change records |

---

## How to use

The skill operates in three modes.

**Mode A — Generate.** The author's substrate is already in place in a `docs/digital-twin-<author>/` directory. Ask for new content. The skill reads the substrate and produces voice-aligned output with annotations.

**Mode B — Rewrite.** An existing article is in AI-default voice. Ask the skill to rewrite it under the standard. The skill classifies each block, rewrites the human-voice blocks against the substrate, preserves the AI-verbatim blocks, and applies annotations.

**Mode C — Bootstrap.** No substrate exists yet for the author. The skill scaffolds the substrate directory using the template, collects raw inputs from the author, runs the extraction process, and produces a complete 13-file substrate (an index, a state ledger and eleven numbered documents) ready for Generate mode.

---

## Reliability gates

Before Generate mode runs, the substrate must pass two gates:

1. **Sample volume** — at least 2,000 words of first-person writing samples (per Eder 2017)
2. **Register coverage** — samples must span at least two registers (per the TwinVoice ACL 2026 three-dimension framework)

The skill refuses to generate from substrate that fails either gate. Voice-flat output wastes review cycles; failing fast is correct.

---

## What this skill does not do

- It does not impersonate authors who have not authorized a substrate
- It does not produce content claiming human authorship when it was AI verbatim
- It does not replace editorial judgment — the author remains responsible for what is published under their name
- It does not generate personality assessments; existing assessments are inputs

---

## Worked examples

Three annotated examples show how the standard applies across tiers and registers. Travis James reviewed and approved the Tier 2 and Tier 3 examples on 2026-12-07.

| File | What it demonstrates |
|---|---|
| [`tier-1-format-demo.md`](skills/authentic-digital-twin-content/docs/worked-examples/tier-1-format-demo.md) | Tier 1 format demo: per-block v2 eyebrow annotation with all three authorship categories |
| [`tier-2-linkedin-post-example.md`](skills/authentic-digital-twin-content/docs/worked-examples/tier-2-linkedin-post-example.md) | Tier 2 LinkedIn post: compact inline disclosure tag on a written-social register post |
| [`tier-3-voice-prep-example.md`](skills/authentic-digital-twin-content/docs/worked-examples/tier-3-voice-prep-example.md) | Tier 3 voice prep: channel-level disclosure on speaker preparation notes |

---

## Standard version

This skill implements the **Authentic Digital Twin Content Standard v2.0.0**.

Full specification: [`authentic-digital-twin-content-standard-v2.md`](skills/authentic-digital-twin-content/docs/standards/authentic-digital-twin-content-standard-v2.md)

Articles produced under Standard v1 remain valid — the v1 standard is still respected and content annotated under it does not require migration.

---

## Reference implementation

`skills/authentic-digital-twin-content/docs/digital-twin-travis/` is the reference implementation of what a complete author substrate looks like in practice.

The skill is generic — any author can build their own substrate using the template and extraction process. Travis James's substrate is one example, not a required model.

Note: the Travis substrate is all-rights-reserved (see License and re-use below).

---

## Distribution and registration

### Optional specialist development team

The complete skill directory includes a portable twelve-role team for evidence
collection, provenance, architecture, Rust CLI/MCP engineering, RAG/GraphRAG,
SurrealDB, skill maintenance, independent review and delivery. It carries its
companion skills and upstream licenses; no global skill installation is required.

```text
node skills/authentic-digital-twin-content/scripts/install-team.mjs --project .
```

See [the team guide](docs/agent-teams.md) and
[standalone installer instructions](skills/authentic-digital-twin-content/scripts/README.md).
Node.js 22+ runs the shipped `.mjs`; maintainers build typed runtime sources with
TypeScript 7. Windows, macOS and Linux are targets. Client definition installation
does not certify live execution or start the separate [Rust service](docs/service.md).

### Registration

See [docs/REGISTRATION.md](docs/REGISTRATION.md) for step-by-step instructions for every distribution channel: agentskills.io community showcase, Anthropic official marketplace, community git-repo marketplaces, OpenCode, and generic agent clients.

See [CHANGELOG.md](CHANGELOG.md) for version history.

---

## License and re-use

Licensed under the Apache License 2.0 — see [LICENSE](LICENSE).

The standard, the schema, and the methodology are intended to be re-used. Any author can bootstrap a substrate and apply the standard to their own publishing. The standard is versioned; articles declare which version they were produced under.

**Exception:** `skills/authentic-digital-twin-content/docs/digital-twin-travis/` and the raw source records in `docs/author-sources/travis/` — All rights reserved. Published as a reference implementation only; do not reproduce or use to train models without explicit written permission from Travis James.
