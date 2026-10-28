use serde::{Deserialize, Serialize};

/// Verified identity supplied by the host authentication layer, never request JSON.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Principal {
    pub tenant_id: String,
    pub subject: String,
    pub profile_ids: Vec<String>,
    pub can_create_profiles: bool,
}

impl Principal {
    pub fn allows_profile(&self, profile_id: &str) -> bool {
        self.profile_ids
            .iter()
            .any(|id| id == "*" || id == profile_id)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Profile {
    pub id: String,
    pub tenant_id: String,
    pub name: String,
    pub description: Option<String>,
    pub version: u64,
    pub created_at: String,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Authorship {
    HumanOriginal,
    HumanEditedAi,
    AiGenerated,
    Quoted,
    Uncertain,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceSplit {
    Training,
    HeldOut,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct EvidenceContext {
    pub channel: String,
    pub audience: String,
    pub occurred_at: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct EvidencePermissions {
    pub consent_confirmed: bool,
    pub allowed_uses: Vec<String>,
    pub source_authority: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct EvidencePermissionUpdateInput {
    pub expected_version: u64,
    pub permissions: EvidencePermissions,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EvidencePermissionChange {
    pub previous: EvidencePermissions,
    pub updated: EvidencePermissions,
    pub changed_at: String,
    pub changed_by: String,
    pub profile_version: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EvidencePermissionUpdateResult {
    pub evidence: Evidence,
    pub profile_version: u64,
    pub changed: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EvidenceSnapshot {
    pub profile: Profile,
    pub evidence: Vec<Evidence>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ReviewedSpan {
    pub start_byte: usize,
    pub end_byte: usize,
    pub authorship: Authorship,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EvidenceInput {
    pub source_id: String,
    pub text: String,
    pub authorship: Authorship,
    pub context: EvidenceContext,
    pub permissions: EvidencePermissions,
    pub split: EvidenceSplit,
    #[serde(default)]
    pub reviewed_spans: Vec<ReviewedSpan>,
    #[serde(default)]
    pub span_review_confirmed: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SpanReview {
    pub reviewer_subject: String,
    pub reviewed_at: String,
    pub content_sha256: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Evidence {
    pub id: String,
    pub profile_id: String,
    pub tenant_id: String,
    pub content_sha256: String,
    pub created_at: String,
    pub revoked_at: Option<String>,
    pub profile_version: u64,
    pub span_review: Option<SpanReview>,
    /// Omitted when empty so unedited evidence keeps the pre-history serialization that
    /// existing article corpus hashes were computed over.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub permission_history: Vec<EvidencePermissionChange>,
    #[serde(flatten)]
    pub input: EvidenceInput,
}

/// Explicit metadata projection for MCP. No source body, context, permission text or spans.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EvidenceMetadata {
    pub id: String,
    pub profile_id: String,
    pub tenant_id: String,
    pub content_sha256: String,
    pub created_at: String,
    pub profile_version: u64,
    pub authorship: Authorship,
    pub split: EvidenceSplit,
    pub reviewed: bool,
}

impl Evidence {
    pub fn metadata(&self) -> EvidenceMetadata {
        EvidenceMetadata {
            id: self.id.clone(),
            profile_id: self.profile_id.clone(),
            tenant_id: self.tenant_id.clone(),
            content_sha256: self.content_sha256.clone(),
            created_at: self.created_at.clone(),
            profile_version: self.profile_version,
            authorship: self.input.authorship,
            split: self.input.split,
            reviewed: self.span_review.is_some(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AddEvidenceResult {
    #[serde(flatten)]
    pub evidence: Evidence,
    pub reused: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectionCleanup {
    pub target: String,
    pub status: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RevocationReceipt {
    pub evidence_id: String,
    pub profile_id: String,
    pub profile_version: u64,
    pub revoked_at: String,
    pub already_revoked: bool,
    pub local_payload_removed: bool,
    pub projection_cleanup: Vec<ProjectionCleanup>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    Queued,
    Running,
    Completed,
    Failed,
    Blocked,
    Cancelled,
    Invalidated,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct InventoryItem {
    pub evidence_id: String,
    pub content_sha256: String,
    pub eligible_original_words: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EligibilityInventory {
    pub profile_version: u64,
    pub eligible_original_words: usize,
    pub evidence: Vec<InventoryItem>,
    pub semantic_graph: bool,
    pub voice_accepted: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Job {
    pub id: String,
    pub profile_id: String,
    pub tenant_id: String,
    pub kind: String,
    pub status: JobStatus,
    pub source_version: u64,
    pub created_at: String,
    pub updated_at: String,
    pub message: String,
    pub last_sequence: u64,
    pub inventory: Option<EligibilityInventory>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct JobEvent {
    pub sequence: u64,
    pub at: String,
    pub status: JobStatus,
    pub message: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct JobEvents {
    pub events: Vec<JobEvent>,
    pub next_sequence: u64,
}
