# STATE — Substrate Extraction Ledger
## {{AUTHOR_SLUG}}

**Last updated:** {{ISO_DATE}}
**Profile ID / corpus version:** {{PROFILE_ID}} / {{CORPUS_VERSION}}
**Author authorization receipt:** {{PRIVATE_RECEIPT_REFERENCE}}
**Extraction inputs:** {{ACTIVE_SOURCE_IDS_AND_HASHES}}
**Human voice verdict:** {{PENDING_OR_ACTUAL_AUTHOR_VERDICT_WITH_RECEIPT}}

---

## Status: {{COMPLETE | IN PROGRESS — STEP N OF M}}

{{NARRATIVE_SUMMARY — where the extraction stands and what was just completed}}

---

## Document Manifest

| # | File | Status |
|---|---|---|
| 0 | `00-INDEX.md` | {{✅ or pending}} |
| - | `STATE.md` | ✅ |
| 1 | `01-personality-profile.md` | {{✅ or pending}} |
| 2 | `02-writing-samples-prompts.md` | {{✅ or pending}} |
| 3 | `03-writing-samples-corrections.md` | {{✅ or pending}} |
| 4 | `04-thought-patterns.md` | {{✅ or pending}} |
| 5 | `05-vocabulary-and-diction.md` | {{✅ or pending}} |
| 6 | `06-rhetorical-patterns.md` | {{✅ or pending}} |
| 7 | `07-humor-and-emphasis.md` | {{✅ or pending}} |
| 8 | `08-domain-anchors.md` | {{✅ or pending}} |
| 9 | `09-aesthetic-preferences.md` | {{✅ or pending}} |
| 10 | `10-collaboration-style.md` | {{✅ or pending}} |
| 11 | `11-decision-heuristics.md` | {{✅ or pending}} |

**Total substrate:** {{WORD_COUNT}} words across 11 numbered documents (descriptive
size only; this is not the Gate 1 eligible-original-word count).

---

## Reliability Gates

| Gate | Threshold | Status |
|---|---|---|
| Sample volume (docs 02 + 03) | ≥ 2,000 eligible reviewed human-original training words | {{PASS / FAIL / NOT_REVIEWED}} |
| Register coverage | ≥ 2 registers | {{PASS / FAIL}} |
| Target surface/register | Coverage checked for {{SURFACE}} | {{COVERED / WARNING_WITH_APPROXIMATION}} |

The volume and register-coverage gates must pass before Generate mode can run.
Missing target-register coverage produces the standard's Gate 3 warning.

**Eligible word count:** {{COUNT}}. Count whitespace-separated words only in
confirmed, valid UTF-8 `human_original` spans of active training sources permitted
for `voice_analysis`. Anchor offsets to source hashes. Exclude AI, quoted, edited-AI,
unreviewed/uncovered, duplicate, held-out and annotation text. Record the reviewed
span receipts and counting method: {{PRIVATE_RECEIPTS_AND_METHOD}}.

## Evidence lifecycle and evaluation

| Item | State / receipt |
|---|---|
| Allowed uses and approved source/destination scope | {{AUTHORIZATION_REFERENCES}} |
| Held-out selection (IDs/hashes only; exclude raw text from generation) | {{PRIVATE_EVALUATION_SET_REFERENCE_OR_UNAVAILABLE_REASON}} |
| Frozen version evaluated / evaluation outcome | {{VERSION_AND_ACTUAL_RECEIPT_OR_NOT_RUN}} |
| Revoked sources / permitted tombstones | {{METADATA_ONLY_RECEIPTS_OR_NONE}} |
| Invalidated rules, drafts, graphs and jobs | {{IDS_VERSIONS_AND_REBUILD_STATUS_OR_NONE}} |
| Remote projections / deletion receipts | {{DISABLED_UNVERIFIED_PENDING_FAILED_OR_COMPLETED_WITH_EVIDENCE}} |

A completed inventory or structural check is not human voice acceptance. The
uncomfortable result is a passing count based on generated or revoked evidence;
recompute the gates after source or permission changes and retain unresolved states.

---

## Personality Frameworks Used

| Framework | Result | Date taken | Notes |
|---|---|---|---|
| {{MBTI / Enneagram / CliftonStrengths / SoulTrace / etc.}} | {{Result}} | {{Date}} | {{Notes}} |

---

## Open Questions For Downstream Phases

{{Bullet list of questions extraction surfaced but didn't answer — belong in Assess or Plan downstream}}

---

## Re-Extraction Triggers

Re-extract when:

- The author retakes a personality assessment and results shift materially
- The author adopts a new register (starts writing in a new domain)
- The author flags published content as "off voice"
- Six to twelve months elapse since last extraction
