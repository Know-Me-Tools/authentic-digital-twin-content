//! Synthetic composition receipts through the real canonical filesystem Store.
use adt_core::*;
use serde_json::Value;
use std::fs;

fn owner() -> Principal {
    Principal {
        tenant_id: "composition-tenant".into(),
        subject: "synthetic-editor".into(),
        profile_ids: vec!["*".into()],
        can_create_profiles: true,
    }
}

fn evidence(source: &str, text: &str, split: EvidenceSplit) -> EvidenceInput {
    EvidenceInput {
        source_id: source.into(),
        text: text.into(),
        authorship: Authorship::HumanOriginal,
        context: EvidenceContext {
            channel: "article".into(),
            audience: "trip-organizers".into(),
            occurred_at: None,
        },
        permissions: EvidencePermissions {
            consent_confirmed: true,
            allowed_uses: [
                "voice_analysis",
                "generation",
                "evaluation",
                "external_generation",
                "remote_retention",
            ]
            .into_iter()
            .map(str::to_owned)
            .collect(),
            source_authority: "Synthetic fixture; no actual author or transmission permission"
                .into(),
        },
        split,
        reviewed_spans: vec![ReviewedSpan {
            start_byte: 0,
            end_byte: text.len(),
            authorship: Authorship::HumanOriginal,
        }],
        span_review_confirmed: true,
    }
}

fn prepared(
    store: &Store,
    principal: &Principal,
    allow_external: bool,
) -> (Profile, ArticlePacket, String) {
    let profile = store
        .create_profile(principal, "Synthetic Mira".into(), None)
        .unwrap();
    let mut input = evidence(
        "selected",
        "CORE-SELECTED: Write each constraint down before comparing plans.",
        EvidenceSplit::Training,
    );
    if !allow_external {
        input
            .permissions
            .allowed_uses
            .retain(|value| value != "external_generation");
    }
    let selected = store
        .add_evidence(principal, &profile.id, &input)
        .unwrap()
        .evidence;
    store
        .add_evidence(
            principal,
            &profile.id,
            &evidence(
                "heldout",
                "HELDOUT-PRIVATE-CANARY: Keep another way of describing choices separate.",
                EvidenceSplit::HeldOut,
            ),
        )
        .unwrap();
    store
        .add_evidence(
            principal,
            &profile.id,
            &evidence(
                "unselected",
                "UNSELECTED-PRIVATE-CANARY: Explain a separate topic without reusing it.",
                EvidenceSplit::Training,
            ),
        )
        .unwrap();
    let profile = store.get_profile(principal, &profile.id).unwrap();
    let packet = store
        .prepare_article(
            principal,
            &profile.id,
            &prepare_input(profile.version, &selected.id),
        )
        .unwrap();
    (profile, packet, selected.id)
}

fn prepare_input(expected_version: u64, evidence_id: &str) -> ArticlePrepareInput {
    ArticlePrepareInput {
        expected_version,
        evidence_ids: vec![evidence_id.into()],
        brief: ArticleBrief {
            title: "Synthetic group trip".into(),
            reader_problem: "BRIEF-PRIVATE-CANARY: conflicting choices delay booking".into(),
            reader_stakes: "A booking deadline requires a decision".into(),
            audience: "trip-organizers".into(),
            channel: "article".into(),
            purpose: "Explain a choice process".into(),
            mechanism: "Compare constraints".into(),
            desired_artifact: "A decision worksheet".into(),
        },
    }
}

fn start(packet: &ArticlePacket, id: &str) -> ArticleCompositionStartInput {
    ArticleCompositionStartInput {
        expected_version: packet.metadata.profile_version,
        expected_revision: packet.metadata.revision,
        request_id: id.into(),
        request_sha256: "a".repeat(64),
        destination_sha256: "b".repeat(64),
    }
}

