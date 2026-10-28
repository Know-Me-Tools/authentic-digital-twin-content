use crate::*;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use uuid::Uuid;

pub const MAX_EVIDENCE_BYTES: usize = 1_048_576;
const MAX_STATE_BYTES: u64 = 67_108_864;

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Tombstone {
    evidence_id: String,
    profile_id: String,
    tenant_id: String,
    content_sha256: String,
    revoked_by: String,
    receipt: RevocationReceipt,
    /// Permission audit retained after the source payload is removed. Holds no source text.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    permission_history: Vec<EvidencePermissionChange>,
    /// Grant in force at deletion. Absent on tombstones written before audit retention.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    final_permissions: Option<EvidencePermissions>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct State {
    schema_version: u32,
    pub(crate) profiles: BTreeMap<String, Profile>,
    pub(crate) evidence: BTreeMap<String, Evidence>,
    tombstones: BTreeMap<String, Tombstone>,
    jobs: BTreeMap<String, Job>,
    events: BTreeMap<String, Vec<JobEvent>>,
    #[serde(default)]
    pub(crate) external_operations: BTreeMap<String, crate::external::ExternalRecord>,
    #[serde(default)]
    pub(crate) articles: BTreeMap<String, crate::article::ArticleRecord>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            schema_version: 1,
            profiles: BTreeMap::new(),
            evidence: BTreeMap::new(),
            tombstones: BTreeMap::new(),
            jobs: BTreeMap::new(),
            events: BTreeMap::new(),
            external_operations: BTreeMap::new(),
            articles: BTreeMap::new(),
        }
    }
}

struct Inner {
    root: PathBuf,
    state: Mutex<State>,
    // Retained for the full shared Store lifetime; OS releases it on process death.
    _lock: File,
    projection_targets: Vec<String>,
    healthy: AtomicBool,
}

/// Single-writer filesystem application service. Clones share one locked store.
#[derive(Clone)]
pub struct Store(Arc<Inner>);

/// An exclusively claimed local rebuild. Only Store can create this work item.
/// Captured evidence remains in process memory and is never serialized to job events.
pub struct RebuildWork {
    job: Job,
    evidence: Vec<Evidence>,
}

