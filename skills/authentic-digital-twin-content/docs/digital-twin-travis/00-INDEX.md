# Digital Twin Travis — Substrate Documents

This directory contains the raw substrate for the **Travis James digital twin**: writing samples, personality data, thought patterns, and contextual signals extracted from the travisjames.ai Claude project.

**Status:** In progress — files added as extraction proceeds. See `STATE.md` for current checkpoint.

**Source:** Claude Desktop project knowledge + past LLM conversations + Claude's persistent memory of Travis + recent conversation transcripts.

**Purpose:** Input to the `authentic-digital-twin-content` skill's Assess phase. These documents are the source-of-truth substrate that the extraction pipeline will analyze to derive voice, tone, diction, thought patterns, and personality-anchored linguistic signatures.

## File Roles

| Filename | Role | Content type |
|---|---|---|
| `00-INDEX.md` | This file | Navigation + status |
| `STATE.md` | Extraction ledger | Karpathy-style progress tracking |
| `SURREAL-MEMORY-FAILURES.log.md` | Failure log | For debugging surreal-memory MCP later |
| `01-personality-profile.md` | Core identity facts | Personality types, professional roles, business context |
| `Travis – Big Five Personality Test.pdf` | Assessment source record | Saved IPIP-NEO-300 result page, 15 November 2026; raw source for the Big Five entries in `01` |
| `02-writing-samples-prompts.md` | First-person prompts | Raw user messages — Travis writing TO an AI |
| `03-writing-samples-corrections.md` | Editorial corrections | Where Travis corrected AI output, showing editorial voice |
| `04-thought-patterns.md` | Reasoning structures | How Travis frames problems, the moves he makes |
| `05-vocabulary-and-diction.md` | Lexicon | Distinctive word choices, technical/business register mixing |
| `06-rhetorical-patterns.md` | Style mechanics | Sentence rhythms, paragraph shapes, emphasis tendencies |
| `07-humor-and-emphasis.md` | Voice texture | Brand of humor, sharp turns, where intensity lives |
| `08-domain-anchors.md` | Subject-matter grounding | Topics Travis is fluent in, vocabulary fields |
| `09-aesthetic-preferences.md` | Taste signals | Brand system, design philosophy, what he flags as good/bad |
| `10-collaboration-style.md` | Working patterns | How Travis directs agents, what he tolerates and what he rejects |
| `11-decision-heuristics.md` | Judgment patterns | Trade-offs surfaced, risk evaluations, hard rules |

Each file is structured for downstream ingestion by either (a) a stylometric extractor reading raw text, or (b) a graph database creating entities and relations.

## Research grounding

The structure draws from three converging frameworks identified in prior research (see `STATE.md`):

1. **Stylometric reliability:** Eder's 2017 work suggests 2,000+ words minimum with diverse register coverage.
2. **TwinVoice (ACL 2026) three-dimension model:** Social, Interpersonal, Narrative persona dimensions are each represented in the document set.
3. **Personality-anchored signals:** ENTP cognitive style, Enneagram 8w7 behavioral patterns, and StrengthsFinder Futurist orientation each have documented linguistic markers that the substrate captures explicitly.


## Personality profile revision — 11 November 2026

`01-personality-profile.md` was refined at Travis’s explicit request using the existing profile, original assessment records, the comprehensive persona-template coverage, prior source review and current self-reports. The current file includes all 34 CliftonStrengths ranks, the SoulTrace result and framework link, communication strengths and development patterns, dated evidence distinctions and stated gaps. Unsupported deterministic and independent-validation claims were corrected. The original source is preserved in ignored private evidence; no other numbered substrate was rewritten. Public publication artifacts omit contact information and third-party identities. Author review and exact-model provenance remain explicitly limited.


## Big Five addition — 6 December 2026

`01-personality-profile.md` was amended at Travis’s request to record his Big Five result. Source: the saved IPIP-NEO-300 result page taken 15 November 2026, kept in this directory as `Travis – Big Five Personality Test.pdf`. The profile now carries the five trait scores (Openness 248, Conscientiousness 257, Extraversion 250, Agreeableness 226, Neuroticism 83, each of 300), all 30 facet scores, the report’s percentile comparisons and its stated caveats. This supersedes the 11 November note that no new assessment was administered and the profile’s earlier “not measured” entry.

Limits: the result is a single self-report administration. The report labels the instrument IPIP-NEO-300 while describing its comparison group as having answered 120 statements; that discrepancy is recorded, not resolved. The profile’s points of contact with CliftonStrengths, SoulTrace and the self-reported types are AI-prepared working interpretation (Anthropic claude-fable-5-2 via Claude Code, AI verbatim) and have not been reviewed by Travis. The older cross-framework comparison table and convergence notes were not re-derived. Documents 02 through 11 were not changed and do not reference the result. No graph projection was updated. The PDF’s page footers contain the private result URL; the profile does not reproduce it.