fn draft(packet: &ArticlePacket) -> ArticleDraftInput {
    let excerpt = &packet.excerpts[0];
    ArticleDraftInput {
        expected_version: packet.metadata.profile_version,
        expected_revision: packet.metadata.revision,
        opening:
            "DRAFT-PRIVATE-CANARY: the group faces a booking deadline before agreeing on plans."
                .into(),
        mechanism: "Write each constraint down before comparing destinations.".into(),
        conclusion: "Complete the worksheet and leave unresolved claims open.".into(),
        citations: vec![ArticleCitation {
            section: ArticleSection::Mechanism,
            claim: "Write each constraint down".into(),
            evidence_id: excerpt.evidence_id.clone(),
            content_sha256: excerpt.content_sha256.clone(),
            start_byte: excerpt.start_byte,
            end_byte: excerpt.end_byte,
        }],
        provenance: ArticleProvenance {
            authorship: ArticleAuthorship::AiGenerated,
            provider: Some("synthetic-provider".into()),
            model: Some("fixture-model".into()),
            tool: Some("adt-stateless-composer".into()),
        },
        artifact: ArticleArtifact {
            description: "Decision worksheet".into(),
            content: "Option | Requirement | Evidence | Decision".into(),
            use_instructions: "Fill in the rows before booking.".into(),
            expected_result: "A decision with unresolved evidence visible.".into(),
            verification: ArticleArtifactVerification {
                status: ArticleVerificationStatus::NotRun,
                method: "Not executed".into(),
                observed_result: "No usability claim".into(),
            },
        },
    }
}

#[test]
fn composition_commits_draft_and_receipt_once_and_survives_restart() {
    let root = tempfile::tempdir().unwrap();
    let principal = owner();
    let store = Store::open(root.path()).unwrap();
    let (profile, packet, _) = prepared(&store, &principal, true);
    let input = start(&packet, "request-one");
    let (attempt, dispatch) = store
        .begin_article_composition(&principal, &profile.id, &packet.metadata.id, &input)
        .unwrap();
    assert!(dispatch);
    assert_eq!(attempt.status, ArticleCompositionStatus::Pending);
    assert!(
        !store
            .begin_article_composition(&principal, &profile.id, &packet.metadata.id, &input)
            .unwrap()
            .1
    );
    let output = draft(&packet);
    let composed = store
        .finish_article_composition(
            &principal,
            &profile.id,
            &packet.metadata.id,
            &input.request_id,
            &output,
            &"c".repeat(64),
        )
        .unwrap();
    assert_eq!(composed.metadata.revision, 1);
    assert_eq!(
        composed.composition_attempt.as_ref().unwrap().status,
        ArticleCompositionStatus::Succeeded
    );
    assert!(
        !store
            .begin_article_composition(&principal, &profile.id, &packet.metadata.id, &input)
            .unwrap()
            .1
    );
    assert_eq!(
        store
            .finish_article_composition(
                &principal,
                &profile.id,
                &packet.metadata.id,
                &input.request_id,
                &output,
                &"c".repeat(64)
            )
            .unwrap(),
        composed
    );
    let export = store
        .export_article(&principal, &profile.id, &packet.metadata.id)
        .unwrap();
    assert_eq!(
        export.manifest.provenance_basis,
        "host_observed_composition"
    );
    assert!(
        export
            .markdown
            .contains("composed through the configured host adapter")
    );
    let serialized = serde_json::to_string(&export).unwrap();
    assert!(!serialized.contains("HELDOUT-PRIVATE-CANARY"));
    assert!(!serialized.contains("UNSELECTED-PRIVATE-CANARY"));
    assert_eq!(
        store
            .article_evaluation(&principal, &profile.id, &packet.metadata.id)
            .unwrap()
            .human_voice_verdict,
        "pending"
    );
    drop(store);
    let store = Store::open(root.path()).unwrap();
    assert_eq!(
        store
            .article_packet(&principal, &profile.id, &packet.metadata.id)
            .unwrap(),
        composed
    );
    assert!(
        !store
            .begin_article_composition(&principal, &profile.id, &packet.metadata.id, &input)
            .unwrap()
            .1
    );
    let mut revision = draft(&composed);
    revision.conclusion =
        "MANUAL-REVISION: compare the remaining constraint before booking.".into();
    store
        .submit_article_draft(&principal, &profile.id, &packet.metadata.id, &revision)
        .unwrap();
    assert_eq!(
        store
            .export_article(&principal, &profile.id, &packet.metadata.id)
            .unwrap()
            .manifest
            .provenance_basis,
        "caller_reported"
    );
    assert!(
        !store
            .begin_article_composition(&principal, &profile.id, &packet.metadata.id, &input)
            .unwrap()
            .1
    );
    let mut mismatched = input.clone();
    mismatched.destination_sha256 = "d".repeat(64);
    assert_eq!(
        store.begin_article_composition(&principal, &profile.id, &packet.metadata.id, &mismatched),
        Err(Error::Conflict)
    );
}