impl Store {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        Self::open_with_projections(path, Vec::new())
    }

    /// Target labels only; configuring a projection never authorizes a network call.
    pub fn open_with_projections(
        path: impl AsRef<Path>,
        projection_targets: Vec<String>,
    ) -> Result<Self> {
        let path = path.as_ref();
        if !path.is_absolute() {
            return Err(Error::Validation(
                "Data root must be an explicit absolute path",
            ));
        }
        for target in &projection_targets {
            validate_text(target, 80, "Invalid projection target label")?;
        }
        reject_symlink(path)?;
        let mut directory = fs::DirBuilder::new();
        directory.recursive(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            directory.mode(0o700);
        }
        directory.create(path).map_err(|_| Error::Storage)?;
        let root = path.canonicalize().map_err(|_| Error::Storage)?;
        let lock_path = root.join(".writer.lock");
        reject_symlink(&lock_path)?;
        let mut options = private_file_options();
        let lock = options
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(&lock_path)
            .map_err(|_| Error::Storage)?;
        match lock.try_lock() {
            Ok(()) => (),
            Err(TryLockError::WouldBlock) => return Err(Error::Locked),
            Err(TryLockError::Error(_)) => return Err(Error::Storage),
        }
        let state_path = root.join("state.json");
        let pending_path = root.join(".state.pending");
        reject_symlink(&state_path)?;
        reject_symlink(&pending_path)?;
        // A pending snapshot is never authoritative. Discard interrupted writes before reads.
        match fs::remove_file(&pending_path) {
            Ok(()) => sync_directory(&root)?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
            Err(_) => return Err(Error::Storage),
        }
        let mut state = if state_path.exists() {
            let mut bytes = Vec::new();
            File::open(&state_path)
                .map_err(|_| Error::Storage)?
                .take(MAX_STATE_BYTES + 1)
                .read_to_end(&mut bytes)
                .map_err(|_| Error::Storage)?;
            if bytes.len() as u64 > MAX_STATE_BYTES {
                return Err(Error::Storage);
            }
            serde_json::from_slice::<State>(&bytes).map_err(|_| Error::Storage)?
        } else {
            State::default()
        };
        validate_state(&state)?;
        // Interrupted work cannot be represented as completed or silently retried.
        let interrupted: Vec<String> = state
            .jobs
            .values()
            .filter(|j| j.status == JobStatus::Running)
            .map(|j| j.id.clone())
            .collect();
        for id in &interrupted {
            transition(
                &mut state,
                id,
                JobStatus::Blocked,
                "Interrupted during restart; explicitly submit a new rebuild",
            )?;
        }
        let external_recovered = crate::external::recover_operations(&mut state)?;
        if !interrupted.is_empty() || external_recovered || !state_path.exists() {
            persist(&root, &state)?;
        }
        Ok(Self(Arc::new(Inner {
            root,
            state: Mutex::new(state),
            _lock: lock,
            projection_targets,
            healthy: AtomicBool::new(true),
        })))
    }

    pub(crate) fn state(&self) -> Result<MutexGuard<'_, State>> {
        let guard = self.0.state.lock().map_err(|_| Error::Storage)?;
        if !self.0.healthy.load(Ordering::Acquire) {
            return Err(Error::Storage);
        }
        Ok(guard)
    }

    pub(crate) fn transact<T>(&self, operation: impl FnOnce(&mut State) -> Result<T>) -> Result<T> {
        let mut current = self.state()?;
        let mut next = current.clone();
        let output = operation(&mut next)?;
        // Publish memory only after durable replacement. No append log retains source bodies.
        if let Err(error) = persist(&self.0.root, &next) {
            // A storage failure may follow a successful rename. Validation failures
            // (including capacity) occur before writes and must leave reads/deletes usable.
            if matches!(error, Error::Storage) {
                self.0.healthy.store(false, Ordering::Release);
            }
            return Err(error);
        }
        *current = next;
        Ok(output)
    }

    pub fn create_profile(
        &self,
        principal: &Principal,
        name: String,
        description: Option<String>,
    ) -> Result<Profile> {
        validate_principal(principal)?;
        if !principal.can_create_profiles || !principal.profile_ids.iter().any(|id| id == "*") {
            return Err(Error::Forbidden);
        }
        validate_text(
            &name,
            160,
            "Profile name is required and must be at most 160 bytes",
        )?;
        if let Some(value) = &description
            && value.len() > 4096
        {
            return Err(Error::Validation("Profile description is too long"));
        }
        self.transact(|state| {
            let profile = Profile {
                id: Uuid::new_v4().to_string(),
                tenant_id: principal.tenant_id.clone(),
                name,
                description,
                version: 0,
                created_at: now(),
            };
            state.profiles.insert(profile.id.clone(), profile.clone());
            Ok(profile)
        })
    }

    pub fn list_profiles(&self, principal: &Principal) -> Result<Vec<Profile>> {
        validate_principal(principal)?;
        Ok(self
            .state()?
            .profiles
            .values()
            .filter(|p| p.tenant_id == principal.tenant_id && principal.allows_profile(&p.id))
            .cloned()
            .collect())
    }

    pub fn get_profile(&self, principal: &Principal, profile_id: &str) -> Result<Profile> {
        let state = self.state()?;
        Ok(authorize(&state, principal, profile_id)?.clone())
    }

    pub fn add_evidence(
        &self,
        principal: &Principal,
        profile_id: &str,
        input: &EvidenceInput,
    ) -> Result<AddEvidenceResult> {
        // Authorization precedes input validation to avoid probing other profiles.
        self.get_profile(principal, profile_id)?;
        validate_input(input, true)?;
        let content_sha256 = format!("{:x}", Sha256::digest(input.text.as_bytes()));
        self.transact(|state| {
            authorize(state, principal, profile_id)?;
            if let Some(existing) = state.evidence.values().find(|e| {
                e.profile_id == profile_id
                    && e.tenant_id == principal.tenant_id
                    && e.input.source_id == input.source_id
                    && e.content_sha256 == content_sha256
            }) {
                // A dedupe retry must not silently alter consent, review or held-out labels.
                if existing.input != *input {
                    return Err(Error::Conflict);
                }
                return Ok(AddEvidenceResult {
                    evidence: existing.clone(),
                    reused: true,
                });
            }
            let version = advance_version(state, profile_id)?;
            let created_at = now();
            let evidence = Evidence {
                id: Uuid::new_v4().to_string(),
                profile_id: profile_id.into(),
                tenant_id: principal.tenant_id.clone(),
                content_sha256: content_sha256.clone(),
                created_at: created_at.clone(),
                revoked_at: None,
                profile_version: version,
                span_review: (!input.reviewed_spans.is_empty()).then(|| SpanReview {
                    reviewer_subject: principal.subject.clone(),
                    reviewed_at: created_at,
                    content_sha256,
                }),
                permission_history: Vec::new(),
                input: input.clone(),
            };
            state.evidence.insert(evidence.id.clone(), evidence.clone());
            invalidate_jobs(state, profile_id)?;
            Ok(AddEvidenceResult {
                evidence,
                reused: false,
            })
        })
    }

    pub fn update_evidence_permissions(
        &self,
        principal: &Principal,
        profile_id: &str,
        evidence_id: &str,
        input: &EvidencePermissionUpdateInput,
    ) -> Result<EvidencePermissionUpdateResult> {
        self.transact(|state| {
            let version = authorize(state, principal, profile_id)?.version;
            let mut evidence = state
                .evidence
                .get(evidence_id)
                .filter(|e| e.profile_id == profile_id && e.tenant_id == principal.tenant_id)
                .cloned()
                .ok_or(Error::NotFound)?;
            if version != input.expected_version {
                return Err(Error::Conflict);
            }
            validate_permissions(&input.permissions, false)?;
            if evidence.input.permissions == input.permissions {
                return Ok(EvidencePermissionUpdateResult {
                    evidence,
                    profile_version: version,
                    changed: false,
                });
            }
            let version = advance_version(state, profile_id)?;
            evidence.permission_history.push(EvidencePermissionChange {
                previous: evidence.input.permissions.clone(),
                updated: input.permissions.clone(),
                changed_at: now(),
                changed_by: principal.subject.clone(),
                profile_version: version,
            });
            evidence.input.permissions = input.permissions.clone();
            evidence.profile_version = version;
            state.evidence.insert(evidence.id.clone(), evidence.clone());
            invalidate_jobs(state, profile_id)?;
            Ok(EvidencePermissionUpdateResult {
                evidence,
                profile_version: version,
                changed: true,
            })
        })
    }

    pub fn list_evidence(&self, principal: &Principal, profile_id: &str) -> Result<Vec<Evidence>> {
        Ok(self.evidence_snapshot(principal, profile_id)?.evidence)
    }

    pub fn evidence_snapshot(
        &self,
        principal: &Principal,
        profile_id: &str,
    ) -> Result<EvidenceSnapshot> {
        let state = self.state()?;
        let profile = authorize(&state, principal, profile_id)?.clone();
        let evidence = state
            .evidence
            .values()
            .filter(|e| e.profile_id == profile_id && e.tenant_id == principal.tenant_id)
            .cloned()
            .collect();
        Ok(EvidenceSnapshot { profile, evidence })
    }

    pub fn delete_evidence(
        &self,
        principal: &Principal,
        profile_id: &str,
        evidence_id: &str,
    ) -> Result<RevocationReceipt> {
        self.transact(|state| {
            authorize(state, principal, profile_id)?;
            if let Some(tombstone) = state.tombstones.get(evidence_id) {
                if tombstone.profile_id != profile_id || tombstone.tenant_id != principal.tenant_id
                {
                    return Err(Error::NotFound);
                }
                let mut receipt = tombstone.receipt.clone();
                receipt.already_revoked = true;
                return Ok(receipt);
            }
            let evidence = state
                .evidence
                .get(evidence_id)
                .filter(|e| e.profile_id == profile_id && e.tenant_id == principal.tenant_id)
                .ok_or(Error::NotFound)?
                .clone();
            state.evidence.remove(evidence_id);
            let version = advance_version(state, profile_id)?;
            invalidate_jobs(state, profile_id)?;
            let receipt = RevocationReceipt {
                evidence_id: evidence_id.into(),
                profile_id: profile_id.into(),
                profile_version: version,
                revoked_at: now(),
                already_revoked: false,
                local_payload_removed: true,
                projection_cleanup: self
                    .0
                    .projection_targets
                    .iter()
                    .map(|target| ProjectionCleanup {
                        target: target.clone(),
                        status: "pending_not_dispatched".into(),
                    })
                    .collect(),
            };
            state.tombstones.insert(
                evidence_id.into(),
                Tombstone {
                    evidence_id: evidence_id.into(),
                    profile_id: profile_id.into(),
                    tenant_id: principal.tenant_id.clone(),
                    content_sha256: evidence.content_sha256,
                    revoked_by: principal.subject.clone(),
                    receipt: receipt.clone(),
                    permission_history: evidence.permission_history,
                    final_permissions: Some(evidence.input.permissions),
                },
            );
            Ok(receipt)
        })
    }

    pub fn enqueue_rebuild(
        &self,
        principal: &Principal,
        profile_id: &str,
        expected_version: Option<u64>,
    ) -> Result<Job> {
        self.transact(|state| {
            let profile = authorize(state, principal, profile_id)?;
            if expected_version.is_some_and(|version| version != profile.version) {
                return Err(Error::Conflict);
            }
            // Same corpus/kind has one queued or running job: transport retries are replay-safe.
            if let Some(job) = state.jobs.values().find(|j| {
                j.profile_id == profile_id
                    && j.tenant_id == principal.tenant_id
                    && j.source_version == profile.version
                    && matches!(j.status, JobStatus::Queued | JobStatus::Running)
            }) {
                return Ok(job.clone());
            }
            let timestamp = now();
            let job = Job {
                id: Uuid::new_v4().to_string(),
                profile_id: profile_id.into(),
                tenant_id: principal.tenant_id.clone(),
                kind: "rebuild".into(),
                status: JobStatus::Queued,
                source_version: profile.version,
                created_at: timestamp.clone(),
                updated_at: timestamp.clone(),
                message: "Local eligibility rebuild accepted".into(),
                last_sequence: 1,
                inventory: None,
            };
            state.events.insert(
                job.id.clone(),
                vec![JobEvent {
                    sequence: 1,
                    at: timestamp,
                    status: JobStatus::Queued,
                    message: job.message.clone(),
                }],
            );
            state.jobs.insert(job.id.clone(), job.clone());
            Ok(job)
        })
    }

    pub fn list_jobs(&self, principal: &Principal, profile_id: &str) -> Result<Vec<Job>> {
        let state = self.state()?;
        authorize(&state, principal, profile_id)?;
        Ok(state
            .jobs
            .values()
            .filter(|j| j.profile_id == profile_id && j.tenant_id == principal.tenant_id)
            .cloned()
            .collect())
    }

    pub fn get_job(&self, principal: &Principal, profile_id: &str, job_id: &str) -> Result<Job> {
        let state = self.state()?;
        authorize_job(&state, principal, profile_id, job_id).cloned()
    }

    pub fn job_events(
        &self,
        principal: &Principal,
        profile_id: &str,
        job_id: &str,
        after: u64,
    ) -> Result<JobEvents> {
        let state = self.state()?;
        let job = authorize_job(&state, principal, profile_id, job_id)?;
        if after > job.last_sequence {
            return Err(Error::Validation("Event cursor is ahead of this job"));
        }
        Ok(JobEvents {
            events: state
                .events
                .get(job_id)
                .ok_or(Error::Storage)?
                .iter()
                .filter(|e| e.sequence > after)
                .cloned()
                .collect(),
            next_sequence: job.last_sequence,
        })
    }

    /// Runs only the local eligibility inventory. No graph or model calls occur.
    pub fn run_rebuild(
        &self,
        principal: &Principal,
        profile_id: &str,
        job_id: &str,
    ) -> Result<Job> {
        match self.start_rebuild(principal, profile_id, job_id)? {
            Some(work) => self.complete_rebuild(principal, work),
            None => self.get_job(principal, profile_id, job_id),
        }
    }

    /// Claims and durably starts queued work while capturing its authorized inputs.
    /// Returning None means another worker owns it, it is terminal, or it became stale.
    pub fn start_rebuild(
        &self,
        principal: &Principal,
        profile_id: &str,
        job_id: &str,
    ) -> Result<Option<RebuildWork>> {
        self.transact(|state| {
            let job = authorize_job(state, principal, profile_id, job_id)?;
            if job.status != JobStatus::Queued {
                return Ok(None);
            }
            if authorize(state, principal, profile_id)?.version != job.source_version {
                transition(
                    state,
                    job_id,
                    JobStatus::Invalidated,
                    "Corpus changed before rebuild",
                )?;
            } else {
                transition(
                    state,
                    job_id,
                    JobStatus::Running,
                    "Reviewing local eligibility; no semantic graph or voice acceptance",
                )?;
            }
            let job = state.jobs.get(job_id).cloned().ok_or(Error::NotFound)?;
            if job.status != JobStatus::Running {
                return Ok(None);
            }
            let evidence = state
                .evidence
                .values()
                .filter(|e| e.profile_id == profile_id && e.tenant_id == principal.tenant_id)
                .cloned()
                .collect();
            Ok(Some(RebuildWork { job, evidence }))
        })
    }

    /// Completes claimed local work only if current authorization and corpus version agree.
    /// A stale worker cannot publish after revocation, invalidation or process recovery.
    pub fn complete_rebuild(&self, principal: &Principal, work: RebuildWork) -> Result<Job> {
        let RebuildWork {
            job: started,
            evidence,
        } = work;
        let profile_id = started.profile_id.as_str();
        let job_id = started.id.as_str();
        self.get_job(principal, profile_id, job_id)?;
        // Compute outside the transaction; final publication fences the captured version.
        // Evidence follows stable BTreeMap evidence-ID order. Keep every record's
        // provenance, but only the first eligible review of identical bytes earns credit.
        // Do not union differently attributed spans across duplicate exports.
        let mut counted_hashes = BTreeSet::new();
        // A held-out duplicate must not leak into training through another export.
        let held_out_hashes: BTreeSet<&str> = evidence
            .iter()
            .filter(|e| e.input.split == EvidenceSplit::HeldOut)
            .map(|e| e.content_sha256.as_str())
            .collect();
        let items: Vec<InventoryItem> = evidence
            .iter()
            .map(|e| {
                let words = eligible_words(e);
                let credited_words = if words > 0
                    && !held_out_hashes.contains(e.content_sha256.as_str())
                    && counted_hashes.insert(e.content_sha256.clone())
                {
                    words
                } else {
                    0
                };
                InventoryItem {
                    evidence_id: e.id.clone(),
                    content_sha256: e.content_sha256.clone(),
                    eligible_original_words: credited_words,
                }
            })
            .collect();
        let inventory = EligibilityInventory {
            profile_version: started.source_version,
            eligible_original_words: items.iter().map(|e| e.eligible_original_words).sum(),
            evidence: items,
            semantic_graph: false,
            voice_accepted: false,
        };
        self.transact(|state| {
            let job = authorize_job(state, principal, profile_id, job_id)?;
            if job.status != JobStatus::Running { return Ok(job.clone()); }
            if authorize(state, principal, profile_id)?.version != started.source_version {
                transition(state, job_id, JobStatus::Invalidated, "Corpus changed during rebuild; result discarded")?;
            } else {
                state.jobs.get_mut(job_id).ok_or(Error::NotFound)?.inventory = Some(inventory);
                transition(state, job_id, JobStatus::Completed, "Local eligibility inventory complete; semantic graph and human voice acceptance remain unavailable")?;
            }
            state.jobs.get(job_id).cloned().ok_or(Error::NotFound)
        })
    }
}

