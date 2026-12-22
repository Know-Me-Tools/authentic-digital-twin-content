# Local article API

The article workflow prepares a source-attributed writing packet, imports a draft,
records a descriptive evaluation and exports the current result. Preparation and
manual import work with all remote integrations disabled. Optional stateless
composition requires an explicit qualified destination and profile grant; see
[its configuration and API contract](../storage/composition.md). The service never
executes an artifact command or certifies human voice. The uncomfortable limit is that correct
citations and a complete worksheet can accompany a weak or factually wrong
article; structural results must not be presented as quality approval.

Use the existing bearer principal and profile grants. A profile display name is
not an identity key. The HTTP host/origin allowlists and request-size limit apply
to every route. All responses use `Cache-Control: no-store`. Source-bearing
content is REST-only; MCP article tools expose metadata only.

## Routes

All paths below are relative to `/api/v1/profiles/{profile_id}/articles`.

| Method and path | Request | Result |
|---|---|---|
| POST `/` | `ArticlePrepareInput` | Current `ArticlePacket` |
| GET `/` | None | `{ "articles": [ArticleMetadata] }` |
| GET `/{article_id}` | None | Current `ArticlePacket` |
| POST `/{article_id}/draft` | `ArticleDraftInput` | Revised `ArticlePacket` |
| GET `/{article_id}/composition` | None | Scoped availability and exact composition request preview |
| POST `/{article_id}/compose` | Expected version/revision, preview hash, request ID | Composed `ArticlePacket` on success |
| GET `/{article_id}/evaluation` | None | Evaluation recorded at the latest draft import |
| GET `/{article_id}/export` | None | `{ "markdown": "...", "manifest": {...} }` |

Successful responses are HTTP 200. Invalid JSON or citation/input validation is
400; absent or unauthorized resources are 404; stale corpus/article revisions
and invalidated content are 409. Missing/invalid bearer credentials are 401.
No evaluation GET causes inference or other remote work.
Composition preview also performs no outbound request or credential resolution.
Dispatch uses the current preview hash and durable request identity; unknown
outcomes are not retried automatically. Its errors and receipt statuses are
documented in the composition contract.

## Prepare an article

First obtain current profile version and authorized evidence IDs from the
existing profile/evidence API. Submit this shape, replacing illustrative IDs and
version with observed values:

```json
{
  "expected_version": 7,
  "evidence_ids": ["observed-evidence-id"],
  "brief": {
    "title": "Making a decision when the constraints disagree",
    "reader_problem": "The team repeats a meeting because no one recorded the conditions a choice must satisfy.",
    "reader_stakes": "A vague agreement delays the next useful action.",
    "audience": "team leads",
    "channel": "article",
    "purpose": "Help readers make an explicit, evidence-backed choice.",
    "mechanism": "List constraints, test each option against them, and keep unresolved results visible.",
    "desired_artifact": "An editable decision worksheet with instructions and a completed example."
  }
}
```

The packet carries `metadata`, `brief`, `corpus_sha256`, `excerpts`, `coverage`,
`warnings`, optional `draft` and optional `composition_attempt`. Each excerpt records exact source ID/hash and
UTF-8 byte offsets, original text, channel/audience, context match and selection
reason. Only consented, reviewed human-original training spans with both
`voice_analysis` and `generation` permission are selected. Held-out duplicate
hashes exclude corresponding training sources. Quotations, AI text, unreviewed
and foreign-profile evidence cannot become original voice examples.

Selection is explicit. Exact channel/audience matching explains situational fit;
this is not semantic search or an inferred personality model. The word gate is
reported against 2,000 eligible unique original words. Channel diversity does
not prove two registers, so the register gate remains unverified. An incomplete
packet is useful for planning and must not be labeled a qualified author model.

## Import a draft

The draft request requires the packet's `metadata.profile_version` and
`metadata.revision`, plus `opening`, `mechanism`, `conclusion`, `citations`,
`provenance` and `artifact`.