#[test]
fn pending_and_uncertain_attempts_survive_restart_and_block_replay_or_manual_overwrite() {
    let root = tempfile::tempdir().unwrap();
    let principal = owner();
    let store = Store::open(root.path()).unwrap();
    let (profile, packet, _) = prepared(&store, &principal, true);
    let input = start(&packet, "request-pending");
    store
        .begin_article_composition(&principal, &profile.id, &packet.metadata.id, &input)
        .unwrap();
    drop(store);
    let store = Store::open(root.path()).unwrap();
    assert!(
        !store
            .begin_article_composition(&principal, &profile.id, &packet.metadata.id, &input)
            .unwrap()
            .1
    );
    assert_eq!(
        store.begin_article_composition(
            &principal,
            &profile.id,
            &packet.metadata.id,
            &start(&packet, "new-request")
        ),
        Err(Error::Conflict)
    );
    assert_eq!(
        store.submit_article_draft(
            &principal,
            &profile.id,
            &packet.metadata.id,
            &draft(&packet)
        ),
        Err(Error::Conflict)
    );
    let failed = store
        .fail_article_composition(
            &principal,
            &profile.id,
            &packet.metadata.id,
            &input.request_id,
            true,
        )
        .unwrap();
    assert_eq!(failed.status, ArticleCompositionStatus::Uncertain);
    assert_eq!(
        store.fail_article_composition(
            &principal,
            &profile.id,
            &packet.metadata.id,
            &input.request_id,
            false
        ),
        Err(Error::Conflict)
    );
    assert_eq!(
        store.finish_article_composition(
            &principal,
            &profile.id,
            &packet.metadata.id,
            &input.request_id,
            &draft(&packet),
            &"c".repeat(64)
        ),
        Err(Error::Conflict)
    );
    drop(store);
    let store = Store::open(root.path()).unwrap();
    assert_eq!(
        store
            .article_packet(&principal, &profile.id, &packet.metadata.id)
            .unwrap()
            .composition_attempt
            .unwrap()
            .status,
        ArticleCompositionStatus::Uncertain
    );
    assert_eq!(
        store.submit_article_draft(
            &principal,
            &profile.id,
            &packet.metadata.id,
            &draft(&packet)
        ),
        Err(Error::Conflict)
    );
    assert!(
        !store
            .begin_article_composition(&principal, &profile.id, &packet.metadata.id, &input)
            .unwrap()
            .1
    );
}

#[test]
fn composition_requires_selected_source_permission_and_profile_scope() {
    let root = tempfile::tempdir().unwrap();
    let principal = owner();
    let store = Store::open(root.path()).unwrap();
    let (profile, packet, _) = prepared(&store, &principal, false);
    assert!(
        store
            .article_packet(&principal, &profile.id, &packet.metadata.id)
            .is_ok()
    );
    assert_eq!(
        store.article_composition_packet(&principal, &profile.id, &packet.metadata.id),
        Err(Error::Forbidden)
    );
    assert_eq!(
        store.begin_article_composition(
            &principal,
            &profile.id,
            &packet.metadata.id,
            &start(&packet, "request-one")
        ),
        Err(Error::Forbidden)
    );
    let (other, other_packet, _) = prepared(&store, &principal, true);
    let selected = store
        .article_composition_packet(&principal, &other.id, &other_packet.metadata.id)
        .unwrap();
    assert_eq!(selected.excerpts.len(), 1);
    assert!(selected.excerpts[0].text.contains("CORE-SELECTED"));
    let foreign = Principal {
        tenant_id: "foreign-tenant".into(),
        ..principal.clone()
    };
    assert!(
        store
            .article_composition_packet(&foreign, &other.id, &other_packet.metadata.id)
            .is_err()
    );
    assert!(
        store
            .begin_article_composition(
                &principal,
                &profile.id,
                &other_packet.metadata.id,
                &start(&other_packet, "request-one")
            )
            .is_err()
    );
}

