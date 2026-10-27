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
            &ArticlePrepareInput {
                expected_version: profile.version,
                evidence_ids: vec![selected.id.clone()],
                brief: ArticleBrief {
                    title: "Synthetic group trip".into(),
                    reader_problem: "BRIEF-PRIVATE-CANARY: conflicting choices delay booking"
                        .into(),
                    reader_stakes: "A booking deadline requires a decision".into(),
                    audience: "trip-organizers".into(),
                    channel: "article".into(),
                    purpose: "Explain a choice process".into(),
                    mechanism: "Compare constraints".into(),
                    desired_artifact: "A decision worksheet".into(),
                },
            },
        )
        .unwrap();
    (profile, packet, selected.id)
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