Each citation contains `section` (`opening`, `mechanism` or `conclusion`), a
`claim` occurring verbatim in that section, and an exact prepared excerpt's
`evidence_id`, `content_sha256`, `start_byte` and `end_byte`. At least one citation
is required. This validates reference integrity; it does not establish that the
source logically entails the claim or independently verifies a factual claim.

Provenance contains `authorship` (`ai_generated` or `unknown`) and nullable
`provider`, `model`, `tool`. These are caller-reported values. Unknown values
stay null. Import does not assert human authorship, add a training sample or run
the configured UAR.

The artifact contains `description`, `content`, `use_instructions`,
`expected_result` and `verification`. Verification contains `status`
(`not_run`, `pass`, `fail`, `inconclusive`), `method` and `observed_result`.
A reported pass needs a method/result but remains an operator assertion: the
service never runs commands or code from these fields. Missing artifact work is
permitted as an incomplete draft and remains visible in evaluation/export.

A successful import increments article revision, hashes the new draft and
replaces the evaluation with one bound to that hash and corpus version.
Submitting an old expected revision fails instead of overwriting a newer draft.

## Evaluate and export

The evaluation returns source IDs/hashes and aggregate descriptive metrics only
for current, original, reviewed held-out evidence with `evaluation` permission.
It excludes hashes shared with training evidence. It never returns held-out
excerpts; the writing packet and export do not receive held-out IDs or text.
Mean word/sentence length is descriptive, not an authenticity score.

`human_voice_verdict` remains `pending`; `evaluator_independence` is `unverified`.
Existing authorized raw-evidence access and arbitrary imported text mean this
service cannot prove that an outside composer never saw a held-out sample.
Evaluation status distinguishes missing work from passed structural checks;
neither status certifies factual accuracy, production readiness or natural voice.

Export provides Markdown and a provenance manifest with current draft/corpus
hashes, source citation offsets, contribution metadata, an optional composition
attempt receipt and operator-reported artifact verification. A host-observed
composition receipt applies only when its draft hash matches the current draft;
manual revisions return to caller-reported provenance. The manifest's
`composition_attempt` is always the latest attempt, so compare its draft hash with
`draft_sha256` before relying on it. The admin may download these bytes.
Downloaded user copies cannot be recalled by later local deletion.

Any corpus mutation invalidates previous article versions and atomically clears
their private brief, excerpts, draft and evaluation payloads. Metadata-only
composition attempt history remains, without prompt or response bodies. Metadata remains
inspectable; stale content/evaluation/export requests fail. Prepare a new packet
from current evidence rather than reusing invalidated text.

## MCP

The existing Streamable HTTP `/mcp` transport adds:

| Tool | Arguments | Result |
|---|---|---|
| `list_articles` | `{ "profile_id": "observed-profile-id" }` | `{ "articles": [ArticleMetadata] }` |
| `get_article_status` | `{ "profile_id": "observed-profile-id", "article_id": "observed-article-id" }` | `ArticleMetadata` |

Article metadata contains IDs, profile version, revision, status, timestamps and
optional draft hash. No title, source excerpt, claim, draft or evaluation body is
returned. No article mutation tool accepts private input over MCP. Existing
principal-bound session/replay checks still apply; no stdio transport is added.

## Boundary verification

`crates/adt-server/tests/article.rs` exercises an actual server child process,
HTTP/MCP, canonical files and restart using synthetic authors. It covers mixed
span selection, held-out duplicate rejection, citation/provenance rejection,
evaluation permission, revision/hash fencing, no-store views, cross-profile and
cross-tenant denial, deletion scans and metadata replay. The integrator runs it
with the completed workspace gate and records actual results. Test source alone
is not a passing test receipt. Live UAR, remote SurrealDB, human voice acceptance
and native Windows/Linux execution remain separate unverified gates.

Implementation API references were checked through Context7 against official
[Axum extractor documentation](https://github.com/tokio-rs/axum/blob/main/axum/src/docs/extract.md)
and the official [Rust MCP SDK](https://github.com/modelcontextprotocol/rust-sdk).
Existing exact workspace pins and the implemented protocol matrix remain
authoritative; this feature does not change SDK versions or transport semantics.
