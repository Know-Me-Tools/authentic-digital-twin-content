export interface ArticleBrief {
  title: string; reader_problem: string; reader_stakes: string; audience: string;
  channel: string; purpose: string; mechanism: string; desired_artifact: string;
}
export interface ArticlePrepareInput { expected_version: number; evidence_ids: string[]; brief: ArticleBrief }
export interface ArticleMetadata {
  id: string; profile_id: string; tenant_id: string; profile_version: number; revision: number;
  status: 'prepared' | 'drafted' | 'invalidated'; created_at: string; updated_at: string; draft_sha256: string | null;
}
export interface ArticleExcerpt {
  evidence_id: string; source_id: string; content_sha256: string; start_byte: number; end_byte: number;
  text: string; channel: string; audience: string; selection_reason: string; context_matched: boolean;
}
export interface ArticleCitation {
  section: 'opening' | 'mechanism' | 'conclusion'; claim: string; evidence_id: string;
  content_sha256: string; start_byte: number; end_byte: number;
}
export interface ArticleProvenance { authorship: 'ai_generated' | 'unknown'; provider: string | null; model: string | null; tool: string | null }
export interface ArticleArtifactVerification { status: 'not_run' | 'pass' | 'fail' | 'inconclusive'; method: string; observed_result: string }
export interface ArticleArtifact {
  description: string; content: string; use_instructions: string; expected_result: string;
  verification: ArticleArtifactVerification;
}
export interface ArticleDraftInput {
  expected_version: number; expected_revision: number; opening: string; mechanism: string; conclusion: string;
  citations: ArticleCitation[]; provenance: ArticleProvenance; artifact: ArticleArtifact;
}
export interface ArticleDraft { revision: number; sha256: string; imported_at: string; input: ArticleDraftInput }
export interface ArticleCompositionAttempt {
  request_id: string; request_sha256: string; destination_sha256: string;
  profile_version: number; article_revision: number; status: 'pending' | 'succeeded' | 'failed' | 'uncertain';
  created_at: string; updated_at: string; response_sha256: string | null; draft_sha256: string | null;
}
export interface ArticleCompositionPreview {
  available: boolean; reason: string; expected_version: number; expected_revision: number;
  provider: string | null; model: string | null; destination: string | null; retention_scope: string | null;
  request_sha256: string | null; request: Record<string, unknown> | null; attempt: ArticleCompositionAttempt | null;
}
export interface ArticleComposeInput {
  expected_version: number; expected_revision: number; request_sha256: string; request_id: string;
}
export interface ArticlePacket {
  metadata: ArticleMetadata; brief: ArticleBrief; corpus_sha256: string; excerpts: ArticleExcerpt[];
  coverage: { eligible_original_words: number; selected_original_words: number; distinct_channels: number; word_gate_met: boolean; register_gate: string; target_context_matched: boolean };
  warnings: string[]; draft: ArticleDraft | null;
  composition_attempt?: ArticleCompositionAttempt | null;
}
export interface ArticleMetrics { words: number; sentences: number; characters: number; mean_word_characters: number; mean_sentence_words: number }
export interface ArticleEvaluation {
  article_id: string; profile_version: number; revision: number; draft_sha256: string; corpus_sha256: string; evaluated_at: string;
  draft_metrics: ArticleMetrics; held_out: { evidence_id: string; content_sha256: string; metrics: ArticleMetrics }[];
  held_out_metrics: ArticleMetrics; checks: { name: string; status: string; detail: string }[];
  status: string; human_voice_verdict: string; evaluator_independence: string; artifact_verification: string; limitations: string[];
}
export interface ArticleExport {
  markdown: string;
  manifest: {
    metadata: ArticleMetadata; corpus_sha256: string; draft_sha256: string; provenance: ArticleProvenance;
    provenance_basis: string; citations: ArticleCitation[]; artifact_verification: ArticleArtifactVerification;
    artifact_verification_basis: string; evaluation_status: string; human_voice_verdict: string; limitations: string[];
    composition_attempt?: ArticleCompositionAttempt | null;
  };
}
