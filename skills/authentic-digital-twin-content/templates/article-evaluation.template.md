# Private article evaluation — {{ARTICLE_ID}} / {{EVALUATION_ID}}

Evaluator-only record, separate from composition. No held-out excerpts belong here.
The template cannot establish independence, permission, authorship or acceptance.
Record observations rather than desired results.

## Frozen identities and access

| Field | Value |
|---|---|
| Profile / corpus version | {{PROFILE_ID_AND_VERSION}} |
| Candidate revision / computed hash | {{REVISION_SHA256_OR_NOT_COMPUTED}} |
| Corpus/source-set identity | {{MANIFEST_HASH_OR_NOT_COMPUTED}} |
| Evaluator / method / time | {{ACTUAL_IDENTITY_METHOD_TIME_OR_UNKNOWN}} |
| Context separation / prior exposure | {{ACTUAL_SEPARATION_AND_KNOWN_EXPOSURE}} |
| Independence | {{UNVERIFIED_OR_PRECISE_SUPPORTED_SCOPE}} |
| Evaluation authorization | {{CONSENT_AND_EVALUATION_USE_RECEIPT}} |
| Contamination limitation | {{PRIOR_ACCESS_OR_IMPORTED_TEXT_NOT_RULED_OUT}} |

## Held-out inventory — evaluator only

| Source ID / hash | Reviewed original spans / confirmation | Consent / evaluation permission | Register/context coverage | Inclusion or gap reason |
|---|---|---|---|---|
| {{SOURCE_AND_HASH_OR_NONE}} | {{OFFSETS_AND_RECEIPT}} | {{ACTUAL_SCOPE}} | {{CONTEXT}} | {{REASON}} |

Use authorized active held-out originals with confirmed review and evaluation
permission. Exclude training duplicates, quotes, AI and unreviewed text. Do not move
these identities into composition. The service returns identities/hashes and
aggregate descriptive metrics only, never excerpts. A portable evaluator's raw
access needs separate authorization and a separate context. Missing sources or
permissions means incomplete evaluation, not permission to reuse training data.

## Findings

Use `pass`, `fail`, `incomplete` or `not_run`; cite candidate location and evidence.
Descriptive metrics are not quality verdicts.

| Dimension | Observation / method / evidence | Outcome | Action |
|---|---|---|---|
| Recognizable problem and stakes | {{OBSERVATION}} | {{STATUS}} | {{ACTION_OR_NONE}} |
| Accessible connected mechanism | {{OBSERVATION}} | {{STATUS}} | {{ACTION_OR_NONE}} |
| Citation integrity and claim support | {{CHECK_SEPARATELY}} | {{STATUS}} | {{ACTION_OR_NONE}} |
| Attribution / unsupported personal claims | {{OBSERVATION}} | {{STATUS}} | {{ACTION_OR_NONE}} |
| Isolation / consent / corpus currency | {{OBSERVATION}} | {{STATUS}} | {{ACTION_OR_NONE}} |
| Situation and register coverage | {{OBSERVATION_AND_GAPS}} | {{STATUS}} | {{ACTION_OR_NONE}} |
| Held-out assessment | {{METHOD_AGGREGATES_LIMITS_NO_EXCERPTS}} | {{STATUS}} | {{ACTION_OR_NONE}} |
| Usable artifact | {{PROCEDURE_EXPECTED_AND_OBSERVED_RESULT}} | {{STATUS}} | {{ACTION_OR_NONE}} |
| Verification provenance | {{OPERATOR_REPORTED_OR_LINKED_RECEIPT}} | {{STATUS}} | {{ACTION_OR_NONE}} |
| Contribution disclosure / manifest | {{OBSERVATION}} | {{STATUS}} | {{ACTION_OR_NONE}} |

## Bounded revision and decision

| Field | Value |
|---|---|
| Allowed / actual correction passes | {{LIMIT_AND_ACTUAL}} |
| Findings addressed / unresolved | {{FINDINGS_AND_STATUS}} |
| Revised candidate hash | {{COMPUTED_HASH_OR_NO_REVISION}} |
| New evaluation after revision | {{REFERENCE_OR_REQUIRED_NOT_RUN}} |
| Structure / sources / artifact | {{SEPARATE_DISPOSITIONS}} |
| Human voice verdict | {{PENDING_OR_ACTUAL_AUTHOR_RECEIPT_FOR_THIS_HASH}} |
| Production-readiness claim | {{UNVERIFIED_OR_EXACT_ENVIRONMENT_AND_EVIDENCE}} |
| Publication authorization | {{SEPARATE_DESTINATION_RECEIPT_OR_NONE}} |
| Revocation/version state | {{CURRENT_OR_INVALID_WITH_CAUSE}} |

The uncomfortable failure is a positive aggregate description concealing a source
leak or invented personal claim. Isolation/provenance failures block acceptance;
sentence-length statistics do not cancel them. No automated or model judgment turns
an imported/generated draft into human-authored text.