fn validate_principal(principal: &Principal) -> Result<()> {
    if principal.tenant_id.trim().is_empty() || principal.subject.trim().is_empty() {
        return Err(Error::Forbidden);
    }
    Ok(())
}

fn validate_state(state: &State) -> Result<()> {
    if state.schema_version != 1 {
        return Err(Error::Storage);
    }
    for (id, profile) in &state.profiles {
        if id != &profile.id || profile.tenant_id.is_empty() {
            return Err(Error::Storage);
        }
    }
    for (id, evidence) in &state.evidence {
        validate_input(&evidence.input, false).map_err(|_| Error::Storage)?;
        let profile = state
            .profiles
            .get(&evidence.profile_id)
            .ok_or(Error::Storage)?;
        let hash = format!("{:x}", Sha256::digest(evidence.input.text.as_bytes()));
        if id != &evidence.id
            || profile.tenant_id != evidence.tenant_id
            || evidence.profile_version > profile.version
            || evidence.revoked_at.is_some()
            || hash != evidence.content_sha256
            || state.tombstones.contains_key(id)
        {
            return Err(Error::Storage);
        }
        if evidence.input.reviewed_spans.is_empty() != evidence.span_review.is_none() {
            return Err(Error::Storage);
        }
        if let Some(review) = &evidence.span_review
            && (review.content_sha256 != hash || review.reviewer_subject.is_empty())
        {
            return Err(Error::Storage);
        }
    }
    for (id, job) in &state.jobs {
        let profile = state.profiles.get(&job.profile_id).ok_or(Error::Storage)?;
        let events = state.events.get(id).ok_or(Error::Storage)?;
        if id != &job.id
            || profile.tenant_id != job.tenant_id
            || job.source_version > profile.version
            || events.is_empty()
            || events.len() as u64 != job.last_sequence
            || events
                .iter()
                .enumerate()
                .any(|(index, event)| event.sequence != index as u64 + 1)
        {
            return Err(Error::Storage);
        }
    }
    crate::external::validate_operations(state)?;
    crate::article::validate_articles(state)
}