#[test]
fn revocation_clears_private_payloads_but_preserves_unresolved_attempt_metadata() {
    let root = tempfile::tempdir().unwrap();
    let principal = owner();
    let store = Store::open(root.path()).unwrap();
    let (profile, packet, selected) = prepared(&store, &principal, true);
    let input = start(&packet, "request-revoked");
    store
        .begin_article_composition(&principal, &profile.id, &packet.metadata.id, &input)
        .unwrap();
    store
        .delete_evidence(&principal, &profile.id, &selected)
        .unwrap();
    assert_eq!(
        store.finish_article_composition(
            &principal,
            &profile.id,
            &packet.metadata.id,
            &input.request_id,
            &draft(&packet),
            &"c".repeat(64)
        ),
        Err(Error::Conflict)
    );
    assert_eq!(
        store.begin_article_composition(&principal, &profile.id, &packet.metadata.id, &input),
        Err(Error::Conflict)
    );
    let receipt = store
        .fail_article_composition(
            &principal,
            &profile.id,
            &packet.metadata.id,
            &input.request_id,
            true,
        )
        .unwrap();
    assert_eq!(receipt.status, ArticleCompositionStatus::Uncertain);
    drop(store);
    let saved = fs::read_to_string(root.path().join("state.json")).unwrap();
    assert!(!saved.contains("CORE-SELECTED"));
    assert!(!saved.contains("BRIEF-PRIVATE-CANARY"));
    assert!(!saved.contains("DRAFT-PRIVATE-CANARY"));
    let snapshot: Value = serde_json::from_str(&saved).unwrap();
    let record = &snapshot["articles"][&packet.metadata.id];
    assert!(record["payload"].is_null());
    assert_eq!(
        record["composition_attempts"][0]["request_id"],
        input.request_id
    );
    assert_eq!(record["composition_attempts"][0]["status"], "uncertain");
    let store = Store::open(root.path()).unwrap();
    assert_eq!(
        store.article_packet(&principal, &profile.id, &packet.metadata.id),
        Err(Error::Conflict)
    );
    assert_eq!(
        store
            .fail_article_composition(
                &principal,
                &profile.id,
                &packet.metadata.id,
                &input.request_id,
                true
            )
            .unwrap(),
        receipt
    );
}

#[test]
fn failed_attempt_needs_revision_advance_and_cannot_promote_verification_or_authorship() {
    let root = tempfile::tempdir().unwrap();
    let principal = owner();
    let store = Store::open(root.path()).unwrap();
    let (profile, packet, _) = prepared(&store, &principal, true);
    let input = start(&packet, "first-request");
    store
        .begin_article_composition(&principal, &profile.id, &packet.metadata.id, &input)
        .unwrap();
    let mut false_claim = draft(&packet);
    false_claim.artifact.verification.status = ArticleVerificationStatus::Pass;
    assert!(
        store
            .finish_article_composition(
                &principal,
                &profile.id,
                &packet.metadata.id,
                &input.request_id,
                &false_claim,
                &"c".repeat(64)
            )
            .is_err()
    );
    false_claim = draft(&packet);
    false_claim.provenance.authorship = ArticleAuthorship::Unknown;
    assert!(
        store
            .finish_article_composition(
                &principal,
                &profile.id,
                &packet.metadata.id,
                &input.request_id,
                &false_claim,
                &"c".repeat(64)
            )
            .is_err()
    );
    store
        .fail_article_composition(
            &principal,
            &profile.id,
            &packet.metadata.id,
            &input.request_id,
            false,
        )
        .unwrap();
    assert_eq!(
        store.begin_article_composition(
            &principal,
            &profile.id,
            &packet.metadata.id,
            &start(&packet, "second-request")
        ),
        Err(Error::Conflict)
    );
    let revision = store
        .submit_article_draft(
            &principal,
            &profile.id,
            &packet.metadata.id,
            &draft(&packet),
        )
        .unwrap();
    assert!(
        store
            .begin_article_composition(
                &principal,
                &profile.id,
                &packet.metadata.id,
                &start(&revision, "second-request")
            )
            .unwrap()
            .1
    );
    assert!(
        !store
            .begin_article_composition(&principal, &profile.id, &packet.metadata.id, &input)
            .unwrap()
            .1
    );
}

#[test]
fn prior_article_snapshot_without_attempt_history_remains_readable() {
    let root = tempfile::tempdir().unwrap();
    let principal = owner();
    let store = Store::open(root.path()).unwrap();
    let (profile, packet, _) = prepared(&store, &principal, true);
    drop(store);
    let path = root.path().join("state.json");
    let mut snapshot: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    snapshot["articles"][&packet.metadata.id]
        .as_object_mut()
        .unwrap()
        .remove("composition_attempts");
    fs::write(&path, serde_json::to_vec_pretty(&snapshot).unwrap()).unwrap();
    let store = Store::open(root.path()).unwrap();
    assert!(
        store
            .article_packet(&principal, &profile.id, &packet.metadata.id)
            .unwrap()
            .composition_attempt
            .is_none()
    );
}

