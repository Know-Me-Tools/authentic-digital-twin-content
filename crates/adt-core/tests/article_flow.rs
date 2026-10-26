//! Synthetic assertions through the real canonical filesystem application path.
use adt_core::*;
use serde_json::Value;
use std::fs;

fn owner() -> Principal {
    Principal {
        tenant_id: "article-test-tenant".into(),
        subject: "synthetic-operator".into(),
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
            channel: "public-article".into(),
            audience: "trip-organizers".into(),
            occurred_at: None,
        },
        permissions: EvidencePermissions {
            consent_confirmed: true,
            allowed_uses: vec![
                "voice_analysis".into(),
                "generation".into(),
                "evaluation".into(),
            ],
            source_authority: "AI-generated synthetic fixture; simulated original assertion only"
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

fn prepare(version: u64, ids: Vec<String>) -> ArticlePrepareInput {
    ArticlePrepareInput {
        expected_version: version,
        evidence_ids: ids,
        brief: ArticleBrief {
            title: "Synthetic trip agreement".into(),
            reader_problem: "BRIEF-PRIVATE-CANARY: people cannot agree on a destination".into(),
            reader_stakes: "A booking deadline makes unresolved constraints costly".into(),
            audience: "trip-organizers".into(),
            channel: "public-article".into(),
            purpose: "Explain how to compare constraints".into(),
            mechanism: "Separate hard requirements from preferences".into(),
            desired_artifact: "An editable worksheet".into(),
        },
    }
}

fn draft(packet: &ArticlePacket) -> ArticleDraftInput {
    let excerpt = &packet.excerpts[0];
    ArticleDraftInput {
        expected_version: packet.metadata.profile_version,
        expected_revision: packet.metadata.revision,
        opening: "DRAFT-PRIVATE-CANARY: conflicting plans make the group miss a booking deadline."
            .into(),
        mechanism: "Write each constraint down before comparing destinations.".into(),
        conclusion: "Fill in the worksheet and record unresolved evidence.".into(),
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
            provider: None,
            model: None,
            tool: Some("synthetic test".into()),
        },
        artifact: ArticleArtifact {
            description: "Decision worksheet".into(),
            content: "Option | Constraint | Evidence | Decision\nA | Budget | pending | blocked"
                .into(),
            use_instructions: "Fill one row per option; resolve missing evidence before booking."
                .into(),
            expected_result: "A recorded choice or an explicit unresolved constraint.".into(),
            verification: ArticleArtifactVerification {
                status: ArticleVerificationStatus::Pass,
                method: "Synthetic operator walkthrough".into(),
                observed_result: "Missing evidence produces blocked decision".into(),
            },
        },
    }
}

#[test]
fn real_store_article_import_evaluation_export_and_revision_survive_restart() {
    let root = tempfile::tempdir().unwrap();
    let principal = owner();
    let store = Store::open(root.path()).unwrap();
    let profile = store
        .create_profile(&principal, "Synthetic Mira".into(), None)
        .unwrap();
    let training = store
        .add_evidence(
            &principal,
            &profile.id,
            &evidence(
                "training",
                "Write each constraint down before comparing plans.",
                EvidenceSplit::Training,
            ),
        )
        .unwrap();
    let heldout = store
        .add_evidence(
            &principal,
            &profile.id,
            &evidence(
                "heldout",
                "HOLDOUT-ONLY-CANARY. Never part of the writing packet.",
                EvidenceSplit::HeldOut,
            ),
        )
        .unwrap();
    let version = store.get_profile(&principal, &profile.id).unwrap().version;
    let packet = store
        .prepare_article(
            &principal,
            &profile.id,
            &prepare(version, vec![training.evidence.id.clone()]),
        )
        .unwrap();
    assert_eq!(packet.excerpts[0].text, training.evidence.input.text);
    assert_eq!(
        packet.excerpts[0].content_sha256,
        training.evidence.content_sha256
    );
    assert!(packet.excerpts[0].context_matched);
    assert!(!packet.coverage.word_gate_met);
    assert_eq!(packet.coverage.register_gate, "unverified");
    let first = store
        .submit_article_draft(
            &principal,
            &profile.id,
            &packet.metadata.id,
            &draft(&packet),
        )
        .unwrap();
    let evaluation = store
        .article_evaluation(&principal, &profile.id, &packet.metadata.id)
        .unwrap();
    assert_eq!(evaluation.held_out[0].evidence_id, heldout.evidence.id);
    assert_eq!(evaluation.human_voice_verdict, "pending");
    assert_eq!(evaluation.status, "incomplete");
    assert_eq!(evaluation.evaluator_independence, "unverified");
    assert!(
        !serde_json::to_string(&evaluation)
            .unwrap()
            .contains("HOLDOUT-ONLY-CANARY")
    );
    assert!(
        !serde_json::to_string(&first)
            .unwrap()
            .contains(&heldout.evidence.id)
    );
    let id = packet.metadata.id.clone();
    drop(store);
    let store = Store::open(root.path()).unwrap();
    let restored = store.article_packet(&principal, &profile.id, &id).unwrap();
    assert_eq!(restored, first);
    let exported = store.export_article(&principal, &profile.id, &id).unwrap();
    assert!(exported.markdown.contains("AI-generated draft imported"));
    assert!(exported.markdown.contains("Decision worksheet"));
    assert_eq!(
        exported.manifest.artifact_verification_basis,
        "operator_reported_not_executed"
    );
    assert!(
        !serde_json::to_string(&exported)
            .unwrap()
            .contains("HOLDOUT-ONLY-CANARY")
    );
    assert!(
        !serde_json::to_string(&exported)
            .unwrap()
            .contains(&heldout.evidence.id)
    );
    let mut revised = draft(&restored);
    revised.conclusion =
        "Revised: record a deliberate decision or leave the booking blocked.".into();
    let second = store
        .submit_article_draft(&principal, &profile.id, &id, &revised)
        .unwrap();
    let second_eval = store
        .article_evaluation(&principal, &profile.id, &id)
        .unwrap();
    assert_eq!(second.metadata.revision, 2);
    assert_ne!(second_eval.draft_sha256, evaluation.draft_sha256);
    assert_eq!(second_eval.draft_sha256, second.draft.unwrap().sha256);
    assert_eq!(second_eval.corpus_sha256, evaluation.corpus_sha256);
    assert_eq!(
        store.submit_article_draft(&principal, &profile.id, &id, &revised),
        Err(Error::Conflict)
    );
}

#[test]
fn selection_respects_original_spans_context_and_heldout_duplicate_hashes() {
    let root = tempfile::tempdir().unwrap();
    let principal = owner();
    let store = Store::open(root.path()).unwrap();
    let profile = store
        .create_profile(&principal, "Synthetic author".into(), None)
        .unwrap();
    let text = "Original: café plans. QUOTED-EXCLUDED AI-EXCLUDED";
    let end = text.find(" QUOTED").unwrap();
    let mut mixed = evidence("mixed", text, EvidenceSplit::Training);
    mixed.authorship = Authorship::Uncertain;
    mixed.context.channel = "direct-message".into();
    mixed.reviewed_spans = vec![
        ReviewedSpan {
            start_byte: 0,
            end_byte: end,
            authorship: Authorship::HumanOriginal,
        },
        ReviewedSpan {
            start_byte: end,
            end_byte: text.len(),
            authorship: Authorship::Quoted,
        },
    ];
    let source = store.add_evidence(&principal, &profile.id, &mixed).unwrap();
    let packet = store
        .prepare_article(
            &principal,
            &profile.id,
            &prepare(
                source.evidence.profile_version,
                vec![source.evidence.id.clone()],
            ),
        )
        .unwrap();
    assert_eq!(packet.excerpts[0].text, &text[..end]);
    assert!(!packet.coverage.target_context_matched);
    assert!(
        packet
            .warnings
            .iter()
            .any(|w| w.contains("No selected source exactly matches"))
    );
    assert!(
        !serde_json::to_string(&packet)
            .unwrap()
            .contains("QUOTED-EXCLUDED")
    );
    let duplicate = store
        .add_evidence(
            &principal,
            &profile.id,
            &evidence("heldout-duplicate", text, EvidenceSplit::HeldOut),
        )
        .unwrap();
    let version = duplicate.evidence.profile_version;
    assert!(matches!(
        store.prepare_article(
            &principal,
            &profile.id,
            &prepare(version, vec![source.evidence.id])
        ),
        Err(Error::Validation(_))
    ));
    assert!(matches!(
        store.prepare_article(
            &principal,
            &profile.id,
            &prepare(version, vec![duplicate.evidence.id])
        ),
        Err(Error::Validation(_))
    ));
    assert_eq!(
        store.article_packet(&principal, &profile.id, &packet.metadata.id),
        Err(Error::Conflict)
    );
}

#[test]
fn corpus_revocation_clears_article_payloads_and_preserves_unrelated_sources() {
    let root = tempfile::tempdir().unwrap();
    let principal = owner();
    let store = Store::open(root.path()).unwrap();
    let profile = store
        .create_profile(&principal, "Synthetic author".into(), None)
        .unwrap();
    let training = store
        .add_evidence(
            &principal,
            &profile.id,
            &evidence(
                "private-original",
                "SOURCE-TO-REVOKE-CANARY original planning text.",
                EvidenceSplit::Training,
            ),
        )
        .unwrap();
    let unrelated = store
        .add_evidence(
            &principal,
            &profile.id,
            &evidence(
                "unrelated-heldout",
                "ACTIVE-HELDOUT-PRESERVED original held-out source.",
                EvidenceSplit::HeldOut,
            ),
        )
        .unwrap();
    let version = store.get_profile(&principal, &profile.id).unwrap().version;
    let packet = store
        .prepare_article(
            &principal,
            &profile.id,
            &prepare(version, vec![training.evidence.id.clone()]),
        )
        .unwrap();
    store
        .submit_article_draft(
            &principal,
            &profile.id,
            &packet.metadata.id,
            &draft(&packet),
        )
        .unwrap();
    store
        .delete_evidence(&principal, &profile.id, &training.evidence.id)
        .unwrap();
    assert_eq!(
        store
            .article_metadata(&principal, &profile.id, &packet.metadata.id)
            .unwrap()
            .status,
        ArticleStatus::Invalidated
    );
    assert_eq!(
        store.export_article(&principal, &profile.id, &packet.metadata.id),
        Err(Error::Conflict)
    );
    assert_eq!(
        store.article_evaluation(&principal, &profile.id, &packet.metadata.id),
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
    drop(store);
    let store = Store::open(root.path()).unwrap();
    assert_eq!(
        store.article_packet(&principal, &profile.id, &packet.metadata.id),
        Err(Error::Conflict)
    );
    let saved = fs::read_to_string(root.path().join("state.json")).unwrap();
    for canary in [
        "SOURCE-TO-REVOKE-CANARY",
        "BRIEF-PRIVATE-CANARY",
        "DRAFT-PRIVATE-CANARY",
    ] {
        assert!(!saved.contains(canary));
    }
    assert!(saved.contains("ACTIVE-HELDOUT-PRESERVED"));
    assert_eq!(
        store.list_evidence(&principal, &profile.id).unwrap()[0].id,
        unrelated.evidence.id
    );
    let snapshot: Value = serde_json::from_str(&saved).unwrap();
    assert!(snapshot["articles"][&packet.metadata.id]["payload"].is_null());
    assert!(!root.path().join(".state.pending").exists());
}

#[test]
fn citation_scope_and_evaluation_permissions_fail_without_partial_writes() {
    let root = tempfile::tempdir().unwrap();
    let principal = owner();
    let store = Store::open(root.path()).unwrap();
    let profile = store
        .create_profile(&principal, "Synthetic author".into(), None)
        .unwrap();
    let other = store
        .create_profile(&principal, "Different author".into(), None)
        .unwrap();
    let source = store
        .add_evidence(
            &principal,
            &profile.id,
            &evidence(
                "training",
                "Original selection evidence.",
                EvidenceSplit::Training,
            ),
        )
        .unwrap();
    let mut denied_eval = evidence(
        "heldout",
        "HELDOUT-NO-EVALUATION-PERMISSION",
        EvidenceSplit::HeldOut,
    );
    denied_eval.permissions.allowed_uses = vec!["voice_analysis".into()];
    store
        .add_evidence(&principal, &profile.id, &denied_eval)
        .unwrap();
    let version = store.get_profile(&principal, &profile.id).unwrap().version;
    let packet = store
        .prepare_article(
            &principal,
            &profile.id,
            &prepare(version, vec![source.evidence.id.clone()]),
        )
        .unwrap();
    let mut input = draft(&packet);
    input.citations[0].claim = "Claim absent from named section".into();
    assert!(matches!(
        store.submit_article_draft(&principal, &profile.id, &packet.metadata.id, &input),
        Err(Error::Validation(_))
    ));
    assert!(
        store
            .article_packet(&principal, &profile.id, &packet.metadata.id)
            .unwrap()
            .draft
            .is_none()
    );
    input = draft(&packet);
    input.citations[0].end_byte -= 1;
    assert!(matches!(
        store.submit_article_draft(&principal, &profile.id, &packet.metadata.id, &input),
        Err(Error::Validation(_))
    ));
    assert_eq!(
        store.article_packet(&principal, &other.id, &packet.metadata.id),
        Err(Error::NotFound)
    );
    let mut foreign = principal.clone();
    foreign.tenant_id = "foreign-tenant".into();
    assert_eq!(
        store.article_metadata(&foreign, &profile.id, &packet.metadata.id),
        Err(Error::NotFound)
    );
    let limited = Principal {
        profile_ids: vec![other.id.clone()],
        ..principal.clone()
    };
    assert_eq!(
        store.article_metadata(&limited, &profile.id, &packet.metadata.id),
        Err(Error::NotFound)
    );
    store
        .submit_article_draft(
            &principal,
            &profile.id,
            &packet.metadata.id,
            &draft(&packet),
        )
        .unwrap();
    let evaluation = store
        .article_evaluation(&principal, &profile.id, &packet.metadata.id)
        .unwrap();
    assert!(evaluation.held_out.is_empty());
    assert!(
        evaluation
            .checks
            .iter()
            .any(|c| c.name == "held_out_coverage" && c.status == "incomplete")
    );
    let metadata =
        serde_json::to_string(&store.list_articles(&principal, &profile.id).unwrap()).unwrap();
    for private in [
        "BRIEF-PRIVATE-CANARY",
        "DRAFT-PRIVATE-CANARY",
        "Original selection evidence",
        "HELDOUT-NO-EVALUATION-PERMISSION",
    ] {
        assert!(!metadata.contains(private));
    }
}