pub(crate) fn authorize<'a>(
    state: &'a State,
    principal: &Principal,
    profile_id: &str,
) -> Result<&'a Profile> {
    validate_principal(principal)?;
    state
        .profiles
        .get(profile_id)
        .filter(|p| p.tenant_id == principal.tenant_id && principal.allows_profile(&p.id))
        .ok_or(Error::NotFound)
}

fn authorize_job<'a>(
    state: &'a State,
    principal: &Principal,
    profile_id: &str,
    job_id: &str,
) -> Result<&'a Job> {
    authorize(state, principal, profile_id)?;
    state
        .jobs
        .get(job_id)
        .filter(|j| j.profile_id == profile_id && j.tenant_id == principal.tenant_id)
        .ok_or(Error::NotFound)
}

fn validate_text(value: &str, limit: usize, message: &'static str) -> Result<()> {
    if value.trim().is_empty() || value.len() > limit {
        return Err(Error::Validation(message));
    }
    Ok(())
}

fn validate_permissions(
    permissions: &EvidencePermissions,
    require_allowed_uses: bool,
) -> Result<()> {
    if !permissions.consent_confirmed {
        return Err(Error::Validation(
            "Explicit collection consent is required; remove evidence to withdraw it",
        ));
    }
    validate_text(
        &permissions.source_authority,
        4096,
        "Source authority is required and bounded",
    )?;
    if (require_allowed_uses && permissions.allowed_uses.is_empty())
        || permissions.allowed_uses.len() > 32
    {
        return Err(Error::Validation(
            "Explicit bounded allowed uses are required",
        ));
    }
    for purpose in &permissions.allowed_uses {
        validate_text(purpose, 80, "Allowed use is empty or too long")?;
    }
    Ok(())
}