#[test]
fn permission_edit_preserves_evidence_and_invalidates_inflight_composition_and_jobs() {
    let root = tempfile::tempdir().unwrap();
    let principal = owner();
    let store = Store::open(root.path()).unwrap();
    let (profile, packet, selected) = prepared(&store, &principal, true);
    let original = store
        .list_evidence(&principal, &profile.id)
        .unwrap()
        .into_iter()
        .find(|item| item.id == selected)
        .unwrap();
    let attempt = start(&packet, "permission-edit-inflight");
    store
        .begin_article_composition(&principal, &profile.id, &packet.metadata.id, &attempt)
        .unwrap();
    let job = store
        .enqueue_rebuild(&principal, &profile.id, Some(profile.version))
        .unwrap();
    let work = store
        .start_rebuild(&principal, &profile.id, &job.id)
        .unwrap()
        .unwrap();
    let mut permissions = original.input.permissions.clone();
    permissions
        .allowed_uses
        .retain(|purpose| purpose != "generation");
    let changed = store
        .update_evidence_permissions(
            &principal,
            &profile.id,
            &selected,
            &EvidencePermissionUpdateInput {
                expected_version: profile.version,
                permissions: permissions.clone(),
            },
        )
        .unwrap();
    assert!(changed.changed);
    assert_eq!(changed.profile_version, profile.version + 1);
    let history = &changed.evidence.permission_history;
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].previous, original.input.permissions);
    assert_eq!(history[0].updated, permissions);
    assert_eq!(history[0].changed_by, principal.subject);
    assert_eq!(history[0].profile_version, changed.profile_version);
    assert!(chrono::DateTime::parse_from_rfc3339(&history[0].changed_at).is_ok());
    let mut preserved = changed.evidence.clone();
    preserved.input.permissions = original.input.permissions.clone();
    preserved.profile_version = original.profile_version;
    preserved.permission_history.clear();
    assert_eq!(preserved, original);
    assert_eq!(
        store.article_packet(&principal, &profile.id, &packet.metadata.id),
        Err(Error::Conflict)
    );
    assert_eq!(
        store.finish_article_composition(
            &principal,
            &profile.id,
            &packet.metadata.id,
            &attempt.request_id,
            &draft(&packet),
            &"c".repeat(64),
        ),
        Err(Error::Conflict)
    );
    assert_eq!(
        store.complete_rebuild(&principal, work).unwrap().status,
        JobStatus::Invalidated
    );
    store
        .fail_article_composition(
            &principal,
            &profile.id,
            &packet.metadata.id,
            &attempt.request_id,
            true,
        )
        .unwrap();
    drop(store);
    let store = Store::open(root.path()).unwrap();
    let restored = store
        .list_evidence(&principal, &profile.id)
        .unwrap()
        .into_iter()
        .find(|item| item.id == selected)
        .unwrap();
    assert_eq!(restored, changed.evidence);
    let snapshot: Value =
        serde_json::from_slice(&fs::read(root.path().join("state.json")).unwrap()).unwrap();
    assert!(snapshot["articles"][&packet.metadata.id]["payload"].is_null());
    assert_eq!(
        snapshot["articles"][&packet.metadata.id]["composition_attempts"][0]["status"],
        "uncertain"
    );
    assert!(
        !serde_json::to_string(&restored.permission_history)
            .unwrap()
            .contains(&original.input.text)
    );
}

