# Evidence handoff — {{PROFILE_ID}} / {{SOURCE_ID}}

This private record is a template, not consent or authorship evidence. Fill it from
actual collection/review receipts. Unresolved values stay `unknown` or `pending`.
Do not copy private sources into the distributed skill. A rich-looking record with
invented review or source authority is worse than a visible gap.

## Scope and source receipt

| Field | Recorded value |
|---|---|
| Profile ID / corpus version | {{PROFILE_ID}} / {{VERSION}} |
| Author and representative authority | {{AUTHOR_AND_AUTHORIZATION_RECEIPT}} |
| Task / collector / collection outcome | {{TASK_ROLE_AND_ACTUAL_RESULT}} |
| Connector or local source / item revision | {{SOURCE_ORIGIN_AND_REVISION}} |
| Retrieval time / source time | {{RETRIEVED_AT}} / {{OCCURRED_AT_OR_UNKNOWN}} |
| Channel / audience / register | {{CHANNEL}} / {{AUDIENCE}} / {{REGISTER}} |
| Exact raw source location / SHA-256 | {{PRIVATE_LOCATION}} / {{HASH_OF_ORIGINAL_BYTES}} |
| Allowed uses / approved destinations | {{PURPOSES}} / {{DESTINATION_AUTHORIZATION}} |
| Retention / deletion requirements | {{POLICY_AND_REVIEW_OWNER}} |
| Duplicate or revision relationship | {{PRIOR_RECORD_OR_NONE}} |
| Training or held-out / rationale | {{SPLIT}} / {{SELECTION_RATIONALE}} |
| Reviewed spans / confirmation receipt | {{HASH_ANCHORED_SPANS}} / {{REVIEWER_TIME_AND_CONFIRMATION}} |
| Eligible original words / method | {{COUNT_OR_ZERO}} / UTF-8 reviewed-span whitespace count |
| Derived artifacts / projection receipts | {{ARTIFACT_IDS_VERSIONS_AND_ACTUAL_STATES}} |
| Pending decisions | {{UNRESOLVED_SOURCE_PERMISSION_OR_REVIEW_GAPS}} |

The service `EvidenceInput` carries `source_id`, exact `text`, `authorship`,
`context` (`channel`, `audience`, nullable `occurred_at`), `permissions`
(`consent_confirmed`, `allowed_uses`, `source_authority`), `split`, optional
`reviewed_spans` and `span_review_confirmed`. Profile/tenant identity comes from the
selected scoped operation, not untrusted input fields. The service supplies IDs,
hashes, version and reviewer stamps; retain richer origin/authorization receipts
alongside the canonical private substrate. Do not assume every receipt field is a
supported API request field.

## Synthetic worked span review

This is an AI-generated test fixture for fictional profile `sample-mira`; the
authorship labels below are simulated assertions for testing only, not authentic
human evidence. A second fictional profile `sample-dev` must not inherit its sources,
rules or evaluation. Neither profile inherits the Travis reference substrate.

Exact fixture text is the JSON string `"Café plans work.\nQuoted claim.\nAI draft."`.
No trailing newline is present. It contains 41 UTF-8 bytes: `é` takes two bytes.
Its SHA-256 is `2f8f6a5b4415bffa0336a183e4d1c1fccab39df08b2a69c1ca50668a72329a18`.

```json
{
  "source_id": "synthetic:mira:mixed:1",
  "text": "Café plans work.\nQuoted claim.\nAI draft.",
  "authorship": "uncertain",
  "context": {
    "channel": "synthetic-correspondence",
    "audience": "fictional-project-team",
    "occurred_at": null
  },
  "permissions": {
    "consent_confirmed": true,
    "allowed_uses": ["voice_analysis"],
    "source_authority": "Synthetic test data only; no real person or account"
  },
  "split": "training",
  "reviewed_spans": [
    {"start_byte": 0, "end_byte": 17, "authorship": "human_original"},
    {"start_byte": 18, "end_byte": 31, "authorship": "quoted"},
    {"start_byte": 32, "end_byte": 41, "authorship": "ai_generated"}
  ],
  "span_review_confirmed": true
}
```

Expected eligibility is **3 words**, from `Café plans work.` only. The quote and AI
span add zero. This tiny fixture fails the 2,000-word and two-register gates; it is
not a complete author substrate. Its source hash must be computed from the exact
UTF-8 string before review; do not copy an unrelated hash or count JavaScript UTF-16
indices as UTF-8 byte offsets.

Expected lifecycle outcomes for the integration/evaluation owner:

| Scenario | Required outcome |
|---|---|
| Same profile/source/content imported twice | One evidence identity/count contribution; report reuse |
| `reviewed_spans: []`, confirmation false | Accepted unreviewed evidence contributes zero original words |
| Nonempty spans, confirmation false | Invalid review; do not silently confirm it |
| The same reviewed fixture marked `held_out` | Zero training words; excluded from extraction/generation |
| `voice_analysis` permission absent | Zero original training word credit |
| Boundary inside the two-byte `é`, overlap, out-of-range span | Invalid review; no partial record |
| Source bytes changed | New identity/hash review; old offsets cannot be reused implicitly |
| Source revoked after rebuild starts | Payload removed; new corpus version; stale publication invalidated |
| Remote purge admitted but not completed | Local removal recorded; remote cleanup stays pending/unknown |

Record observed outputs separately from these expected outcomes. The example is
not an executed test receipt or a human voice verdict.