fn validate_input(input: &EvidenceInput, require_allowed_uses: bool) -> Result<()> {
    validate_text(
        &input.source_id,
        512,
        "Source identity is required and bounded",
    )?;
    validate_text(
        &input.text,
        MAX_EVIDENCE_BYTES,
        "Evidence text is required and must not exceed 1 MiB",
    )?;
    validate_text(
        &input.context.channel,
        256,
        "Channel is required and bounded",
    )?;
    validate_text(
        &input.context.audience,
        512,
        "Audience is required and bounded",
    )?;
    if let Some(timestamp) = &input.context.occurred_at
        && chrono::DateTime::parse_from_rfc3339(timestamp).is_err()
    {
        return Err(Error::Validation(
            "Evidence time must be RFC3339 or null when unknown",
        ));
    }
    validate_permissions(&input.permissions, require_allowed_uses)?;
    if input.reviewed_spans.len() > 10_000 {
        return Err(Error::Validation("Too many reviewed spans"));
    }
    if !input.reviewed_spans.is_empty() && !input.span_review_confirmed {
        return Err(Error::Validation(
            "Reviewed spans require explicit confirmation",
        ));
    }
    let mut previous_end = 0;
    for span in &input.reviewed_spans {
        if span.start_byte < previous_end
            || span.start_byte >= span.end_byte
            || span.end_byte > input.text.len()
            || !input.text.is_char_boundary(span.start_byte)
            || !input.text.is_char_boundary(span.end_byte)
        {
            return Err(Error::Validation(
                "Reviewed spans must be ordered, nonoverlapping UTF-8 byte ranges",
            ));
        }
        previous_end = span.end_byte;
    }
    Ok(())
}

