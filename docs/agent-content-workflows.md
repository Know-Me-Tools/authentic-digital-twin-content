# Content and skill maintenance

## Read the actual contract

The distributable package is `skills/authentic-digital-twin-content/`. Paths in
its `SKILL.md` are relative to that package, not the repository root.

Read the package's `SKILL.md`, then the relevant references:

- `docs/standards/authentic-digital-twin-content-standard-v2.md`: new content,
  annotation tiers, and reliability gates.
- `references/authenticity-standard.md`: v1 category definitions and full-manifest
  requirements inherited by v2 Tier 1.
- `references/annotation-scheme.md` and `references/communication-surface-taxonomy.md`:
  operational annotation and surface/register mapping.
- `references/voice-extraction-process.md`, `references/substrate-template.md`, and
  `templates/`: author bootstrap and enrichment.
- `references/profile-onboarding.md` and `templates/evidence-handoff.template.md`:
  explicit profile/source authority, collector/curator/ingestion handoffs, reviewed
  UTF-8 spans, held-out splits, versioning and deletion/invalidation receipts.
- `references/article-workflow.md`, `templates/article-packet.template.md` and
  `templates/article-evaluation.template.md`: situation-specific source selection,
  reader problem/stakes, accessible mechanism, usable result and separate evaluation.
  `references/article-worked-example.md` demonstrates an incomplete synthetic corpus
  and an editable worksheet without claiming authentic generation.
- `references/surreal-memory-schema.md`: optional projection of canonical files.
- `references/shadow-pattern-detector.md`: scoped soft warnings, not a personality
  diagnosis or a substitute for author review.

When examples or summaries disagree with a versioned standard, follow the declared
standard and record the discrepancy. Do not silently alter a standard to match an
example. The README mixes historical v1 wording with v2 documentation; it is not
the final authority on new-content behavior.

## Select the workflow

Resolve one stable profile ID, authorized private substrate path and corpus version
before reading evidence. Display names are not isolation keys. Keep profile evidence,
rules and evaluation results separate; a previous selection or the bundled reference
is never an implicit default. The uncomfortable failure is fluent output assembled
from another author's rules or AI text mislabeled as authentic owner evidence.

- **Generate:** identify the author, audience, channel, purpose, register and tier;
  read index/state and the generation-safe training views of all eleven numbered
  documents. Never load mixed held-out text into the composing context. Apply
  context-supported rules and current instructions, then draft and annotate. Articles
  use the packet and separate evaluation receipt; an incomplete plan does not bypass
  the original-word/register gates.
- **Rewrite:** preserve source provenance, classify blocks by actual contribution,
  and retain blocks designated AI verbatim unchanged. An agent's rewrite is still
  AI-generated until a human's substantive contribution is evidenced.
- **Bootstrap/enrich:** preserve raw inputs, extract evidence into the appropriate
  dimensions, and update the author's index and extraction ledger. Keep inferred
  patterns distinguishable from explicit statements or supplied assessments.

The substrate inventory is **13 files**: `00-INDEX.md`, `STATE.md`, and eleven
numbered documents `01` through `11`. Some prose calls it twelve; use the enumerated
layout, not that count. Do not invent assessments or mark missing evidence complete.

## Reliability and provenance

Gate 1 retains the 2,000-word threshold across sample documents 02 and 03; Gate 2
requires at least two registers. Count only active, explicitly permitted
`voice_analysis` training text in confirmed reviewed `human_original` UTF-8 spans.
Spans must be ordered, nonoverlapping, within the exact content and on character
boundaries, anchored to its SHA-256. Count whitespace-separated words inside eligible
spans. Quotes, edited-AI/AI passages, unknown/unreviewed/uncovered text, headings,
annotations, duplicate imports and held-out evidence contribute zero. Record source
IDs/hashes, reviewer/confirmation receipt, method and count. Review is an assertion,
not independently certified authorship.
Insufficient evidence must not be reported as passing. Gate 3 checks the target
surface's register and warns on missing coverage; under the v2 Gate 3 contract,
that warning alone does not block generation.

