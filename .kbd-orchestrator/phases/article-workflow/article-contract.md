# Frozen article core DTO contract

All JSON uses snake_case. New types public via adt_core::*; no new dependencies.

Store methods take `&Principal, &str profile_id` plus:
- `prepare_article(..., input: &ArticlePrepareInput) -> Result<ArticlePacket>`
- `list_articles(...) -> Result<Vec<ArticleMetadata>>`
- `article_metadata(..., article_id: &str) -> Result<ArticleMetadata>` (even invalidated; safe MCP)
- `article_packet(..., article_id: &str) -> Result<ArticlePacket>`
- `submit_article_draft(..., article_id: &str, input: &ArticleDraftInput) -> Result<ArticlePacket>`
- `article_evaluation(..., article_id: &str) -> Result<ArticleEvaluation>` (evaluation generated/stored at successful draft import, GET only reads)
- `export_article(..., article_id: &str) -> Result<ArticleExport>`

`ArticlePrepareInput { expected_version: u64, evidence_ids: Vec<String>, brief: ArticleBrief }`
`ArticleBrief { title, reader_problem, reader_stakes, audience, channel, purpose, mechanism, desired_artifact: String }`

`ArticleMetadata { id, profile_id, tenant_id: String, profile_version: u64, revision: u64, status: ArticleStatus(prepared|drafted|invalidated), created_at, updated_at: String, draft_sha256: Option<String> }`
`ArticlePacket { metadata: ArticleMetadata, brief: ArticleBrief, corpus_sha256: String, excerpts: Vec<ArticleExcerpt>, coverage: ArticleCoverage, warnings: Vec<String>, draft: Option<ArticleDraft> }`
`ArticleExcerpt { evidence_id, source_id, content_sha256: String, start_byte, end_byte: usize, text: String, channel, audience, selection_reason: String, context_matched: bool }`
`ArticleCoverage { eligible_original_words: usize, selected_original_words: usize, distinct_channels: usize, word_gate_met: bool, register_gate: String(always unverified; channels do not certify register), target_context_matched: bool }`
Training selection rejects any selected ineligible source, including held-out duplicate hash; duplicate selected hashes contribute/expose once. Only original reviewed spans, voice_analysis + generation uses, current consent. Missing context produces warning, not invented match. Corpus coverage counts eligible unique hashes; 2000 word threshold. Existing model has no explicit register field, therefore two-register gate unverified (channel diversity shown transparently).

`ArticleDraftInput { expected_version: u64, expected_revision: u64, opening, mechanism, conclusion: String, citations: Vec<ArticleCitation>, provenance: ArticleProvenance, artifact: ArticleArtifact }`
`ArticleCitation { section: ArticleSection(opening|mechanism|conclusion), claim, evidence_id, content_sha256: String, start_byte, end_byte: usize }`
Cited claim must be substring of named section; exact full prepared excerpt span/hash must match. At least one citation required. This proves reference integrity, never entailment.
`ArticleProvenance { authorship: ArticleAuthorship(ai_generated|unknown), provider, model, tool: Option<String> }` (caller-reported, not verified)
`ArticleArtifact { description, content, use_instructions, expected_result: String, verification: ArticleArtifactVerification }`
`ArticleArtifactVerification { status: ArticleVerificationStatus(not_run|pass|fail|inconclusive), method, observed_result: String }`
Artifact fields may be empty to represent incomplete work; checks show gaps. Pass requires nonempty method and observed_result but stays operator_reported, never executed by service.
`ArticleDraft { revision: u64, sha256, imported_at: String, input: ArticleDraftInput }`

`ArticleEvaluation { article_id: String, profile_version, revision: u64, draft_sha256, corpus_sha256, evaluated_at: String, draft_metrics: ArticleMetrics, held_out: Vec<ArticleHoldoutMetric>, held_out_metrics: ArticleMetrics, checks: Vec<ArticleCheck>, status: String(incomplete|structural_checks_passed), human_voice_verdict: String(pending), evaluator_independence: String(unverified), artifact_verification: String(operator_reported), limitations: Vec<String> }`
`ArticleMetrics { words, sentences, characters: usize, mean_word_characters, mean_sentence_words: f64 }`
`ArticleHoldoutMetric { evidence_id, content_sha256: String, metrics: ArticleMetrics }`
`ArticleCheck { name, status, detail: String }` status pass|incomplete|unverified. No held-out text in any article output. Evaluation-only evidence must have evaluation use + reviewed original held_out spans; any hash shared with training excluded. Dedup hashes. Missing samples incomplete. Metrics descriptive, no fidelity score. Draft revision computes new evaluation and replaces prior body/hash. All article private bodies clear atomically on any corpus mutation.

`ArticleExport { markdown: String, manifest: ArticleExportManifest }`
`ArticleExportManifest { metadata: ArticleMetadata, corpus_sha256, draft_sha256: String, provenance: ArticleProvenance, provenance_basis: String(caller_reported), citations: Vec<ArticleCitation>, artifact_verification: ArticleArtifactVerification, artifact_verification_basis: String(operator_reported_not_executed), evaluation_status: String, human_voice_verdict: String(pending), limitations: Vec<String> }`
No held-out IDs/text in packet/export. Export Markdown includes supplied sections, artifact content/instructions/results, AI/unknown authorship disclosure, current draft hash and a warning that production quality/human voice remain unverified. It does not inject source excerpts.

Bounds: <=64 explicit evidence IDs; <=128 selected excerpts and 256KiB combined selected text; per brief field <=4096 (title256/channel256/audience512); each draft section <=128KiB; artifact content<=256KiB, other artifact fields<=8192; <=128 citations, claim<=4096; optional provenance fields<=256. Source payload bounds retain existing trust-boundary conventions. Current corpus version and expected article revision mandatory to prevent stale overwrites.
