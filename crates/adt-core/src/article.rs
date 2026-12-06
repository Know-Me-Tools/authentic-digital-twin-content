//! Local article preparation and imported-draft evaluation. No inference or code execution.
use crate::store::{State, authorize, now};
use crate::*;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use uuid::Uuid;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ArticleBrief {
    pub title: String,
    pub reader_problem: String,
    pub reader_stakes: String,
    pub audience: String,
    pub channel: String,
    pub purpose: String,
    pub mechanism: String,
    pub desired_artifact: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ArticlePrepareInput {
    pub expected_version: u64,
    pub evidence_ids: Vec<String>,
    pub brief: ArticleBrief,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ArticleStatus {
    Prepared,
    Drafted,
    Invalidated,
}

/// Safe transport projection. No title, source, draft or evaluation payload.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ArticleMetadata {
    pub id: String,
    pub profile_id: String,
    pub tenant_id: String,
    pub profile_version: u64,
    pub revision: u64,
    pub status: ArticleStatus,
    pub created_at: String,
    pub updated_at: String,
    pub draft_sha256: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ArticleExcerpt {
    pub evidence_id: String,
    pub source_id: String,
    pub content_sha256: String,
    pub start_byte: usize,
    pub end_byte: usize,
    pub text: String,
    pub channel: String,
    pub audience: String,
    pub selection_reason: String,
    pub context_matched: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ArticleCoverage {
    pub eligible_original_words: usize,
    pub selected_original_words: usize,
    pub distinct_channels: usize,
    pub word_gate_met: bool,
    pub register_gate: String,
    pub target_context_matched: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ArticlePacket {
    pub metadata: ArticleMetadata,
    pub brief: ArticleBrief,
    pub corpus_sha256: String,
    pub excerpts: Vec<ArticleExcerpt>,
    pub coverage: ArticleCoverage,
    pub warnings: Vec<String>,
    pub draft: Option<ArticleDraft>,
    #[serde(default)]
    pub composition_attempt: Option<ArticleCompositionAttempt>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ArticleCompositionStatus {
    Pending,
    Succeeded,
    Failed,
    Uncertain,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ArticleCompositionStartInput {
    pub expected_version: u64,
    pub expected_revision: u64,
    pub request_id: String,
    pub request_sha256: String,
    pub destination_sha256: String,
}

/// Retained request identity and outcome only; never prompt or response bodies.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ArticleCompositionAttempt {
    pub request_id: String,
    pub request_sha256: String,
    pub destination_sha256: String,
    pub profile_version: u64,
    pub article_revision: u64,
    pub status: ArticleCompositionStatus,
    pub created_at: String,
    pub updated_at: String,
    pub response_sha256: Option<String>,
    pub draft_sha256: Option<String>,
}

const MAX_COMPOSITION_ATTEMPTS: usize = 16;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ArticleSection {
    Opening,
    Mechanism,
    Conclusion,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ArticleCitation {
    pub section: ArticleSection,
    pub claim: String,
    pub evidence_id: String,
    pub content_sha256: String,
    pub start_byte: usize,
    pub end_byte: usize,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ArticleAuthorship {
    AiGenerated,
    Unknown,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ArticleProvenance {
    pub authorship: ArticleAuthorship,
    pub provider: Option<String>,
    pub model: Option<String>,
    pub tool: Option<String>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ArticleVerificationStatus {
    NotRun,
    Pass,
    Fail,
    Inconclusive,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ArticleArtifactVerification {
    pub status: ArticleVerificationStatus,
    pub method: String,
    pub observed_result: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ArticleArtifact {
    pub description: String,
    pub content: String,
    pub use_instructions: String,
    pub expected_result: String,
    pub verification: ArticleArtifactVerification,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ArticleDraftInput {
    pub expected_version: u64,
    pub expected_revision: u64,
    pub opening: String,
    pub mechanism: String,
    pub conclusion: String,
    pub citations: Vec<ArticleCitation>,
    pub provenance: ArticleProvenance,
    pub artifact: ArticleArtifact,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ArticleDraft {
    pub revision: u64,
    pub sha256: String,
    pub imported_at: String,
    pub input: ArticleDraftInput,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ArticleMetrics {
    pub words: usize,
    pub sentences: usize,
    pub characters: usize,
    pub mean_word_characters: f64,
    pub mean_sentence_words: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ArticleHoldoutMetric {
    pub evidence_id: String,
    pub content_sha256: String,
    pub metrics: ArticleMetrics,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ArticleCheck {
    pub name: String,
    pub status: String,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ArticleEvaluation {
    pub article_id: String,
    pub profile_version: u64,
    pub revision: u64,
    pub draft_sha256: String,
    pub corpus_sha256: String,
    pub evaluated_at: String,
    pub draft_metrics: ArticleMetrics,
    pub held_out: Vec<ArticleHoldoutMetric>,
    pub held_out_metrics: ArticleMetrics,
    pub checks: Vec<ArticleCheck>,
    pub status: String,
    pub human_voice_verdict: String,
    pub evaluator_independence: String,
    pub artifact_verification: String,
    pub limitations: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ArticleExportManifest {
    pub metadata: ArticleMetadata,
    pub corpus_sha256: String,
    pub draft_sha256: String,
    pub provenance: ArticleProvenance,
    pub provenance_basis: String,
    pub citations: Vec<ArticleCitation>,
    pub artifact_verification: ArticleArtifactVerification,
    pub artifact_verification_basis: String,
    pub evaluation_status: String,
    pub human_voice_verdict: String,
    pub limitations: Vec<String>,
    #[serde(default)]
    pub composition_attempt: Option<ArticleCompositionAttempt>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ArticleExport {
    pub markdown: String,
    pub manifest: ArticleExportManifest,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ArticleRecord {
    metadata: ArticleMetadata,
    payload: Option<ArticlePayload>,
    #[serde(default)]
    composition_attempts: Vec<ArticleCompositionAttempt>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ArticlePayload {
    brief: ArticleBrief,
    corpus_sha256: String,
    excerpts: Vec<ArticleExcerpt>,
    coverage: ArticleCoverage,
    warnings: Vec<String>,
    draft: Option<ArticleDraft>,
    evaluation: Option<ArticleEvaluation>,
}

impl Store {
    pub fn prepare_article(
        &self,
        principal: &Principal,
        profile_id: &str,
        input: &ArticlePrepareInput,
    ) -> Result<ArticlePacket> {
        self.get_profile(principal, profile_id)?;
        validate_prepare(input)?;
        self.transact(|state| {
            let profile = authorize(state, principal, profile_id)?;
            if profile.version != input.expected_version {
                return Err(Error::Conflict);
            }
            let evidence = scoped_evidence(state, profile_id);
            let held_out_hashes = split_hashes(&evidence, EvidenceSplit::HeldOut);
            let mut selected_hashes = BTreeSet::new();
            let mut excerpts = Vec::new();
            for id in &input.evidence_ids {
                let source = state
                    .evidence
                    .get(id)
                    .filter(|e| e.profile_id == profile_id && e.tenant_id == principal.tenant_id)
                    .ok_or(Error::NotFound)?;
                if !training_eligible(source, &held_out_hashes) {
                    return Err(Error::Validation("Selected evidence is not eligible original training material"));
                }
                if !selected_hashes.insert(source.content_sha256.clone()) {
                    continue;
                }
                for span in original_spans(source) {
                    let matched = source.input.context.channel == input.brief.channel
                        && source.input.context.audience == input.brief.audience;
                    excerpts.push(ArticleExcerpt {
                        evidence_id: source.id.clone(),
                        source_id: source.input.source_id.clone(),
                        content_sha256: source.content_sha256.clone(),
                        start_byte: span.start_byte,
                        end_byte: span.end_byte,
                        text: source.input.text[span.start_byte..span.end_byte].into(),
                        channel: source.input.context.channel.clone(),
                        audience: source.input.context.audience.clone(),
                        selection_reason: if matched {
                            "Explicit selection; exact channel and audience match"
                        } else {
                            "Explicit selection; channel or audience differs; transfer of voice is unverified"
                        }.into(),
                        context_matched: matched,
                    });
                    if excerpts.len() > 128
                        || excerpts.iter().map(|e| e.text.len()).sum::<usize>() > 262_144
                    {
                        return Err(Error::Validation("Selected article excerpts exceed the bounded packet capacity"));
                    }
                }
            }
            let coverage = coverage(&evidence, &held_out_hashes, &excerpts);
            let warnings = coverage_warnings(&coverage);
            let timestamp = now();
            let record = ArticleRecord {
                metadata: ArticleMetadata {
                    id: Uuid::new_v4().to_string(),
                    profile_id: profile_id.into(),
                    tenant_id: principal.tenant_id.clone(),
                    profile_version: profile.version,
                    revision: 0,
                    status: ArticleStatus::Prepared,
                    created_at: timestamp.clone(),
                    updated_at: timestamp,
                    draft_sha256: None,
                },
                payload: Some(ArticlePayload {
                    brief: input.brief.clone(),
                    corpus_sha256: json_hash(&evidence)?,
                    excerpts,
                    coverage,
                    warnings,
                    draft: None,
                    evaluation: None,
                }),
                composition_attempts: Vec::new(),
            };
            let packet = packet(&record)?;
            state.articles.insert(record.metadata.id.clone(), record);
            Ok(packet)
        })
    }

    pub fn list_articles(
        &self,
        principal: &Principal,
        profile_id: &str,
    ) -> Result<Vec<ArticleMetadata>> {
        let state = self.state()?;
        authorize(&state, principal, profile_id)?;
        Ok(state
            .articles
            .values()
            .filter(|r| {
                r.metadata.profile_id == profile_id && r.metadata.tenant_id == principal.tenant_id
            })
            .map(|r| r.metadata.clone())
            .collect())
    }

    pub fn article_metadata(
        &self,
        principal: &Principal,
        profile_id: &str,
        article_id: &str,
    ) -> Result<ArticleMetadata> {
        let state = self.state()?;
        Ok(
            authorize_article(&state, principal, profile_id, article_id)?
                .metadata
                .clone(),
        )
    }

    pub fn article_packet(
        &self,
        principal: &Principal,
        profile_id: &str,
        article_id: &str,
    ) -> Result<ArticlePacket> {
        let state = self.state()?;
        packet(current_article(&state, principal, profile_id, article_id)?)
    }

    pub fn submit_article_draft(
        &self,
        principal: &Principal,
        profile_id: &str,
        article_id: &str,
        input: &ArticleDraftInput,
    ) -> Result<ArticlePacket> {
        self.get_profile(principal, profile_id)?;
        validate_draft(input)?;
        self.transact(|state| {
            let record = current_article(state, principal, profile_id, article_id)?;
            if record
                .composition_attempts
                .iter()
                .any(composition_outstanding)
            {
                return Err(Error::Conflict);
            }
            commit_draft(state, principal, profile_id, article_id, input)
        })
    }

    pub fn article_composition_packet(
        &self,
        principal: &Principal,
        profile_id: &str,
        article_id: &str,
    ) -> Result<ArticlePacket> {
        let state = self.state()?;
        let record = current_article(&state, principal, profile_id, article_id)?;
        composition_sources_allowed(&state, record)?;
        packet(record)
    }

    /// Reserve the sole dispatch for a request before the host contacts a provider.
    pub fn begin_article_composition(
        &self,
        principal: &Principal,
        profile_id: &str,
        article_id: &str,
        input: &ArticleCompositionStartInput,
    ) -> Result<(ArticleCompositionAttempt, bool)> {
        validate_composition_input(input)?;
        self.transact(|state| {
            let record = current_article(state, principal, profile_id, article_id)?;
            composition_sources_allowed(state, record)?;
            if let Some(attempt) = record
                .composition_attempts
                .iter()
                .find(|attempt| attempt.request_id == input.request_id)
            {
                if attempt.request_sha256 != input.request_sha256
                    || attempt.destination_sha256 != input.destination_sha256
                    || attempt.profile_version != input.expected_version
                    || attempt.article_revision != input.expected_revision
                {
                    return Err(Error::Conflict);
                }
                return Ok((attempt.clone(), false));
            }
            if input.expected_version != record.metadata.profile_version
                || input.expected_revision != record.metadata.revision
                || record
                    .composition_attempts
                    .iter()
                    .any(composition_outstanding)
                || record
                    .composition_attempts
                    .last()
                    .is_some_and(|attempt| attempt.article_revision >= record.metadata.revision)
            {
                return Err(Error::Conflict);
            }
            if record.composition_attempts.len() >= MAX_COMPOSITION_ATTEMPTS {
                return Err(Error::Validation(
                    "Article composition attempt limit reached",
                ));
            }
            let timestamp = now();
            let attempt = ArticleCompositionAttempt {
                request_id: input.request_id.clone(),
                request_sha256: input.request_sha256.clone(),
                destination_sha256: input.destination_sha256.clone(),
                profile_version: input.expected_version,
                article_revision: input.expected_revision,
                status: ArticleCompositionStatus::Pending,
                created_at: timestamp.clone(),
                updated_at: timestamp,
                response_sha256: None,
                draft_sha256: None,
            };
            state
                .articles
                .get_mut(article_id)
                .ok_or(Error::NotFound)?
                .composition_attempts
                .push(attempt.clone());
            Ok((attempt, true))
        })
    }

    /// Atomically bind a host-observed response to a current draft and evaluation.
    pub fn finish_article_composition(
        &self,
        principal: &Principal,
        profile_id: &str,
        article_id: &str,
        request_id: &str,
        input: &ArticleDraftInput,
        response_sha256: &str,
    ) -> Result<ArticlePacket> {
        validate_draft(input)?;
        validate_digest(response_sha256)?;
        if input.provenance.authorship != ArticleAuthorship::AiGenerated
            || input.provenance.tool.as_deref() != Some("adt-stateless-composer")
            || input.provenance.provider.is_none()
            || input.provenance.model.is_none()
            || input.artifact.verification.status != ArticleVerificationStatus::NotRun
        {
            return Err(Error::Validation(
                "Composition requires observed AI provenance and unexecuted artifact status",
            ));
        }
        self.transact(|state| {
            let record = current_article(state, principal, profile_id, article_id)?;
            composition_sources_allowed(state, record)?;
            let attempt = record
                .composition_attempts
                .iter()
                .find(|attempt| attempt.request_id == request_id)
                .ok_or(Error::NotFound)?;
            if attempt.profile_version != input.expected_version
                || attempt.article_revision != input.expected_revision
            {
                return Err(Error::Conflict);
            }
            if attempt.status == ArticleCompositionStatus::Succeeded {
                if attempt.response_sha256.as_deref() == Some(response_sha256)
                    && attempt.draft_sha256.as_ref() == Some(&json_hash(input)?)
                    && record.metadata.draft_sha256 == attempt.draft_sha256
                {
                    return packet(record);
                }
                return Err(Error::Conflict);
            }
            if attempt.status != ArticleCompositionStatus::Pending {
                return Err(Error::Conflict);
            }
            commit_draft(state, principal, profile_id, article_id, input)?;
            let record = state.articles.get_mut(article_id).ok_or(Error::NotFound)?;
            let attempt = record
                .composition_attempts
                .iter_mut()
                .find(|attempt| attempt.request_id == request_id)
                .ok_or(Error::NotFound)?;
            attempt.status = ArticleCompositionStatus::Succeeded;
            attempt.updated_at = now();
            attempt.response_sha256 = Some(response_sha256.into());
            attempt.draft_sha256 = record.metadata.draft_sha256.clone();
            packet(record)
        })
    }

    /// Record failure metadata even after invalidation without restoring payloads.
    pub fn fail_article_composition(
        &self,
        principal: &Principal,
        profile_id: &str,
        article_id: &str,
        request_id: &str,
        uncertain: bool,
    ) -> Result<ArticleCompositionAttempt> {
        self.transact(|state| {
            authorize_article(state, principal, profile_id, article_id)?;
            let record = state.articles.get_mut(article_id).ok_or(Error::NotFound)?;
            let attempt = record
                .composition_attempts
                .iter_mut()
                .find(|attempt| attempt.request_id == request_id)
                .ok_or(Error::NotFound)?;
            let status = if uncertain {
                ArticleCompositionStatus::Uncertain
            } else {
                ArticleCompositionStatus::Failed
            };
            if attempt.status == status {
                return Ok(attempt.clone());
            }
            if attempt.status != ArticleCompositionStatus::Pending {
                return Err(Error::Conflict);
            }
            attempt.status = status;
            attempt.updated_at = now();
            Ok(attempt.clone())
        })
    }

    pub fn article_evaluation(
        &self,
        principal: &Principal,
        profile_id: &str,
        article_id: &str,
    ) -> Result<ArticleEvaluation> {
        let state = self.state()?;
        current_article(&state, principal, profile_id, article_id)?
            .payload
            .as_ref()
            .and_then(|p| p.evaluation.clone())
            .ok_or(Error::NotFound)
    }

    pub fn export_article(
        &self,
        principal: &Principal,
        profile_id: &str,
        article_id: &str,
    ) -> Result<ArticleExport> {
        let state = self.state()?;
        let record = current_article(&state, principal, profile_id, article_id)?;
        let payload = record.payload.as_ref().ok_or(Error::Conflict)?;
        let draft = payload.draft.as_ref().ok_or(Error::NotFound)?;
        let evaluation = payload.evaluation.as_ref().ok_or(Error::NotFound)?;
        let input = &draft.input;
        let composition = record.composition_attempts.iter().rev().find(|attempt| {
            attempt.status == ArticleCompositionStatus::Succeeded
                && attempt.draft_sha256.as_ref() == Some(&draft.sha256)
        });
        let disclosure = match input.provenance.authorship {
            ArticleAuthorship::AiGenerated if composition.is_some() => {
                "AI-generated draft composed through the configured host adapter; no human authorship or voice approval established."
            }
            ArticleAuthorship::AiGenerated => {
                "AI-generated draft imported by the operator; no human authorship or voice approval established."
            }
            ArticleAuthorship::Unknown => {
                "Imported draft with unknown authorship; no human authorship or voice approval established."
            }
        };
        let markdown = format!(
            "# {}\n\n{}\n\n{}\n\n{}\n\n## Usable artifact\n\n{}\n\n{}\n\n### Use instructions\n\n{}\n\n### Expected result\n\n{}\n\n### Verification\n\nOperator-reported only; the service did not execute this artifact.\n\nMethod: {}\n\nObserved result: {}\n\n---\n\n{}\n\nDraft SHA-256: {}\n\nProduction readiness, factual truth and authentic voice remain unverified. Exported copies cannot be recalled by later local deletion.\n",
            payload.brief.title,
            input.opening,
            input.mechanism,
            input.conclusion,
            input.artifact.description,
            input.artifact.content,
            input.artifact.use_instructions,
            input.artifact.expected_result,
            input.artifact.verification.method,
            input.artifact.verification.observed_result,
            disclosure,
            draft.sha256
        );
        Ok(ArticleExport {
            markdown,
            manifest: ArticleExportManifest {
                metadata: record.metadata.clone(),
                corpus_sha256: payload.corpus_sha256.clone(),
                draft_sha256: draft.sha256.clone(),
                provenance: input.provenance.clone(),
                provenance_basis: if composition.is_some() {
                    "host_observed_composition"
                } else {
                    "caller_reported"
                }
                .into(),
                citations: input.citations.clone(),
                artifact_verification: input.artifact.verification.clone(),
                artifact_verification_basis: "operator_reported_not_executed".into(),
                evaluation_status: evaluation.status.clone(),
                human_voice_verdict: "pending".into(),
                limitations: limitations(),
                composition_attempt: record.composition_attempts.last().cloned(),
            },
        })
    }
}

fn commit_draft(
    state: &mut State,
    principal: &Principal,
    profile_id: &str,
    article_id: &str,
    input: &ArticleDraftInput,
) -> Result<ArticlePacket> {
    let record = current_article(state, principal, profile_id, article_id)?;
    if input.expected_version != record.metadata.profile_version
        || input.expected_revision != record.metadata.revision
    {
        return Err(Error::Conflict);
    }
    let payload = record.payload.as_ref().ok_or(Error::Conflict)?;
    validate_citations(input, &payload.excerpts)?;
    let revision = record
        .metadata
        .revision
        .checked_add(1)
        .ok_or(Error::Storage)?;
    let draft = ArticleDraft {
        revision,
        sha256: json_hash(input)?,
        imported_at: now(),
        input: input.clone(),
    };
    let evaluation = evaluate(state, record, &draft)?;
    let record = state.articles.get_mut(article_id).ok_or(Error::NotFound)?;
    record.metadata.revision = revision;
    record.metadata.status = ArticleStatus::Drafted;
    record.metadata.updated_at = draft.imported_at.clone();
    record.metadata.draft_sha256 = Some(draft.sha256.clone());
    let payload = record.payload.as_mut().ok_or(Error::Conflict)?;
    // A revision replaces the old draft and its evaluation together; no payload history.
    payload.draft = Some(draft);
    payload.evaluation = Some(evaluation);
    packet(record)
}

fn composition_outstanding(attempt: &ArticleCompositionAttempt) -> bool {
    matches!(
        attempt.status,
        ArticleCompositionStatus::Pending | ArticleCompositionStatus::Uncertain
    )
}

fn composition_sources_allowed(state: &State, record: &ArticleRecord) -> Result<()> {
    let payload = record.payload.as_ref().ok_or(Error::Conflict)?;
    let evidence = scoped_evidence(state, &record.metadata.profile_id);
    let held_out_hashes = split_hashes(&evidence, EvidenceSplit::HeldOut);
    if payload.excerpts.is_empty() {
        return Err(Error::Forbidden);
    }
    for excerpt in &payload.excerpts {
        let source = state
            .evidence
            .get(&excerpt.evidence_id)
            .ok_or(Error::NotFound)?;
        if source.profile_id != record.metadata.profile_id
            || source.tenant_id != record.metadata.tenant_id
            || source.content_sha256 != excerpt.content_sha256
            || !training_eligible(source, &held_out_hashes)
            || !reviewed_for(source, "external_generation")
            || !reviewed_for(source, "remote_retention")
        {
            return Err(Error::Forbidden);
        }
    }
    Ok(())
}

fn validate_digest(value: &str) -> Result<()> {
    if value.len() != 64
        || !value
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
    {
        return Err(Error::Validation(
            "Composition digest must be lowercase SHA-256",
        ));
    }
    Ok(())
}

fn validate_request_id(value: &str) -> Result<()> {
    if value.is_empty()
        || value.len() > 128
        || !value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
    {
        return Err(Error::Validation(
            "Composition request ID must be a bounded identifier",
        ));
    }
    Ok(())
}

fn validate_composition_input(input: &ArticleCompositionStartInput) -> Result<()> {
    validate_request_id(&input.request_id)?;
    validate_digest(&input.request_sha256)?;
    validate_digest(&input.destination_sha256)
}

fn authorize_article<'a>(
    state: &'a State,
    principal: &Principal,
    profile_id: &str,
    article_id: &str,
) -> Result<&'a ArticleRecord> {
    authorize(state, principal, profile_id)?;
    state
        .articles
        .get(article_id)
        .filter(|r| {
            r.metadata.profile_id == profile_id && r.metadata.tenant_id == principal.tenant_id
        })
        .ok_or(Error::NotFound)
}

fn current_article<'a>(
    state: &'a State,
    principal: &Principal,
    profile_id: &str,
    article_id: &str,
) -> Result<&'a ArticleRecord> {
    let record = authorize_article(state, principal, profile_id, article_id)?;
    if record.metadata.status == ArticleStatus::Invalidated
        || record.metadata.profile_version != authorize(state, principal, profile_id)?.version
    {
        return Err(Error::Conflict);
    }
    Ok(record)
}

fn packet(record: &ArticleRecord) -> Result<ArticlePacket> {
    let payload = record.payload.as_ref().ok_or(Error::Conflict)?;
    Ok(ArticlePacket {
        metadata: record.metadata.clone(),
        brief: payload.brief.clone(),
        corpus_sha256: payload.corpus_sha256.clone(),
        excerpts: payload.excerpts.clone(),
        coverage: payload.coverage.clone(),
        warnings: payload.warnings.clone(),
        draft: payload.draft.clone(),
        composition_attempt: record.composition_attempts.last().cloned(),
    })
}

fn scoped_evidence<'a>(state: &'a State, profile_id: &str) -> Vec<&'a Evidence> {
    state
        .evidence
        .values()
        .filter(|e| e.profile_id == profile_id)
        .collect()
}

fn split_hashes<'a>(evidence: &[&'a Evidence], split: EvidenceSplit) -> BTreeSet<&'a str> {
    evidence
        .iter()
        .filter(|e| e.input.split == split)
        .map(|e| e.content_sha256.as_str())
        .collect()
}

fn original_spans(evidence: &Evidence) -> impl Iterator<Item = &ReviewedSpan> {
    evidence
        .input
        .reviewed_spans
        .iter()
        .filter(|s| s.authorship == Authorship::HumanOriginal)
}

fn reviewed_for(evidence: &Evidence, purpose: &str) -> bool {
    evidence.revoked_at.is_none()
        && evidence.input.permissions.consent_confirmed
        && evidence.input.span_review_confirmed
        && evidence
            .span_review
            .as_ref()
            .is_some_and(|review| review.content_sha256 == evidence.content_sha256)
        && evidence
            .input
            .permissions
            .allowed_uses
            .iter()
            .any(|p| p == purpose)
        && original_spans(evidence).any(|s| {
            !evidence.input.text[s.start_byte..s.end_byte]
                .trim()
                .is_empty()
        })
}

fn training_eligible(evidence: &Evidence, held_out_hashes: &BTreeSet<&str>) -> bool {
    evidence.input.split == EvidenceSplit::Training
        && !held_out_hashes.contains(evidence.content_sha256.as_str())
        && reviewed_for(evidence, "voice_analysis")
        && reviewed_for(evidence, "generation")
}

fn coverage(
    evidence: &[&Evidence],
    held_out_hashes: &BTreeSet<&str>,
    excerpts: &[ArticleExcerpt],
) -> ArticleCoverage {
    let mut hashes = BTreeSet::new();
    let mut channels = BTreeSet::new();
    let mut words = 0;
    for source in evidence {
        if training_eligible(source, held_out_hashes) && hashes.insert(&source.content_sha256) {
            words += original_spans(source)
                .map(|s| {
                    source.input.text[s.start_byte..s.end_byte]
                        .split_whitespace()
                        .count()
                })
                .sum::<usize>();
            channels.insert(&source.input.context.channel);
        }
    }
    ArticleCoverage {
        eligible_original_words: words,
        selected_original_words: excerpts
            .iter()
            .map(|e| e.text.split_whitespace().count())
            .sum(),
        distinct_channels: channels.len(),
        word_gate_met: words >= 2000,
        register_gate: "unverified".into(),
        target_context_matched: excerpts.iter().any(|e| e.context_matched),
    }
}

fn coverage_warnings(coverage: &ArticleCoverage) -> Vec<String> {
    let mut warnings = vec!["Channel diversity does not certify two writing registers; register gate remains unverified".into(),
        "Reviewed original authorship is an operator assertion; authentic voice requires the author's verdict".into(),
        "Current explicit instructions take precedence over context-supported tendencies; no universal rhetorical pattern is inferred".into()];
    if !coverage.word_gate_met {
        warnings.push("Fewer than 2000 eligible original training words; packet is incomplete for qualified voice generation".into());
    }
    if !coverage.target_context_matched {
        warnings.push("No selected source exactly matches channel and audience; target-context voice transfer is unverified".into());
    }
    warnings
}

fn validate_prepare(input: &ArticlePrepareInput) -> Result<()> {
    if input.evidence_ids.is_empty() || input.evidence_ids.len() > 64 {
        return Err(Error::Validation(
            "Select between one and 64 evidence records",
        ));
    }
    let mut ids = BTreeSet::new();
    for id in &input.evidence_ids {
        required(id, 80)?;
        if !ids.insert(id) {
            return Err(Error::Validation("Selected evidence IDs must be unique"));
        }
    }
    required(&input.brief.title, 256)?;
    required(&input.brief.channel, 256)?;
    required(&input.brief.audience, 512)?;
    for value in [
        &input.brief.reader_problem,
        &input.brief.reader_stakes,
        &input.brief.purpose,
        &input.brief.mechanism,
        &input.brief.desired_artifact,
    ] {
        required(value, 4096)?;
    }
    Ok(())
}

fn required(value: &str, limit: usize) -> Result<()> {
    if value.trim().is_empty() || value.len() > limit {
        return Err(Error::Validation(
            "Article field is empty or exceeds its byte limit",
        ));
    }
    Ok(())
}

fn bounded(value: &str, limit: usize) -> Result<()> {
    if value.len() > limit {
        return Err(Error::Validation("Article field exceeds its byte limit"));
    }
    Ok(())
}

fn validate_draft(input: &ArticleDraftInput) -> Result<()> {
    for value in [&input.opening, &input.mechanism, &input.conclusion] {
        required(value, 131_072)?;
    }
    if input.citations.is_empty() || input.citations.len() > 128 {
        return Err(Error::Validation(
            "Draft requires one to 128 source citations",
        ));
    }
    for citation in &input.citations {
        required(&citation.claim, 4096)?;
        required(&citation.evidence_id, 80)?;
        required(&citation.content_sha256, 64)?;
    }
    for value in [
        &input.provenance.provider,
        &input.provenance.model,
        &input.provenance.tool,
    ]
    .into_iter()
    .flatten()
    {
        required(value, 256)?;
    }
    bounded(&input.artifact.content, 262_144)?;
    for value in [
        &input.artifact.description,
        &input.artifact.use_instructions,
        &input.artifact.expected_result,
        &input.artifact.verification.method,
        &input.artifact.verification.observed_result,
    ] {
        bounded(value, 8192)?;
    }
    if input.artifact.verification.status == ArticleVerificationStatus::Pass {
        required(&input.artifact.verification.method, 8192)?;
        required(&input.artifact.verification.observed_result, 8192)?;
    }
    Ok(())
}

fn validate_citations(input: &ArticleDraftInput, excerpts: &[ArticleExcerpt]) -> Result<()> {
    for citation in &input.citations {
        let section = match citation.section {
            ArticleSection::Opening => &input.opening,
            ArticleSection::Mechanism => &input.mechanism,
            ArticleSection::Conclusion => &input.conclusion,
        };
        if !section.contains(&citation.claim)
            || !excerpts.iter().any(|e| {
                e.evidence_id == citation.evidence_id
                    && e.content_sha256 == citation.content_sha256
                    && e.start_byte == citation.start_byte
                    && e.end_byte == citation.end_byte
            })
        {
            return Err(Error::Validation(
                "Citation must match a prepared source span and an exact claim in its draft section",
            ));
        }
    }
    Ok(())
}

fn metrics(text: &str) -> ArticleMetrics {
    let words = text.split_whitespace().count();
    let word_characters: usize = text.split_whitespace().map(|w| w.chars().count()).sum();
    let sentences = text
        .split(['.', '!', '?'])
        .filter(|s| !s.trim().is_empty())
        .count();
    ArticleMetrics {
        words,
        sentences,
        characters: text.chars().count(),
        mean_word_characters: if words == 0 {
            0.0
        } else {
            word_characters as f64 / words as f64
        },
        mean_sentence_words: if sentences == 0 {
            0.0
        } else {
            words as f64 / sentences as f64
        },
    }
}

fn evaluate(
    state: &State,
    record: &ArticleRecord,
    draft: &ArticleDraft,
) -> Result<ArticleEvaluation> {
    let payload = record.payload.as_ref().ok_or(Error::Conflict)?;
    let evidence = scoped_evidence(state, &record.metadata.profile_id);
    let training_hashes = split_hashes(&evidence, EvidenceSplit::Training);
    let mut hashes = BTreeSet::new();
    let mut held_out = Vec::new();
    let mut held_out_text = String::new();
    for source in evidence {
        if source.input.split != EvidenceSplit::HeldOut
            || !reviewed_for(source, "evaluation")
            || training_hashes.contains(source.content_sha256.as_str())
            || !hashes.insert(source.content_sha256.clone())
        {
            continue;
        }
        let text = original_spans(source)
            .map(|s| &source.input.text[s.start_byte..s.end_byte])
            .collect::<Vec<_>>()
            .join("\n");
        held_out.push(ArticleHoldoutMetric {
            evidence_id: source.id.clone(),
            content_sha256: source.content_sha256.clone(),
            metrics: metrics(&text),
        });
        held_out_text.push_str(&text);
        held_out_text.push('\n');
    }
    let artifact = &draft.input.artifact;
    let artifact_complete = [
        &artifact.description,
        &artifact.content,
        &artifact.use_instructions,
        &artifact.expected_result,
    ]
    .iter()
    .all(|v| !v.trim().is_empty());
    let check = |name: &str, passed: bool, detail: &str| ArticleCheck {
        name: name.into(),
        status: if passed { "pass" } else { "incomplete" }.into(),
        detail: detail.into(),
    };
    let checks = vec![
        check("structured_article", true, "Opening, mechanism and conclusion supplied; relation to reader problem/stakes requires human review"),
        check("citation_integrity", true, "Exact source spans and draft claim occurrences match; factual entailment is not checked"),
        check("original_word_gate", payload.coverage.word_gate_met, "Threshold is 2000 unique eligible original training words; authorship remains asserted"),
        ArticleCheck { name: "register_and_situation".into(), status: "unverified".into(), detail: "Channel/audience matching is descriptive; two-register coverage and situational quality require review".into() },
        check("held_out_coverage", !held_out.is_empty(), "Only distinct evaluation-permitted reviewed original held-out spans contribute; no excerpt is returned"),
        check("usable_artifact_fields", artifact_complete, "Description, content, use instructions and expected result must be supplied; usability is not executed"),
        check("artifact_verification", artifact.verification.status == ArticleVerificationStatus::Pass, "Operator-reported result only; service did not execute commands or verify production readiness"),
    ];
    let status = if checks.iter().any(|c| c.status == "incomplete") {
        "incomplete"
    } else {
        "structural_checks_passed"
    };
    let text = format!(
        "{}\n{}\n{}",
        draft.input.opening, draft.input.mechanism, draft.input.conclusion
    );
    Ok(ArticleEvaluation {
        article_id: record.metadata.id.clone(),
        profile_version: record.metadata.profile_version,
        revision: draft.revision,
        draft_sha256: draft.sha256.clone(),
        corpus_sha256: payload.corpus_sha256.clone(),
        evaluated_at: draft.imported_at.clone(),
        draft_metrics: metrics(&text),
        held_out_metrics: metrics(&held_out_text),
        held_out,
        checks,
        status: status.into(),
        human_voice_verdict: "pending".into(),
        evaluator_independence: "unverified".into(),
        artifact_verification: "operator_reported".into(),
        limitations: limitations(),
    })
}

fn limitations() -> Vec<String> {
    vec!["Descriptive whitespace-word and punctuation-sentence metrics are not a voice fidelity score".into(),
        "No human authorship, factual truth, production readiness or author voice acceptance is certified".into(),
        "Manual provider/model/tool fields and artifact verification are operator assertions; composition receipts record host-observed response metadata, not independent provider certification".into(),
        "Existing raw evidence access and externally imported text prevent a guarantee of evaluator independence or uncontaminated drafts".into(),
        "The service supplies no held-out excerpts; exported copies cannot be recalled by local revocation".into()]
}

fn json_hash(value: &impl Serialize) -> Result<String> {
    let bytes = serde_json::to_vec(value).map_err(|_| Error::Storage)?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}

pub(crate) fn invalidate_articles(state: &mut State, profile_id: &str) {
    for record in state.articles.values_mut().filter(|r| {
        r.metadata.profile_id == profile_id && r.metadata.status != ArticleStatus::Invalidated
    }) {
        record.metadata.status = ArticleStatus::Invalidated;
        record.metadata.updated_at = now();
        record.metadata.draft_sha256 = None;
        record.payload = None;
    }
}

pub(crate) fn validate_articles(state: &State) -> Result<()> {
    for (id, record) in &state.articles {
        let meta = &record.metadata;
        let profile = state.profiles.get(&meta.profile_id).ok_or(Error::Storage)?;
        if id != &meta.id
            || meta.tenant_id != profile.tenant_id
            || meta.profile_version > profile.version
        {
            return Err(Error::Storage);
        }
        validate_composition_history(record)?;
        if meta.status == ArticleStatus::Invalidated {
            if record.payload.is_some() || meta.draft_sha256.is_some() {
                return Err(Error::Storage);
            }
            continue;
        }
        let payload = record.payload.as_ref().ok_or(Error::Storage)?;
        if meta.profile_version != profile.version
            || payload.corpus_sha256 != json_hash(&scoped_evidence(state, &meta.profile_id))?
        {
            return Err(Error::Storage);
        }
        for excerpt in &payload.excerpts {
            let source = state
                .evidence
                .get(&excerpt.evidence_id)
                .ok_or(Error::Storage)?;
            if source.profile_id != meta.profile_id
                || source.content_sha256 != excerpt.content_sha256
                || source.input.text.get(excerpt.start_byte..excerpt.end_byte)
                    != Some(excerpt.text.as_str())
            {
                return Err(Error::Storage);
            }
        }
        match (&payload.draft, &payload.evaluation) {
            (None, None)
                if meta.status == ArticleStatus::Prepared
                    && meta.revision == 0
                    && meta.draft_sha256.is_none() => {}
            (Some(draft), Some(evaluation))
                if meta.status == ArticleStatus::Drafted
                    && draft.revision == meta.revision
                    && Some(&draft.sha256) == meta.draft_sha256.as_ref()
                    && draft.sha256 == json_hash(&draft.input)?
                    && evaluation.draft_sha256 == draft.sha256
                    && evaluation.revision == draft.revision
                    && evaluation.profile_version == meta.profile_version
                    && evaluation.corpus_sha256 == payload.corpus_sha256 => {}
            _ => return Err(Error::Storage),
        }
    }
    Ok(())
}

fn validate_composition_history(record: &ArticleRecord) -> Result<()> {
    if record.composition_attempts.len() > MAX_COMPOSITION_ATTEMPTS {
        return Err(Error::Storage);
    }
    let mut ids = BTreeSet::new();
    let mut previous_revision = None;
    for (index, attempt) in record.composition_attempts.iter().enumerate() {
        if validate_request_id(&attempt.request_id).is_err()
            || validate_digest(&attempt.request_sha256).is_err()
            || validate_digest(&attempt.destination_sha256).is_err()
            || !ids.insert(&attempt.request_id)
            || attempt.profile_version != record.metadata.profile_version
            || attempt.article_revision > record.metadata.revision
            || previous_revision.is_some_and(|revision| attempt.article_revision <= revision)
            || attempt.created_at.is_empty()
            || attempt.updated_at.is_empty()
        {
            return Err(Error::Storage);
        }
        previous_revision = Some(attempt.article_revision);
        match attempt.status {
            ArticleCompositionStatus::Succeeded => {
                if attempt.article_revision >= record.metadata.revision
                    || !attempt
                        .response_sha256
                        .as_deref()
                        .is_some_and(|value| validate_digest(value).is_ok())
                    || !attempt
                        .draft_sha256
                        .as_deref()
                        .is_some_and(|value| validate_digest(value).is_ok())
                {
                    return Err(Error::Storage);
                }
            }
            ArticleCompositionStatus::Pending | ArticleCompositionStatus::Uncertain => {
                if index + 1 != record.composition_attempts.len()
                    || attempt.article_revision != record.metadata.revision
                    || attempt.response_sha256.is_some()
                    || attempt.draft_sha256.is_some()
                {
                    return Err(Error::Storage);
                }
            }
            ArticleCompositionStatus::Failed => {
                if attempt.response_sha256.is_some() || attempt.draft_sha256.is_some() {
                    return Err(Error::Storage);
                }
            }
        }
    }
    Ok(())
}