fn eligible_words(evidence: &Evidence) -> usize {
    let input = &evidence.input;
    if input.split != EvidenceSplit::Training
        || evidence.span_review.is_none()
        || !input.span_review_confirmed
        || !input
            .permissions
            .allowed_uses
            .iter()
            .any(|purpose| purpose == "voice_analysis")
    {
        return 0;
    }
    input
        .reviewed_spans
        .iter()
        .filter(|span| span.authorship == Authorship::HumanOriginal)
        .map(|span| {
            input.text[span.start_byte..span.end_byte]
                .split_whitespace()
                .count()
        })
        .sum()
}

fn advance_version(state: &mut State, profile_id: &str) -> Result<u64> {
    let profile = state.profiles.get_mut(profile_id).ok_or(Error::NotFound)?;
    profile.version = profile.version.checked_add(1).ok_or(Error::Storage)?;
    Ok(profile.version)
}

fn invalidate_jobs(state: &mut State, profile_id: &str) -> Result<()> {
    crate::article::invalidate_articles(state, profile_id);
    crate::external::invalidate_operations(state, profile_id)?;
    let ids: Vec<String> = state
        .jobs
        .values()
        .filter(|j| j.profile_id == profile_id && j.status != JobStatus::Invalidated)
        .map(|j| j.id.clone())
        .collect();
    for id in ids {
        transition(
            state,
            &id,
            JobStatus::Invalidated,
            "Corpus changed; prior derived results invalidated",
        )?;
    }
    Ok(())
}

