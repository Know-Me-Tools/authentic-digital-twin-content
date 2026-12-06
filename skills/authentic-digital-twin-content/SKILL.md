---
name: authentic-digital-twin-content
description: >-
  Generate content in a specific human author's voice — articles, emails, social posts, proposals, or voice prep — and annotate provenance so readers can audit which blocks are human-authored, AI-drafted-then-edited, or AI verbatim. Use when the user asks to write, rewrite, or refine content that must read as authored by them. Triggers include write in my voice, rewrite this as me, make this sound like me, apply my brand voice, this reads too AI, make this authentic, annotate authorship, content provenance, digital twin content, build my digital twin, draft this email for me, write a LinkedIn post, help me prepare talking points, or any uploaded substrate of writing samples and personality assessments. Also triggers when the user wants to bootstrap a new digital twin substrate from scratch. Supports Standard v2 — full manifest for long-form, compact disclosure for short-form, channel-level disclosure for voice/video.
license: Apache-2.0
compatibility: Works with any agent that supports the Agent Skills format. Canonical author substrates remain local files; service and graph integrations are optional, explicitly authorized projections.
metadata:
  author: Prometheus AGS
  version: "2.0.0"
  homepage: https://github.com/Know-Me-Tools/authentic-digital-twin-content
  repository: https://github.com/Know-Me-Tools/authentic-digital-twin-content
---

# Authentic Digital Twin Content

A skill for generating long-form content in a named human author's voice, with explicit per-block provenance annotation so readers can audit authorship.

This skill produces content under the **Authentic Digital Twin Content Standard v2** — every block, post, email, or piece of voice prep declares whether it was authored by the human, drafted by AI and edited by the human, or kept verbatim from AI. v2 introduces three annotation tiers matched to surface type: full per-block manifest for long-form articles; compact inline disclosure for email and social; channel-level disclosure for voice and real-time chat. The model provider, model name, and authoring tool are reported for every AI-involved block (Tier 1) or in the disclosure tag (Tier 2).

The skill supports separately authorized author profiles. The bundled `docs/digital-twin-travis/` directory is a historical worked example for Travis James with separate source-data rights. It is never the default profile, another author's evidence, or a completeness verdict for a new profile.

## Select a profile before every mode

Resolve the requested author to one explicit profile ID, authorized substrate path,
and corpus version. Read its `00-INDEX.md` and `STATE.md`; do not select a profile
from a display name alone or reuse the previous task's author implicitly. If the
selection is ambiguous, obtain the missing selection before reading private sources.
Keep each author's evidence, permissions, derived rules and evaluation results
separate. Missing profile data stays missing; never fill it from the bundled example.

For a new or enriched profile, follow [Profile onboarding](references/profile-onboarding.md)
and use the [evidence handoff template](templates/evidence-handoff.template.md).
An installed connector or team does not authorize collection or remote transfer.
The uncomfortable failure is a fluent draft that copies another person's patterns
or assigns human authorship to AI text. Profile selection and provenance are gates,
even when the draft sounds convincing.

---

## When to use this skill

Trigger this skill when any of the following are true:

- The user is publishing content under their name — articles, blog posts, op-eds, newsletters, proposals, technical reports, internal memos with named authorship
- The user is drafting email, LinkedIn posts, Twitter/X threads, Substack Notes, or other short-form content that should sound like them, not generic AI
- The user is preparing talking points, a podcast outline, meeting notes, or any voice/video content where they want to speak in their own voice
- The user has been disappointed that AI-drafted content "doesn't sound like them"
- The user wants to disclose AI involvement in their writing without hiding it
- The user wants to set up the substrate scaffolding for a new author's digital twin
- An existing article or post was 100% AI-generated and the user wants it rewritten in their voice with provenance annotations

Do **not** trigger this skill for:

- Pure code generation (no authorship voice involved)
- Purely conversational back-and-forth chat where no authored content is being produced
- Technical specifications or API documentation where machine-default voice is the correct register and the author is not claiming personal voice
- Anonymous or institutional content with no named author
- Content produced on behalf of an author who has not authorized a substrate (do not impersonate)