#[test]
fn permission_noop_withdrawal_and_deletion_preserve_exact_audit_semantics() {
    let root = tempfile::tempdir().unwrap();
    let principal = owner();
    let store = Store::open(root.path()).unwrap();
    let profile = store
        .create_profile(&principal, "Synthetic permission subject".into(), None)
        .unwrap();
    let original = store
        .add_evidence(
            &principal,
            &profile.id,
            &evidence(
                "permission-source",
                "SYNTHETIC-LOCAL-SOURCE words.",
                EvidenceSplit::HeldOut,
            ),
        )
        .unwrap()
        .evidence;
    let before = fs::read(root.path().join("state.json")).unwrap();
    let unchanged = store
        .update_evidence_permissions(
            &principal,
            &profile.id,
            &original.id,
            &EvidencePermissionUpdateInput {
                expected_version: original.profile_version,
                permissions: original.input.permissions.clone(),
            },
        )
        .unwrap();
    assert!(!unchanged.changed);
    assert_eq!(unchanged.evidence, original);
    assert_eq!(unchanged.profile_version, original.profile_version);
    assert_eq!(fs::read(root.path().join("state.json")).unwrap(), before);
    let mut withdrawn = original.input.permissions.clone();
    withdrawn.allowed_uses.clear();
    withdrawn.source_authority = "SYNTHETIC-PERMISSION-AUDIT-ONLY".into();
    let updated = store
        .update_evidence_permissions(
            &principal,
            &profile.id,
            &original.id,
            &EvidencePermissionUpdateInput {
                expected_version: original.profile_version,
                permissions: withdrawn,
            },
        )
        .unwrap();
    assert!(updated.evidence.input.permissions.allowed_uses.is_empty());
    assert_eq!(updated.evidence.input.split, EvidenceSplit::HeldOut);
    drop(store);
    let store = Store::open(root.path()).unwrap();
    assert_eq!(
        store.list_evidence(&principal, &profile.id).unwrap(),
        vec![updated.evidence.clone()]
    );
    let restored = store
        .update_evidence_permissions(
            &principal,
            &profile.id,
            &original.id,
            &EvidencePermissionUpdateInput {
                expected_version: updated.profile_version,
                permissions: original.input.permissions.clone(),
            },
        )
        .unwrap();
    assert_eq!(restored.profile_version, original.profile_version + 2);
    assert_eq!(restored.evidence.permission_history.len(), 2);
    assert_eq!(
        restored.evidence.permission_history[1].previous,
        updated.evidence.input.permissions
    );
    let unedited = store
        .add_evidence(
            &principal,
            &profile.id,
            &evidence(
                "unedited-source",
                "SYNTHETIC-UNEDITED-SOURCE words.",
                EvidenceSplit::HeldOut,
            ),
        )
        .unwrap()
        .evidence;
    store
        .delete_evidence(&principal, &profile.id, &original.id)
        .unwrap();
    store
        .delete_evidence(&principal, &profile.id, &unedited.id)
        .unwrap();
    let repeated = store
        .delete_evidence(&principal, &profile.id, &original.id)
        .unwrap();
    assert!(repeated.already_revoked);
    drop(store);
    let store = Store::open(root.path()).unwrap();
    assert!(
        store
            .list_evidence(&principal, &profile.id)
            .unwrap()
            .is_empty()
    );
    let saved = fs::read_to_string(root.path().join("state.json")).unwrap();
    assert!(!saved.contains("SYNTHETIC-LOCAL-SOURCE"));
    assert!(!saved.contains("SYNTHETIC-UNEDITED-SOURCE"));
    let snapshot: Value = serde_json::from_str(&saved).unwrap();
    let edited_tombstone = &snapshot["tombstones"][&original.id];
    assert_eq!(
        edited_tombstone["permission_history"],
        serde_json::to_value(&restored.evidence.permission_history).unwrap()
    );
    assert_eq!(
        edited_tombstone["permission_history"][0]["updated"]["source_authority"],
        "SYNTHETIC-PERMISSION-AUDIT-ONLY"
    );
    assert_eq!(
        edited_tombstone["final_permissions"],
        serde_json::to_value(&restored.evidence.input.permissions).unwrap()
    );
    let unedited_tombstone = &snapshot["tombstones"][&unedited.id];
    assert!(unedited_tombstone.get("permission_history").is_none());
    assert_eq!(
        unedited_tombstone["final_permissions"],
        serde_json::to_value(&unedited.input.permissions).unwrap()
    );
    for tombstone in [edited_tombstone, unedited_tombstone] {
        for field in ["text", "reviewed_spans", "context", "source_id", "input"] {
            assert!(tombstone.get(field).is_none(), "tombstone kept {field}");
        }
    }
}