Tier 1 uses per-block eyebrows, a version declaration, and the full footer manifest.
Tier 2 uses compact disclosure matched to the surface. Tier 3 uses visible channel,
session, or document disclosure. Select categories from observed contribution,
not whether the prose sounds human. Never invent a model identity, author approval,
or a substantive human edit. Pending human review must remain pending.

Travis-specific names, heuristic numbers, framework results, and lexical filters
in examples are not universal defaults. New authors need their own evidence.
Respect the reference substrate's separate rights; tests and demos should use
synthetic authors unless reuse is explicitly authorized.

## Filesystem and optional memory

Preserve stable profile/author IDs and source identifiers. Record exact source bytes,
hash, origin/revision, source and retrieval time (unknown where absent), channel,
audience, register, authorship, consent, allowed uses and approved destinations.
Use scoped collector → curator → ingestion → extraction → evaluation handoffs.
Native team roles may run on disjoint authorized sources; otherwise disclose the
sequential fallback. Connection/discovery is not collection authority. Do not widen
account/source scope when a connector fails.

Retain corrections and negative examples with separate human/AI/quoted labels.
Reserve held-out evidence before extracting rules and exclude it from training and
generation contexts. Link rules and evaluation receipts to corpus versions and
active source hashes. Unknown voice acceptance remains pending. Update `STATE.md`
and `00-INDEX.md` with actual progress and unresolved decisions.

Changed source bytes create a distinct reviewed record; repeated same-source/content
imports cannot increase sample credit. On authorized deletion, remove raw payloads
from canonical and active substrate views, retain only permitted tombstone metadata,
advance corpus version and invalidate dependent rules, jobs, graphs, drafts and
evaluations. Rebuild from remaining eligible evidence. Remote purge stays pending,
failed or unknown until a terminal receipt confirms it; do not claim erasure from
external originals/backups/publications outside the operation's control.

The filesystem is canonical. A graph projection must be scoped to the same author
and traceable to its source files. Use the connected server's actual tool schema;
query examples in the reference are conceptual, not proof of executable syntax.
On projection failure, record the failure and pending sync without losing the local
work or claiming successful persistence. Never send private inputs to an external
service merely because that service is connected.

The standalone skill does not depend on the optional Axum/React service. Its first
service slice targets evidence administration and durable local eligibility jobs;
it does not establish semantic graph construction or human voice fidelity. Check
actual capabilities/receipts. UAR orchestration and remote SurrealDB exactly 3.3.0
or optional EdgeQuake require scoped destination authorization and live verification.
Keep configuration validation distinct from tested compatibility. MCP evidence tools
and replay are metadata-only; raw-source inspection uses authorized current evidence
views. No source payload belongs in durable job/transport event logs.

The local article workflow adds explicit source/context selection, draft import,
evaluation and export; inspect the installed capability before use. It is not
automatic semantic retrieval, rule extraction or a prose generator. Service-held-out
evaluation returns IDs/hashes and descriptive aggregates only, never excerpts.
Independence remains unverified because raw access and pasted drafts cannot establish
blindness. Distinct channels are not reviewed registers; the service's missing
register field leaves Gate 2 unverified. Portable manual records may document
registers separately. Artifact verification is operator-reported unless supported
by actual execution evidence; human voice approval remains a separate author verdict.

## Verification at the task boundary

For skill/template changes, check referenced paths, YAML frontmatter, and a worked
scenario for the affected mode and tier. Confirm templates enumerate the actual
files and work for a synthetic author without inheriting Travis's identity. Keep
relative references inside the distributable package where downstream agents need
them; repository maintenance guides are not runtime dependencies of the skill.

For authored output, check reliability evidence, disclosure placement, manifest/body
agreement where applicable, and unchanged verbatim blocks. Voice fidelity still
requires author feedback; a structural check cannot certify it.

For packaging changes, parse both plugin manifests, confirm their references and
intended release versions, and reconcile affected registration docs and changelog.
Standard v2 does not automatically mean plugin version 2. Keep old published
artifacts valid at their declared version. Finish with `git diff --check` and report
exactly which checks ran. No build or test runner currently exists for the content
package; do not invent a successful test suite.