---

## How the skill operates

The skill runs in three modes. Pick the mode based on what's available.

### Mode A — Generate (substrate is in place)

The selected profile's substrate directory is populated (13 files: index, state ledger,
and eleven numbered documents; see `references/substrate-template.md`). Gate 1 and
Gate 2 have recorded passing evidence for its current corpus version. The user wants new content produced.

Steps:

1. **Identify the surface and situation.** What is the user producing, for whom, through which channel, and to accomplish what? Use explicit task context; ask only for missing choices that change the work. Surface determines the annotation tier (see `references/communication-surface-taxonomy.md`) and register. For articles, prepare the [article packet](references/article-workflow.md): recognizable reader problem and stakes, accessible mechanism, and a real usable result. An incomplete plan can be prepared while evidence gates remain unmet; it does not authorize qualified Generate mode.
2. **Read the generation-safe substrate.** Check all eleven numbered documents for the selected version, but load only their active permissioned training views into the composing context. Held-out text must remain in a separate private evaluation store, never inside these generation views. If a document mixes training and held-out material, have an authorized curator separate it before composing; do not read the mixed body first. The supported personality/profile context and applicable rejection filters are inputs, not evidence of unstated traits. For Tier 2 / Tier 3, pay particular attention to documents 07 (humor and emphasis), 10 (collaboration style), and register-specific patterns.
3. **Check Gate 3 (surface-register match).** If the substrate does not cover the target surface's primary register, warn the user before generating.
4. **Classify actual contribution** using `references/annotation-scheme.md`. New agent prose is AI-generated regardless of content type or voice fidelity. Preserve verified human passages and attributed quotations separately. Use the human-edited category only when substantive human edits are evidenced; unknown model/provider/tool values remain unknown.
4b. **Apply the selected profile's supported heuristics.** Use document 11's source-backed rules for this task and register. Do not import another author's numbered heuristics or infer behavior from absent personality assessments. Unsupported classifications remain unresolved.
4c. **Resolve contextual conflicts explicitly.** Current explicit author instructions govern the task within factual, consent and provenance constraints. Prefer verified context-matched original samples, then explicit scoped corrections, then broader observations, then inferred tendencies. Record each rule's source, scope and counterexamples. A directive prompt can show a preference without supplying public-article cadence; no template requires a rhetorical device in every paragraph.
5. **Generate the content** from the selected profile's current, permissioned training substrate and register-specific rejection filters. Keep held-out evidence out of generation and rule extraction. Record the profile/corpus version and source references used.
6. **Apply annotations** per `references/annotation-scheme.md` at the correct tier:
   - Tier 1: per-block italic eyebrow line + footer manifest
   - Tier 2: single compact disclosure tag at top or end
   - Tier 3: channel-level disclosure statement
7. **Run the rejection check** before returning. If a sentence matches an applicable context-supported rejection filter, rewrite and re-check it. For articles, complete the separate [article evaluation receipt](templates/article-evaluation.template.md), including artifact checks and actual evidence gaps. Structural checks and descriptive held-out metrics do not establish author approval.
8. **Profile-specific shadow-pattern check (Tier 1 long-form only).** Use only patterns supported by the selected profile. The four Operator patterns below belong to the Travis reference profile; do not assign them to other authors. If an applicable pattern is detected, append a soft warning. Skip this step when that profile has no supported pattern, or for Tier 2 and Tier 3 surfaces.

   | Shadow | Detection signal |
   |---|---|
   | Puppet Master | Framing steers the reader to a predetermined conclusion without genuine alternatives; "position X and then Y will inevitably follow" without naming a counter-position |
   | Transactional Tunnel Vision | Close lands only on metrics with no relational stake; human cost unacknowledged; "the ROI case" is the sole close |
   | Analysis Fortress | Three or more trade-off qualifications with no commitment sentence; analysis surfaces indefinitely without landing on a stake or direction |
   | Lone Wolf Lockdown | GTM or relationship content recommends building new outreach systems rather than leveraging existing named relationships |

   **Annotation block format when triggered:**

   ```
   ---

   ## Shadow-pattern check

   ⚠ **[Pattern name] detected** — [one sentence describing what triggered it and what to reconsider]

   This is a soft warning. The output above is returned as generated. Review the flagged passage before publishing.
   ```

   For the escalation protocol and expanded detection signals, see `references/shadow-pattern-detector.md`.