#[test]
fn permission_updates_reject_stale_foreign_deleted_and_collection_withdrawal() {
    let root = tempfile::tempdir().unwrap();
    let principal = owner();
    let store = Store::open(root.path()).unwrap();
    let (profile, _, selected) = prepared(&store, &principal, true);
    let original = store
        .list_evidence(&principal, &profile.id)
        .unwrap()
        .into_iter()
        .find(|item| item.id == selected)
        .unwrap();
    let mut input = EvidencePermissionUpdateInput {
        expected_version: profile.version - 1,
        permissions: original.input.permissions.clone(),
    };
    let before = fs::read(root.path().join("state.json")).unwrap();
    assert_eq!(
        store.update_evidence_permissions(&principal, &profile.id, &selected, &input),
        Err(Error::Conflict)
    );
    input.expected_version = profile.version;
    let foreign = Principal {
        tenant_id: "other-tenant".into(),
        ..principal.clone()
    };
    assert_eq!(
        store.update_evidence_permissions(&foreign, &profile.id, &selected, &input),
        Err(Error::NotFound)
    );
    let denied = Principal {
        profile_ids: vec![],
        ..principal.clone()
    };
    assert_eq!(
        store.update_evidence_permissions(&denied, &profile.id, &selected, &input),
        Err(Error::NotFound)
    );
    input.permissions.consent_confirmed = false;
    assert!(matches!(
        store.update_evidence_permissions(&principal, &profile.id, &selected, &input),
        Err(Error::Validation(_))
    ));
    assert_eq!(fs::read(root.path().join("state.json")).unwrap(), before);
    let other = store
        .create_profile(&principal, "Other synthetic profile".into(), None)
        .unwrap();
    input.expected_version = other.version;
    input.permissions.consent_confirmed = true;
    assert_eq!(
        store.update_evidence_permissions(&principal, &other.id, &selected, &input),
        Err(Error::NotFound)
    );
    let deleted = store
        .delete_evidence(&principal, &profile.id, &selected)
        .unwrap();
    input.expected_version = deleted.profile_version;
    let before_deleted = fs::read(root.path().join("state.json")).unwrap();
    assert_eq!(
        store.update_evidence_permissions(&principal, &profile.id, &selected, &input),
        Err(Error::NotFound)
    );
    assert_eq!(
        fs::read(root.path().join("state.json")).unwrap(),
        before_deleted
    );
    let mut json = serde_json::to_value(&input).unwrap();
    json["text"] = Value::String("must not edit source".into());
    assert!(serde_json::from_value::<EvidencePermissionUpdateInput>(json).is_err());
}

#[test]
fn prior_evidence_snapshot_without_permission_history_remains_readable() {
    let root = tempfile::tempdir().unwrap();
    let principal = owner();
    let store = Store::open(root.path()).unwrap();
    let (profile, packet, selected) = prepared(&store, &principal, true);
    drop(store);
    let path = root.path().join("state.json");
    // Stores written before permission history existed have no such key, and their active
    // article corpus hashes cover that exact Evidence shape. Unedited evidence must still
    // serialize without the key, or an existing article fails validation on open.
    let snapshot: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert!(
        snapshot["evidence"]
            .as_object()
            .unwrap()
            .values()
            .all(|item| item.get("permission_history").is_none())
    );
    let store = Store::open(root.path()).unwrap();
    assert_eq!(
        store
            .article_metadata(&principal, &profile.id, &packet.metadata.id)
            .unwrap()
            .status,
        ArticleStatus::Prepared
    );
    assert!(
        store
            .list_evidence(&principal, &profile.id)
            .unwrap()
            .into_iter()
            .find(|item| item.id == selected)
            .unwrap()
            .permission_history
            .is_empty()
    );
}

#[test]
fn evidence_snapshot_pairs_permissions_with_the_version_used_to_reject_stale_edits() {
    let root = tempfile::tempdir().unwrap();
    let principal = owner();
    let store = Store::open(root.path()).unwrap();
    let (profile, _, selected) = prepared(&store, &principal, true);
    let before = store.evidence_snapshot(&principal, &profile.id).unwrap();
    let original = before
        .evidence
        .iter()
        .find(|item| item.id == selected)
        .unwrap();
    let mut withdrawn = original.input.permissions.clone();
    withdrawn.allowed_uses.clear();
    let updated = store
        .update_evidence_permissions(
            &principal,
            &profile.id,
            &selected,
            &EvidencePermissionUpdateInput {
                expected_version: before.profile.version,
                permissions: withdrawn,
            },
        )
        .unwrap();
    assert_eq!(
        store.update_evidence_permissions(
            &principal,
            &profile.id,
            &selected,
            &EvidencePermissionUpdateInput {
                expected_version: before.profile.version,
                permissions: original.input.permissions.clone(),
            },
        ),
        Err(Error::Conflict)
    );
    let after = store.evidence_snapshot(&principal, &profile.id).unwrap();
    assert_eq!(after.profile.version, updated.profile_version);
    assert_eq!(
        after.evidence.iter().find(|item| item.id == selected),
        Some(&updated.evidence)
    );
    assert_eq!(
        after.evidence,
        store.list_evidence(&principal, &profile.id).unwrap()
    );
    assert!(
        after
            .evidence
            .iter()
            .all(|item| item.profile_version <= after.profile.version)
    );
    let foreign = Principal {
        tenant_id: "foreign-tenant".into(),
        ..principal.clone()
    };
    assert_eq!(
        store.evidence_snapshot(&foreign, &profile.id),
        Err(Error::NotFound)
    );
}

