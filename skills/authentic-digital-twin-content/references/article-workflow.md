# Article workflow: evidence to a usable result

Use this procedure for long-form Generate and Rewrite. It is a portable file
workflow; no runtime, graph, connector or model provider is required. Follow the
selected profile procedure in [SKILL.md](../SKILL.md), the current corpus version
and [onboarding rules](profile-onboarding.md). Retain Standard v2 Tier 1 disclosure
and evidence gates.

The uncomfortable failure is a fluent article that repeats an inferred catchphrase
while its opening gives the reader no reason to care and its practical result does
not work. Evidence, composition and usefulness need separate checks; a voice score
cannot replace them.

## 1. Freeze the situation and evidence packet

Copy the [packet template](../templates/article-packet.template.md) into the
authorized private area outside the distributable skill. Record profile ID, corpus
version, audience, channel, purpose and target register. Separate current task
instructions from observed voice patterns. Name the reader's recognizable problem,
why it matters, the mechanism to explain and the usable result.

Select original training sources explicitly. Record each source ID, content hash,
reviewed UTF-8 byte spans, context, permission and selection rationale. Only active,
consented, confirmed reviewed human-original spans allowed for both voice analysis
and generation belong in the composing packet. Exclude held-out sources and
duplicate hashes assigned to held-out evaluation. Unknown attribution or permission
remains a gap. Quotes, AI examples and corrections containing AI text never become
original voice evidence; retain them only in separately labeled, authorized roles.

The eleven generation-facing substrate documents must contain training views only.
Keep holdout payloads separately before extraction or composition; do not load a
mixed document and then claim the generator did not see its held-out text. If prior
exposure occurred, record it and reserve a new permitted evaluation set where
possible. Do not claim uncontaminated evaluation without evidence.

Match the actual situation. A prompt to a coding agent can establish a preference;
it does not prove public prose should copy imperative cadence. Record approximate
matches and missing coverage. Explicit selection and exact channel/audience
matching are not semantic retrieval. The current service does not store a register
field: different channels do not establish Gate 2's two-register coverage. Portable
manual records can track reviewed registers; service register coverage stays
unverified until supported evidence exists.

For each rule, record its source, scope and counterexample. Apply current explicit
instructions within factual/provenance/consent constraints; then prefer matched
originals, scoped corrections, broader observations and finally inferred tendencies.
Do not require short sentences, contrasts or slang merely because a historical
profile lists them. Factual sources and voice sources serve different purposes:
verify facts separately; an author's opinion or assessment is not factual authority.

Record Gate 1 and Gate 2 separately from planning. Fewer than 2,000 eligible original
training words or fewer than two supported registers cannot authorize qualified
Generate mode. You may prepare an incomplete plan or inspect an imported draft;
label that state honestly. Importing prose does not pass the gates. Missing target
register retains the standard's Gate 3 warning and documented approximation.

## 2. Build the argument around the reader's problem

1. Open with a recognizable real-life problem and reader stakes. Identify examples
   as observed, attributed, hypothetical or synthetic; never invent the author's
   personal experiences.
2. Explain the mechanism or theory in connected, accessible prose. Define unfamiliar
   terms before specialized examples and connect each step to the opening.
3. Name a real limitation or trade-off. Specificity comes from evidence, not invented
   numbers or a stock contrast.
4. Finish with relevant production-level code or another immediately usable artifact.
   Choose what serves the problem; unnecessary code is not a quality signal.

Carry forward actual opening/outline feedback. Drafting authorization is not author
approval. Use one complete candidate and one consolidated correction pass unless
the task specifies another finite limit; report remaining decisions. Do not add an
automatic approval pause where continued drafting or implementation is authorized.

## 3. Make the practical result inspectable

Record artifact identity/version, contents or accessible location, prerequisites,
usage instructions, expected result and actual verification. Code needs a supported
environment and exercised scenarios; do not label pseudocode, unrun code or a
narrow sample production-ready. For a worksheet, complete a representative case
and a missing-evidence case that cannot yield a successful decision.

Record command/procedure, observed output, evidence location and checks not run.
Operator-reported claims remain assertions without supporting receipts. Neither
this procedure nor the service executes submitted commands merely because an
article contains them. Execution follows host authorization and environment limits.

## 4. Draft and preserve attribution

Compose from the authorized packet and relevant factual sources. Keep held-out
text out of the composing context. Map claims to source IDs/spans where appropriate;
valid citation identity is not proof that a source entails the claim. Check support
separately. New agent prose and rewrites remain AI-generated. Preserve verified human
passages and quotations with actual labels; voice similarity or an approval checkbox
does not establish human editing. Unknown provider/model/tool values stay unknown.

Apply the [annotation scheme](annotation-scheme.md), including Tier 1 block eyebrows
and footer manifest. Freeze the candidate bytes and compute its hash. Every revision
gets a new hash and evaluation; do not reuse a verdict for edited text.

## 5. Evaluate separately and report the real outcome

Use the [evaluation receipt](../templates/article-evaluation.template.md). A separate
authorized portable evaluator may inspect a reserved original holdout in its own
context, but must never paste excerpts into a composing packet or shared candidate
discussion. Record actual separation and prior exposure. A role or endpoint named
evaluator does not establish independence.

Keep the following results separate:

- Structure: opening, stakes, mechanism, usable result and disclosure present.
- Sources: citation integrity, factual support, allowed scope, no foreign/revoked
  evidence, and no unsupported personal claims.
- Holdout: frozen corpus/draft identity, permitted original evaluation sources,
  coverage, actual method and limits. Length/rhythm statistics are descriptive,
  not authenticity scores; absent holdout or permission means incomplete.
- Artifact: observed usability evidence and unsupported environments/cases.
- Human voice: pending unless the actual author gives a verdict for this candidate.

The current local service returns holdout IDs/hashes and aggregate descriptive
metrics only, never held-out excerpts in packets, evaluation responses, exports or
MCP. Its draft is imported, not claimed service-generated. Raw-source access and
externally pasted prose mean it cannot certify non-contamination; independence
remains unverified. Inspect actual installed capabilities before use. No remote
evidence transfer follows from this portable procedure.

On corpus change or revocation, invalidate dependent packets, drafts and evaluations;
remove source-bearing active copies under the agreed retention policy. Do not
reconstruct deleted text from summaries. Local invalidation cannot recall previously
exported files or external originals. Track those separately. Publication and
external provider transmission require applicable authorization.

See the [synthetic worked example](article-worked-example.md): an incomplete voice
corpus paired with a usable worksheet, without invented approval.