### Mode B — Rewrite (article exists in wrong voice)

An article exists, written in AI-default voice or in a voice that does not match the author's substrate. The user wants it rewritten under the standard.

Steps:

1. **Read the existing article and generation-safe substrate** under Mode A's held-out separation rules.
2. **Classify every block by actual contribution**, preserving author/source identity, quotations and known AI provenance. Content type does not establish human authorship.
3. **Rewrite the requested blocks** using Mode A's selected-profile and annotation rules. An agent rewrite remains AI output until an actual substantive human edit is evidenced; matching the author's voice is not that evidence.
4. **Preserve blocks designated verbatim unchanged**, including source attribution. Keep the input and rewrite identities distinct; a generated example is not an authentic owner sample.
5. **Apply annotations and produce the manifest** as in Mode A.

### Mode C — Bootstrap (no substrate yet)

The user wants to establish a digital twin from scratch.

Steps:

1. **Establish the profile and scope** using `references/profile-onboarding.md`: author authorization, stable profile identity, private local destination, intended uses, source connectors/items, collection limits and retention/deletion requirements. Scaffold no author identity from the reference profile.
2. **Scaffold 13 substrate files**: use `templates/00-INDEX.template.md` and `templates/STATE.template.md` for the index and ledger, and the numbered filenames/common structure in `references/substrate-template.md` for `01` through `11`. The selected directory must be outside the distributable skill and excluded from publication/version control before private evidence enters it. A scaffold is not completed evidence.
3. **Collect only authorized inputs** with the available evidence-team roles or the same sequential handoffs. Preserve raw bytes and origin labels. Request writing across at least two registers and optional assessments/corrections; log missing sources instead of expanding account access. Record original, edited-AI, generated, quoted and uncertain spans separately.
4. **Review evidence and reserve held-out samples** before extraction. Use the evidence handoff template, confirm UTF-8 span boundaries against the content hash, and count only eligible reviewed human-original training words. AI examples, summaries, quotations and held-out text cannot satisfy the 2,000-word gate.
5. **Extract and version the substrate** using `references/voice-extraction-process.md`. Link each inferred pattern to active sources. Record gaps, gate results, held-out evaluation and pending author verdict in `STATE.md`.
6. **Project only with destination-specific authorization.** Files remain canonical. An available memory/graph service is not permission to upload. Record disabled, unverified, pending, failed or completed receipts accurately; do not claim remote erasure or synchronization without evidence.
7. **Hand off to Mode A** after the required evidence gates pass at the current corpus version. A local rebuild is an eligibility inventory, not semantic graph construction or human voice acceptance.

---

## Substrate structure

The substrate is the durable knowledge base about the author's voice. It lives in a `digital-twin-<author-name>/` directory and follows this layout:

| File | Role |
|---|---|
| `00-INDEX.md` | Navigation, status, file role table |
| `STATE.md` | Extraction ledger (Karpathy-style progress tracking) |
| `01-personality-profile.md` | Identity anchors, personality framework results, professional context |
| `02-writing-samples-prompts.md` | Raw first-person writing samples (highest stylometric signal) |
| `03-writing-samples-corrections.md` | Editorial corrections (where author rejected AI output) |
| `04-thought-patterns.md` | Recurring reasoning moves and cognitive gestures |
| `05-vocabulary-and-diction.md` | Lexical preferences, distinctive phrases, words avoided |
| `06-rhetorical-patterns.md` | Sentence rhythm, paragraph architecture, argumentation moves |
| `07-humor-and-emphasis.md` | Brand of humor, intensity placement, register shifts |
| `08-domain-anchors.md` | Subjects the author is fluent in; vocabulary fields |
| `09-aesthetic-preferences.md` | Visual and structural taste signals |
| `10-collaboration-style.md` | Working patterns, communication scripts, tolerance / rejection signals |
| `11-decision-heuristics.md` | Judgment patterns, trade-offs surfaced, hard rules |