#[test]
fn withdrawn_generation_source_is_refused_for_fresh_work_until_re_permissioned() {
    let root = tempfile::tempdir().unwrap();
    let principal = owner();
    let store = Store::open(root.path()).unwrap();
    let (profile, _, selected) = prepared(&store, &principal, true);
    let original = store
        .list_evidence(&principal, &profile.id)
        .unwrap()
        .into_iter()
        .find(|item| item.id == selected)
        .unwrap()
        .input
        .permissions;
    let mut withdrawn = original.clone();
    withdrawn.allowed_uses.retain(|value| value != "generation");
    let updated = store
        .update_evidence_permissions(
            &principal,
            &profile.id,
            &selected,
            &EvidencePermissionUpdateInput {
                expected_version: profile.version,
                permissions: withdrawn,
            },
        )
        .unwrap();
    assert!(updated.changed);
    let before = fs::read(root.path().join("state.json")).unwrap();
    assert!(matches!(
        store.prepare_article(
            &principal,
            &profile.id,
            &prepare_input(updated.profile_version, &selected)
        ),
        Err(Error::Validation(_))
    ));
    assert_eq!(fs::read(root.path().join("state.json")).unwrap(), before);
    let restored = store
        .update_evidence_permissions(
            &principal,
            &profile.id,
            &selected,
            &EvidencePermissionUpdateInput {
                expected_version: updated.profile_version,
                permissions: original,
            },
        )
        .unwrap();
    let fresh = store
        .prepare_article(
            &principal,
            &profile.id,
            &prepare_input(restored.profile_version, &selected),
        )
        .unwrap();
    assert_eq!(fresh.metadata.profile_version, restored.profile_version);
    assert!(!fresh.excerpts.is_empty());
    assert!(
        fresh
            .excerpts
            .iter()
            .all(|excerpt| excerpt.evidence_id == selected)
    );
}

#[test]
fn tombstones_written_before_audit_retention_still_load_and_stay_unchanged() {
    let root = tempfile::tempdir().unwrap();
    let principal = owner();
    let store = Store::open(root.path()).unwrap();
    let profile = store
        .create_profile(&principal, "Synthetic legacy tombstone".into(), None)
        .unwrap();
    let source = store
        .add_evidence(
            &principal,
            &profile.id,
            &evidence(
                "legacy-source",
                "SYNTHETIC-LEGACY-SOURCE words.",
                EvidenceSplit::HeldOut,
            ),
        )
        .unwrap()
        .evidence;
    store
        .delete_evidence(&principal, &profile.id, &source.id)
        .unwrap();
    drop(store);
    // Tombstones are not hashed, so removing the retention fields reproduces exactly the
    // shape persisted before audit retention existed.
    let path = root.path().join("state.json");
    let mut snapshot: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let tombstone = snapshot["tombstones"][&source.id].as_object_mut().unwrap();
    tombstone.remove("final_permissions");
    tombstone.remove("permission_history");
    let legacy = tombstone.clone();
    fs::write(&path, serde_json::to_vec_pretty(&snapshot).unwrap()).unwrap();
    let store = Store::open(root.path()).unwrap();
    assert!(
        store
            .delete_evidence(&principal, &profile.id, &source.id)
            .unwrap()
            .already_revoked
    );
    store
        .create_profile(&principal, "Synthetic persist trigger".into(), None)
        .unwrap();
    let saved: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(saved["tombstones"][&source.id], Value::Object(legacy));
}