fn transition(state: &mut State, job_id: &str, status: JobStatus, message: &str) -> Result<()> {
    let job = state.jobs.get_mut(job_id).ok_or(Error::NotFound)?;
    job.status = status;
    job.updated_at = now();
    job.message = message.into();
    job.last_sequence = job.last_sequence.checked_add(1).ok_or(Error::Storage)?;
    if status != JobStatus::Completed {
        job.inventory = None;
    }
    state
        .events
        .get_mut(job_id)
        .ok_or(Error::Storage)?
        .push(JobEvent {
            sequence: job.last_sequence,
            at: job.updated_at.clone(),
            status,
            message: message.into(),
        });
    Ok(())
}

pub(crate) fn now() -> String {
    Utc::now().to_rfc3339()
}

fn reject_symlink(path: &Path) -> Result<()> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => {
            Err(Error::Validation("Symlink storage paths are not permitted"))
        }
        Ok(_) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(Error::Storage),
    }
}

fn persist(root: &Path, state: &State) -> Result<()> {
    let destination = root.join("state.json");
    let pending = root.join(".state.pending");
    reject_symlink(&destination)?;
    reject_symlink(&pending)?;
    let bytes = serde_json::to_vec(state).map_err(|_| Error::Storage)?;
    if bytes.len() as u64 > MAX_STATE_BYTES {
        return Err(Error::Validation("Local store capacity reached"));
    }
    let result = (|| {
        let mut file = private_file_options()
            .create_new(true)
            .write(true)
            .open(&pending)
            .map_err(|_| Error::Storage)?;
        file.write_all(&bytes).map_err(|_| Error::Storage)?;
        file.sync_all().map_err(|_| Error::Storage)?;
        drop(file);
        fs::rename(&pending, &destination).map_err(|_| Error::Storage)?;
        sync_directory(root)
    })();
    if result.is_err() {
        // A failed attempt must not leave another readable copy of a revoked payload.
        let _ = fs::remove_file(&pending);
    }
    result
}

fn private_file_options() -> OpenOptions {
    let options = OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        let mut options = options;
        options.mode(0o600);
        options
    }
    #[cfg(not(unix))]
    options
}

#[cfg(unix)]
fn sync_directory(root: &Path) -> Result<()> {
    File::open(root)
        .and_then(|directory| directory.sync_all())
        .map_err(|_| Error::Storage)
}

#[cfg(not(unix))]
fn sync_directory(_root: &Path) -> Result<()> {
    // File contents are flushed; native power-loss directory durability is unverified.
    Ok(())
}