The corrections document (`03`) is the most under-recognized signal. Where the author corrected AI output, the gap between the AI draft and the published version is the substrate. The rejection filter is half the voice.

---

## The Authentic Digital Twin Content Standard v2

Full specification: `docs/standards/authentic-digital-twin-content-standard-v2.md`. v1 specification (for articles already published under v1): `references/authenticity-standard.md`.

**Three authorship categories — same across all tiers:**

| Category | Definition |
|---|---|
| `Human-authored` | Original voice of the named author. No AI involvement, or AI limited to spell-check that did not alter voice. |
| `AI-drafted, human-edited` | AI drafted; human edited substantively for voice, framing, accuracy, or structure. |
| `AI verbatim` | AI output reproduced without editorial intervention. |

**Three annotation tiers — format adapts to surface:**

| Tier | Surfaces | Format |
|---|---|---|
| 1 — Full manifest | Long-form articles, reports, proposals | Per-block italic eyebrow line + footer manifest table |
| 2 — Compact tag | Email, social posts, Slack authored, slide notes | Single `(AI-assisted, edited by <Author Name>)` tag |
| 3 — Channel disclosure | Voice, video, real-time chat, meeting notes | One spoken or written statement at session/document start |

Tier selection uses the surface taxonomy in `references/communication-surface-taxonomy.md`. A **content provenance manifest** at the article footer enumerates every Tier 1 block's authorship category. See the worked example in `zed-workspace-article.md` for Tier 1 format.

---

## Reference voice patterns (only for an explicitly selected Travis profile)

These examples apply only when Travis James is the explicitly selected authorized
profile and its current substrate supports them. For every other profile, its own
documents 04–07 govern. Absence of supported rules is a source gap, not permission
to adopt these patterns.

**Rejection filters (Travis):**

Never produce any of these in `Travis James` or `Travis ← AI` blocks:

- *Buzzwords:* revolutionary, game-changing, paradigm-shifting, disruptive, leverage (as a verb when "use" works), harness, delve, navigate (metaphorical), utilize, myriad, plethora, multifaceted, holistic, showcase (as a verb), unleash, empower, journey (process), synergy, alignment (when meaning agreement).
- *Throat-clearing:* "To address your question…", "Let me break this down…", "It's worth considering that…", "I'd be happy to help…", "Great question!", "I hope this helps."
- *Tepid hedges:* "It might be worth considering", "could potentially be a good fit", "various stakeholders", "several options", "many community banks" (use 4,500).
- *Invitational closes:* "Let me know your thoughts", "Happy to discuss", "Feel free to reach out."

**Observed tendencies to consider in context (Travis):**

These historical descriptions are candidates, not mandatory constructions. Apply
one only when current original evidence and the intended audience/purpose support
it. Current instructions and context-matched counterexamples take precedence. Do
not manufacture numbers, experiences or evidence to fit a pattern.

- **Statement → Mechanism → Stakes** paragraph architecture.
- **Reframe Move:** a contrast may clarify a demonstrated misconception; do not force "Not A. B." pairs or introduce an alternative the reader did not need.
- **Short sentences** can vary pacing where supported by the selected register. No sentence-length quota or repeated fragment pattern is required.
- **Comparative framing:** never evaluate a thing in isolation; name the alternative at the same architectural layer.
- **Specific numbers** over rounded ones (4,500 community banks; 16× memory gap; 58 ms; ~1,800 lines).
- **Trade-offs surfaced** on every architectural claim — strong claim followed by quiet limit.
- **Closes that land on stakes**, not invitations. Forward projection where possible.
- **Architectural anthropomorphization** sparingly — "agents don't know where they are", "the manifest is the source of truth."

For other authors, the equivalent positive patterns and rejection filters live in the corresponding `digital-twin-<author>/` substrate files. The skill must read those files before generating.

---

## File pointers

| Resource | Path |
|---|---|
| Standard v2 (current) | `docs/standards/authentic-digital-twin-content-standard-v2.md` |
| Standard v1 (for prior published articles) | `references/authenticity-standard.md` |
| Communication surface taxonomy | `references/communication-surface-taxonomy.md` |
| Annotation scheme and tier playbook | `references/annotation-scheme.md` |
| Voice extraction process (bootstrap mode) | `references/voice-extraction-process.md` |
| Profile onboarding and source-team handoffs | `references/profile-onboarding.md` |
| Permission, provenance and span review handoff | `templates/evidence-handoff.template.md` |
| Article procedure and source-context selection | `references/article-workflow.md` |
| Private article packet and evaluation receipt | `templates/article-packet.template.md`, `templates/article-evaluation.template.md` |
| Synthetic article-planning and worksheet example | `references/article-worked-example.md` |
| Surreal-memory graph schema | `references/surreal-memory-schema.md` |
| Substrate file templates | `templates/` |
| Worked example: rewritten article | `zed-workspace-article.md` |
| Worked example: Travis James substrate | `docs/digital-twin-travis/` |
| Project decision history | `docs/authentic-digital-twin-conversation-transcript.md` |

---

## Required operating discipline

The skill enforces three rules that exist because they were violated in earlier drafts and the failures were diagnostic:

1. **Read the substrate before writing.** Skipping the substrate produces voice-flat output. The substrate documents are not optional context.
2. **Apply the selected profile's rejection filter before returning.** Use supported author-specific rules, not another author's examples. Generated prose retains AI attribution after this check.
3. **Never silently omit the provenance manifest.** The reader-facing audit is the point of the skill. An article without the manifest is non-compliant with the standard, regardless of how well the prose reads.

---

## What this skill does not do

- It does not impersonate authors who have not authorized a substrate. The substrate must be supplied by the author or by someone with the author's explicit consent.
- It does not produce content marked as authored by a human when it was actually AI verbatim. The provenance annotation is the integrity boundary — no tier of annotation permits understating AI involvement.
- It does not generate personality assessments. Existing assessments (MBTI, Enneagram, CliftonStrengths, SoulTrace, etc.) are inputs, not outputs.
- It does not replace editorial judgment. The author remains responsible for what is published, sent, or spoken under their name, at every tier.
- It does not annotate image, audio, or video provenance. The standard covers textual content only.
- It does not guarantee voice accuracy on registers not covered by the substrate. Gate 3 warns when a surface-register gap exists; the author decides whether to proceed.

## Optional development and evidence team

This complete skill directory also carries a portable companion team for maintaining
the skill and developing its ingestion, Rust CLI/MCP, retrieval and storage tools.
Ordinary Generate/Rewrite/Bootstrap use does not require installing that team.

To install it into an authorized project, use Node.js 22+:

```text
node <skill-directory>/scripts/install-team.mjs --project <existing-project-directory>
```

Read [the installer guide](scripts/README.md) before use. The adjacent `tooling/`
bundle includes twelve role definitions, companion skills, native proposals and
licenses. It supports Codex, Claude Code, Kimi Code, OpenCode, MiniMax Code,
DeepSeek Harness and Zed through their documented discovery paths. Installation
does not start agents, collect messages or deploy a server; native runtime support
must be verified in the actual client. Maintained hooks use TypeScript 7 sources
and shipped Node.js `.mjs`, without shell-script dependencies.

The evidence collector operates only within authorized source and author scope,
preserving actual authorship and source receipts. A separately installed service
may administer profiles, evidence and durable local rebuild jobs. Inspect its actual
capabilities before use; this standalone package neither starts it nor requires it.
UAR orchestration, remote SurrealDB 3.3.0/memory and optional EdgeQuake bindings need
separate configuration, transfer authorization and live verification. Configuration
alone does not establish connectivity, graph completion or deletion. See
[NOTICE.md](NOTICE.md) for source-data restrictions.
