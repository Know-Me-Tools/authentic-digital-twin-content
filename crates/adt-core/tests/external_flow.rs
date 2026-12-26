use adt_core::*;
use serde_json::json;
use std::fs;

fn owner() -> Principal {
    Principal {
        tenant_id: "synthetic-tenant".into(),
        subject: "synthetic-operator".into(),
        profile_ids: vec!["*".into()],
        can_create_profiles: true,
    }
}

fn binding() -> HostBinding {
    HostBinding {
        binding_id: "synthetic-uar".into(),
        endpoint_id: "synthetic-endpoint".into(),
        owner_id: Some("owner-1".into()),
        workspace_id: Some("workspace-1".into()),
        knowledge_base_id: Some("kb-1".into()),
        team_id: Some("existing-team-1".into()),
        namespace: None,
        database: None,
    }
}

fn evidence() -> EvidenceInput {
    let text = "Original-evidence-canary words. Quoted-private-canary. AI-private-canary.";
    let end = text.find(" Quoted").unwrap();
    EvidenceInput {
        source_id: "fixture-original".into(),
        text: text.into(),
        authorship: Authorship::Uncertain,
        context: EvidenceContext {
            channel: "synthetic".into(),
            audience: "acceptance".into(),
            occurred_at: None,
        },
        permissions: EvidencePermissions {
            consent_confirmed: true,
            allowed_uses: vec![
                "remote_projection".into(),
                "remote_embedding".into(),
                "generation".into(),
                "remote_retention".into(),
            ],
            source_authority: "Synthetic test data".into(),
        },
        split: EvidenceSplit::Training,
        reviewed_spans: vec![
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
        ],
        span_review_confirmed: true,
    }
}

fn request(kind: ExternalKind, evidence_id: &str) -> ExternalRequest {
    ExternalRequest {
        kind,
        evidence_ids: vec![evidence_id.into()],
        expected_version: None,
        instruction: (kind == ExternalKind::UarGenerate)
            .then(|| "Instruction-private-canary".into()),
    }
}

fn spec(key: &str, action: ExternalAction, evidence_id: Option<&str>) -> CommandSpec {
    CommandSpec {
        key: key.into(),
        action,
        evidence_id: evidence_id.map(str::to_owned),
        expected_revision: None,
    }
}

fn document(evidence_id: &str) -> RemoteCorrelation {
    RemoteCorrelation {
        kind: CorrelationKind::Document,
        remote_id: "remote-document-1".into(),
        evidence_id: Some(evidence_id.into()),
        revision: None,
        member_id: None,
        run_id: None,
        accounting_state: None,
    }
}

fn assert_no_canary(value: &serde_json::Value, canaries: &[&str]) {
    match value {
        serde_json::Value::String(text) => {
            for canary in canaries {
                assert!(!text.contains(canary));
            }
        }
        serde_json::Value::Array(values) => {
            let bytes: Option<Vec<u8>> = values
                .iter()
                .map(|value| value.as_u64().and_then(|value| u8::try_from(value).ok()))
                .collect();
            if let Some(bytes) = bytes {
                for canary in canaries {
                    assert!(!String::from_utf8_lossy(&bytes).contains(canary));
                }
            }
            for value in values {
                assert_no_canary(value, canaries);
            }
        }
        serde_json::Value::Object(values) => {
            for value in values.values() {
                assert_no_canary(value, canaries);
            }
        }
        _ => (),
    }
}

#[test]
fn upload_claim_is_durable_uncertain_after_restart_and_never_blindly_reclaimed() {
    let root = tempfile::tempdir().unwrap();
    let principal = owner();
    let store = Store::open(root.path()).unwrap();
    let profile = store
        .create_profile(&principal, "Synthetic profile".into(), None)
        .unwrap();
    let added = store
        .add_evidence(&principal, &profile.id, &evidence())
        .unwrap();
    let operation = store
        .admit_external(
            &principal,
            &profile.id,
            &request(ExternalKind::UarUpload, &added.evidence.id),
            &binding(),
        )
        .unwrap();
    let work = store
        .external_work(&principal, &profile.id, &operation.id)
        .unwrap();
    assert_eq!(work.projections[0].text, "Original-evidence-canary words.");
    assert_ne!(
        work.projections[0].source.source_sha256,
        work.projections[0].source.projected_sha256
    );
    let command_spec = spec(
        "upload-source",
        ExternalAction::Upload,
        Some(&added.evidence.id),
    );
    let command = store
        .prepare_external_command(
            &principal,
            &profile.id,
            &operation.id,
            &command_spec,
            |id| {
                Ok(
                    serde_json::to_vec(&json!({"commandId":id,"text":work.projections[0].text}))
                        .unwrap(),
                )
            },
        )
        .unwrap();
    assert!(matches!(
        store.prepare_external_command(
            &principal,
            &profile.id,
            &operation.id,
            &command_spec,
            |_| Ok(b"different".to_vec())
        ),
        Err(Error::Conflict)
    ));
    let claimed = store
        .claim_external_command(&principal, &profile.id, &operation.id, &command.id)
        .unwrap();
    assert!(String::from_utf8_lossy(&claimed.body).contains("Original-evidence-canary"));
    assert!(matches!(
        store.claim_external_command(&principal, &profile.id, &operation.id, &command.id),
        Err(Error::Conflict)
    ));
    drop(store);
    let store = Store::open(root.path()).unwrap();
    assert_eq!(
        store
            .get_external(&principal, &profile.id, &operation.id)
            .unwrap()
            .status,
        ExternalStatus::Uncertain
    );
    assert!(matches!(
        store.claim_external_command(&principal, &profile.id, &operation.id, &command.id),
        Err(Error::Conflict)
    ));
    assert!(matches!(
        store.prepare_external_command(
            &principal,
            &profile.id,
            &operation.id,
            &spec(
                "renamed-retry",
                ExternalAction::Upload,
                Some(&added.evidence.id)
            ),
            |_| Ok(Vec::new())
        ),
        Err(Error::Conflict)
    ));
    // A verified receipt may establish the remote mapping without replaying the write.
    let completed = store
        .observe_external(
            &principal,
            &profile.id,
            &operation.id,
            &command.id,
            &ExternalObservation {
                binding: binding(),
                status: ObservationStatus::Completed,
                correlations: vec![document(&added.evidence.id)],
                result: None,
            },
        )
        .unwrap();
    assert_eq!(completed.status, ExternalStatus::Completed);
    let public = serde_json::to_string(&completed).unwrap();
    assert!(!public.contains("Original-evidence-canary"));
    assert!(!public.contains("Quoted-private-canary"));
}

#[test]
fn generated_result_requires_mapped_context_and_revocation_scrubs_all_private_bodies() {
    let root = tempfile::tempdir().unwrap();
    let principal = owner();
    let store = Store::open(root.path()).unwrap();
    let profile = store
        .create_profile(&principal, "Synthetic profile".into(), None)
        .unwrap();
    let added = store
        .add_evidence(&principal, &profile.id, &evidence())
        .unwrap();
    let upload = store
        .admit_external(
            &principal,
            &profile.id,
            &request(ExternalKind::UarUpload, &added.evidence.id),
            &binding(),
        )
        .unwrap();
    let upload_command = store
        .prepare_external_command(
            &principal,
            &profile.id,
            &upload.id,
            &spec("upload", ExternalAction::Upload, Some(&added.evidence.id)),
            |_| Ok(b"Original-evidence-canary words.".to_vec()),
        )
        .unwrap();
    store
        .claim_external_command(&principal, &profile.id, &upload.id, &upload_command.id)
        .unwrap();
    store
        .observe_external(
            &principal,
            &profile.id,
            &upload.id,
            &upload_command.id,
            &ExternalObservation {
                binding: binding(),
                status: ObservationStatus::Completed,
                correlations: vec![document(&added.evidence.id)],
                result: None,
            },
        )
        .unwrap();
    let generation = store
        .admit_external(
            &principal,
            &profile.id,
            &request(ExternalKind::UarGenerate, &added.evidence.id),
            &binding(),
        )
        .unwrap();
    let admit_spec = spec("admit-task", ExternalAction::AdmitTask, None);
    assert!(matches!(
        store.prepare_external_command(
            &principal,
            &profile.id,
            &generation.id,
            &admit_spec,
            |_| Ok(Vec::new())
        ),
        Err(Error::Validation(_)) | Err(Error::Conflict)
    ));
    let context = RetrievedContext {
        evidence_id: added.evidence.id.clone(),
        document_id: "remote-document-1".into(),
        text: "Original-evidence-canary words.".into(),
    };
    let mut rogue_context = context.clone();
    rogue_context.document_id = "unmapped-document".into();
    assert!(matches!(
        store.cache_external_context(&principal, &profile.id, &generation.id, vec![rogue_context]),
        Err(Error::Forbidden)
    ));
    let mut quoted_context = context.clone();
    quoted_context.text = "Quoted-private-canary".into();
    assert!(matches!(
        store.cache_external_context(
            &principal,
            &profile.id,
            &generation.id,
            vec![quoted_context]
        ),
        Err(Error::Forbidden)
    ));
    store
        .cache_external_context(&principal, &profile.id, &generation.id, vec![context])
        .unwrap();
    let created_correlations = vec![
        RemoteCorrelation {
            kind: CorrelationKind::Team,
            remote_id: "existing-team-1".into(),
            evidence_id: None,
            revision: Some(2),
            member_id: None,
            run_id: None,
            accounting_state: None,
        },
        RemoteCorrelation {
            kind: CorrelationKind::Task,
            remote_id: "task-1".into(),
            evidence_id: None,
            revision: Some(1),
            member_id: None,
            run_id: None,
            accounting_state: None,
        },
    ];
    let create = store
        .prepare_external_command(
            &principal,
            &profile.id,
            &generation.id,
            &spec("create-task", ExternalAction::CreateTask, None),
            |id| {
                Ok(serde_json::to_vec(
                    &json!({"commandId":id,"instruction":"Instruction-private-canary"}),
                )
                .unwrap())
            },
        )
        .unwrap();
    store
        .claim_external_command(&principal, &profile.id, &generation.id, &create.id)
        .unwrap();
    store
        .observe_external(
            &principal,
            &profile.id,
            &generation.id,
            &create.id,
            &ExternalObservation {
                binding: binding(),
                status: ObservationStatus::Pending,
                correlations: created_correlations,
                result: None,
            },
        )
        .unwrap();
    let command = store.prepare_external_command(&principal, &profile.id, &generation.id, &admit_spec, |id| Ok(serde_json::to_vec(&json!({"commandId":id,"instruction":"Instruction-private-canary","context":"Original-evidence-canary words."})).unwrap())).unwrap();
    store
        .claim_external_command(&principal, &profile.id, &generation.id, &command.id)
        .unwrap();
    let correlations = vec![
        RemoteCorrelation {
            kind: CorrelationKind::Team,
            remote_id: "existing-team-1".into(),
            evidence_id: None,
            revision: Some(2),
            member_id: None,
            run_id: None,
            accounting_state: None,
        },
        RemoteCorrelation {
            kind: CorrelationKind::Task,
            remote_id: "task-1".into(),
            evidence_id: None,
            revision: Some(1),
            member_id: None,
            run_id: None,
            accounting_state: None,
        },
        RemoteCorrelation {
            kind: CorrelationKind::Attempt,
            remote_id: "attempt-1".into(),
            evidence_id: None,
            revision: None,
            member_id: Some("member-1".into()),
            run_id: Some("run-1".into()),
            accounting_state: Some("reserved-unknown".into()),
        },
    ];
    let mut wrong_binding = binding();
    wrong_binding.owner_id = Some("other-owner".into());
    assert!(matches!(
        store.observe_external(
            &principal,
            &profile.id,
            &generation.id,
            &command.id,
            &ExternalObservation {
                binding: wrong_binding,
                status: ObservationStatus::Completed,
                correlations: correlations.clone(),
                result: Some(GeneratedOutput {
                    text: "Generated-private-canary".into(),
                    provider: None,
                    model: None
                })
            }
        ),
        Err(Error::Forbidden)
    ));
    let completed = store
        .observe_external(
            &principal,
            &profile.id,
            &generation.id,
            &command.id,
            &ExternalObservation {
                binding: binding(),
                status: ObservationStatus::Completed,
                correlations: correlations.clone(),
                result: Some(GeneratedOutput {
                    text: "Generated-private-canary".into(),
                    provider: None,
                    model: None,
                }),
            },
        )
        .unwrap();
    assert_eq!(completed.status, ExternalStatus::Completed);
    assert!(completed.remote_history_retained);
    assert_eq!(
        completed
            .correlations
            .iter()
            .find(|correlation| correlation.kind == CorrelationKind::Attempt)
            .unwrap()
            .accounting_state
            .as_deref(),
        Some("reserved-unknown")
    );
    for change_member in [true, false] {
        let mut wrong_identity = correlations[2].clone();
        if change_member {
            wrong_identity.member_id = Some("other-member".into());
        } else {
            wrong_identity.run_id = Some("other-run".into());
        }
        assert!(matches!(
            store.observe_external(
                &principal,
                &profile.id,
                &generation.id,
                &command.id,
                &ExternalObservation {
                    binding: binding(),
                    status: ObservationStatus::Completed,
                    correlations: vec![wrong_identity],
                    result: None
                }
            ),
            Err(Error::Conflict)
        ));
    }
    let result = store
        .external_result(&principal, &profile.id, &generation.id)
        .unwrap();
    assert_eq!(result.authorship, Authorship::AiGenerated);
    assert_eq!(result.text, "Generated-private-canary");
    assert!(result.provider.is_none());
    store
        .delete_evidence(&principal, &profile.id, &added.evidence.id)
        .unwrap();
    assert!(matches!(
        store.external_work(&principal, &profile.id, &generation.id),
        Err(Error::Conflict)
    ));
    assert!(matches!(
        store.external_result(&principal, &profile.id, &generation.id),
        Err(Error::Conflict)
    ));
    assert!(matches!(
        store.claim_external_command(&principal, &profile.id, &generation.id, &command.id),
        Err(Error::Conflict)
    ));
    let after = store
        .get_external(&principal, &profile.id, &generation.id)
        .unwrap();
    assert_eq!(after.status, ExternalStatus::Invalidated);
    assert_eq!(after.correlations, correlations);
    assert!(after.result_sha256.is_some());
    // Metadata-only cleanup remains authorized after source consent was withdrawn.
    let cancel_spec = CommandSpec {
        key: "cancel".into(),
        action: ExternalAction::Cancel,
        evidence_id: None,
        expected_revision: Some(2),
    };
    assert!(matches!(
        store.prepare_external_command(
            &principal,
            &profile.id,
            &generation.id,
            &cancel_spec,
            |_| Ok(br#"{"reason":"Instruction-private-canary"}"#.to_vec())
        ),
        Err(Error::Validation(_))
    ));
    let cancel = store.prepare_external_command(&principal, &profile.id, &generation.id, &cancel_spec, |id| Ok(serde_json::to_vec(&json!({"commandId":id,"expectedTeamRevision":2,"reason":"Evidence authorization revoked"})).unwrap())).unwrap();
    store
        .claim_external_command(&principal, &profile.id, &generation.id, &cancel.id)
        .unwrap();
    let cleaned = store
        .observe_external(
            &principal,
            &profile.id,
            &generation.id,
            &cancel.id,
            &ExternalObservation {
                binding: binding(),
                status: ObservationStatus::Cancelled,
                correlations: vec![correlations[1].clone()],
                result: None,
            },
        )
        .unwrap();
    assert!(cleaned.cleanup_confirmed);
    assert!(cleaned.remote_history_retained);
    drop(store);
    let store = Store::open(root.path()).unwrap();
    assert!(matches!(
        store.external_result(&principal, &profile.id, &generation.id),
        Err(Error::Conflict)
    ));
    for entry in fs::read_dir(root.path()).unwrap() {
        let bytes = fs::read(entry.unwrap().path()).unwrap();
        let text = String::from_utf8_lossy(&bytes);
        for canary in [
            "Original-evidence-canary",
            "Quoted-private-canary",
            "AI-private-canary",
            "Instruction-private-canary",
            "Generated-private-canary",
        ] {
            assert!(!text.contains(canary));
        }
        if let Ok(value) = serde_json::from_slice(&bytes) {
            assert_no_canary(
                &value,
                &[
                    "Original-evidence-canary",
                    "Quoted-private-canary",
                    "AI-private-canary",
                    "Instruction-private-canary",
                    "Generated-private-canary",
                ],
            );
        }
    }
}

#[test]
fn held_out_permissions_cross_profile_bindings_and_late_receipts_are_fenced() {
    let root = tempfile::tempdir().unwrap();
    let principal = owner();
    let store = Store::open(root.path()).unwrap();
    let profile = store
        .create_profile(&principal, "First synthetic profile".into(), None)
        .unwrap();
    let other = store
        .create_profile(&principal, "Second synthetic profile".into(), None)
        .unwrap();
    let added = store
        .add_evidence(&principal, &profile.id, &evidence())
        .unwrap();
    let other_evidence = store
        .add_evidence(&principal, &other.id, &evidence())
        .unwrap();
    let operation = store
        .admit_external(
            &principal,
            &profile.id,
            &request(ExternalKind::UarUpload, &added.evidence.id),
            &binding(),
        )
        .unwrap();
    assert!(matches!(
        store.get_external(&principal, &other.id, &operation.id),
        Err(Error::NotFound)
    ));
    assert!(matches!(
        store.admit_external(
            &principal,
            &other.id,
            &request(ExternalKind::UarUpload, &other_evidence.evidence.id),
            &binding()
        ),
        Err(Error::Forbidden)
    ));
    let command = store
        .prepare_external_command(
            &principal,
            &profile.id,
            &operation.id,
            &spec("upload", ExternalAction::Upload, Some(&added.evidence.id)),
            |_| Ok(b"Original-evidence-canary".to_vec()),
        )
        .unwrap();
    store
        .claim_external_command(&principal, &profile.id, &operation.id, &command.id)
        .unwrap();
    store
        .delete_evidence(&principal, &profile.id, &added.evidence.id)
        .unwrap();
    let late = store
        .observe_external(
            &principal,
            &profile.id,
            &operation.id,
            &command.id,
            &ExternalObservation {
                binding: binding(),
                status: ObservationStatus::Completed,
                correlations: vec![document(&added.evidence.id)],
                result: None,
            },
        )
        .unwrap();
    assert_eq!(late.status, ExternalStatus::Invalidated);
    assert!(late.cleanup_requested);
    assert_eq!(late.correlations.len(), 1);
    assert!(matches!(
        store.external_work(&principal, &profile.id, &operation.id),
        Err(Error::Conflict)
    ));

    let mut reserved = evidence();
    reserved.source_id = "held-out-copy".into();
    reserved.split = EvidenceSplit::HeldOut;
    store
        .add_evidence(&principal, &other.id, &reserved)
        .unwrap();
    let mut independent_binding = binding();
    independent_binding.binding_id = "other-binding".into();
    independent_binding.knowledge_base_id = Some("other-kb".into());
    independent_binding.team_id = Some("other-team".into());
    assert!(matches!(
        store.admit_external(
            &principal,
            &other.id,
            &request(ExternalKind::UarUpload, &other_evidence.evidence.id),
            &independent_binding
        ),
        Err(Error::Forbidden)
    ));
    let third = store
        .create_profile(&principal, "Missing consent profile".into(), None)
        .unwrap();
    let mut missing_embedding = evidence();
    missing_embedding
        .permissions
        .allowed_uses
        .retain(|permission| permission != "remote_embedding");
    let missing = store
        .add_evidence(&principal, &third.id, &missing_embedding)
        .unwrap();
    assert!(matches!(
        store.admit_external(
            &principal,
            &third.id,
            &request(ExternalKind::UarUpload, &missing.evidence.id),
            &independent_binding
        ),
        Err(Error::Forbidden)
    ));
    assert!(
        store
            .list_external(&principal, &third.id)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn cleanup_waits_for_unresolved_uploads_and_late_mappings_and_remains_idempotent() {
    let root = tempfile::tempdir().unwrap();
    let principal = owner();
    let store = Store::open(root.path()).unwrap();
    let profile = store
        .create_profile(&principal, "Delayed receipt fixture".into(), None)
        .unwrap();
    let first = store
        .add_evidence(&principal, &profile.id, &evidence())
        .unwrap();
    let mut second_input = evidence();
    second_input.source_id = "second-source".into();
    second_input.text = second_input.text.replace("Original", "Distinct");
    let second = store
        .add_evidence(&principal, &profile.id, &second_input)
        .unwrap();
    let operation = store
        .admit_external(
            &principal,
            &profile.id,
            &ExternalRequest {
                kind: ExternalKind::UarUpload,
                evidence_ids: vec![first.evidence.id.clone(), second.evidence.id.clone()],
                expected_version: None,
                instruction: None,
            },
            &binding(),
        )
        .unwrap();
    let first_command = store
        .prepare_external_command(
            &principal,
            &profile.id,
            &operation.id,
            &spec("upload-a", ExternalAction::Upload, Some(&first.evidence.id)),
            |_| Ok(b"synthetic-a".to_vec()),
        )
        .unwrap();
    let second_command = store
        .prepare_external_command(
            &principal,
            &profile.id,
            &operation.id,
            &spec(
                "upload-b",
                ExternalAction::Upload,
                Some(&second.evidence.id),
            ),
            |_| Ok(b"synthetic-b".to_vec()),
        )
        .unwrap();
    store
        .claim_external_command(&principal, &profile.id, &operation.id, &first_command.id)
        .unwrap();
    let first_mapping = document(&first.evidence.id);
    store
        .observe_external(
            &principal,
            &profile.id,
            &operation.id,
            &first_command.id,
            &ExternalObservation {
                binding: binding(),
                status: ObservationStatus::Pending,
                correlations: vec![first_mapping.clone()],
                result: None,
            },
        )
        .unwrap();
    store
        .claim_external_command(&principal, &profile.id, &operation.id, &second_command.id)
        .unwrap();
    store
        .request_external_cleanup(&principal, &profile.id, &operation.id)
        .unwrap();
    let delete_a = store
        .prepare_external_command(
            &principal,
            &profile.id,
            &operation.id,
            &spec("delete-a", ExternalAction::Delete, Some(&first.evidence.id)),
            |_| Ok(Vec::new()),
        )
        .unwrap();
    store
        .claim_external_command(&principal, &profile.id, &operation.id, &delete_a.id)
        .unwrap();
    let partly_cleaned = store
        .observe_external(
            &principal,
            &profile.id,
            &operation.id,
            &delete_a.id,
            &ExternalObservation {
                binding: binding(),
                status: ObservationStatus::Deleted,
                correlations: vec![first_mapping],
                result: None,
            },
        )
        .unwrap();
    assert_eq!(partly_cleaned.cleanup_receipts.len(), 1);
    assert!(!partly_cleaned.cleanup_confirmed);
    assert!(
        !store
            .request_external_cleanup(&principal, &profile.id, &operation.id)
            .unwrap()
            .cleanup_confirmed
    );
    drop(store);
    let store = Store::open(root.path()).unwrap();
    assert!(
        !store
            .get_external(&principal, &profile.id, &operation.id)
            .unwrap()
            .cleanup_confirmed
    );
    // Even an acknowledged write without a cleanup identity cannot establish erasure.
    let acknowledged_unmapped = store
        .observe_external(
            &principal,
            &profile.id,
            &operation.id,
            &second_command.id,
            &ExternalObservation {
                binding: binding(),
                status: ObservationStatus::Pending,
                correlations: Vec::new(),
                result: None,
            },
        )
        .unwrap();
    assert!(!acknowledged_unmapped.cleanup_confirmed);
    let mut second_mapping = document(&second.evidence.id);
    second_mapping.remote_id = "remote-document-2".into();
    let late_mapping = store
        .observe_external(
            &principal,
            &profile.id,
            &operation.id,
            &second_command.id,
            &ExternalObservation {
                binding: binding(),
                status: ObservationStatus::Pending,
                correlations: vec![second_mapping.clone()],
                result: None,
            },
        )
        .unwrap();
    assert_eq!(late_mapping.correlations.len(), 2);
    assert!(!late_mapping.cleanup_confirmed);
    let delete_b = store
        .prepare_external_command(
            &principal,
            &profile.id,
            &operation.id,
            &spec(
                "delete-b",
                ExternalAction::Delete,
                Some(&second.evidence.id),
            ),
            |_| Ok(Vec::new()),
        )
        .unwrap();
    store
        .claim_external_command(&principal, &profile.id, &operation.id, &delete_b.id)
        .unwrap();
    let cleaned = store
        .observe_external(
            &principal,
            &profile.id,
            &operation.id,
            &delete_b.id,
            &ExternalObservation {
                binding: binding(),
                status: ObservationStatus::Deleted,
                correlations: vec![second_mapping],
                result: None,
            },
        )
        .unwrap();
    assert!(cleaned.cleanup_confirmed);
    assert!(
        store
            .request_external_cleanup(&principal, &profile.id, &operation.id)
            .unwrap()
            .cleanup_confirmed
    );
    drop(store);
    let store = Store::open(root.path()).unwrap();
    assert!(
        store
            .get_external(&principal, &profile.id, &operation.id)
            .unwrap()
            .cleanup_confirmed
    );
    assert!(
        store
            .request_external_cleanup(&principal, &profile.id, &operation.id)
            .unwrap()
            .cleanup_confirmed
    );
}

#[test]
fn edgequake_workspace_is_isolated_per_profile_and_needs_retention_permission() {
    let root = tempfile::tempdir().unwrap();
    let principal = owner();
    let store = Store::open(root.path()).unwrap();
    let workspace = |binding_id: &str| HostBinding {
        binding_id: binding_id.into(),
        endpoint_id: "synthetic-edgequake".into(),
        owner_id: None,
        workspace_id: Some("shared-workspace".into()),
        knowledge_base_id: None,
        team_id: None,
        namespace: None,
        database: None,
    };
    let admit = |name: &str, input: &EvidenceInput, binding: &HostBinding| {
        let profile = store.create_profile(&principal, name.into(), None).unwrap();
        let added = store.add_evidence(&principal, &profile.id, input).unwrap();
        store.admit_external(
            &principal,
            &profile.id,
            &request(ExternalKind::EdgequakeUpload, &added.evidence.id),
            binding,
        )
    };
    admit("First profile", &evidence(), &workspace("first")).unwrap();
    assert!(matches!(
        admit("Second profile", &evidence(), &workspace("second")),
        Err(Error::Forbidden)
    ));
    let mut no_retention = evidence();
    no_retention
        .permissions
        .allowed_uses
        .retain(|value| value != "remote_retention");
    let mut own = workspace("third");
    own.workspace_id = Some("third-workspace".into());
    assert!(matches!(
        admit("Third profile", &no_retention, &own),
        Err(Error::Forbidden)
    ));
    // The same reviewed text in two records is sent once.
    own.workspace_id = Some("fifth-workspace".into());
    let profile = store
        .create_profile(&principal, "Fifth profile".into(), None)
        .unwrap();
    let mut variant = evidence();
    variant.source_id = "fixture-variant".into();
    variant.text = variant
        .text
        .replace("AI-private-canary.", "AI-changed-canary.");
    let ids: Vec<String> = [evidence(), variant]
        .iter()
        .map(|input| {
            store
                .add_evidence(&principal, &profile.id, input)
                .unwrap()
                .evidence
                .id
        })
        .collect();
    let mut both = request(ExternalKind::EdgequakeUpload, &ids[0]);
    both.evidence_ids = ids;
    let first = store
        .admit_external(&principal, &profile.id, &both, &own)
        .unwrap();
    assert_eq!(first.sources.len(), 1);
    // A second operation admitted earlier must not replace the first one's document.
    let second = store
        .admit_external(&principal, &profile.id, &both, &own)
        .unwrap();
    let source = first.sources[0].evidence_id.as_str();
    let prepare = |operation: &str| {
        store.prepare_external_command(
            &principal,
            &profile.id,
            operation,
            &spec("upload", ExternalAction::Upload, Some(source)),
            |_| Ok(b"synthetic".to_vec()),
        )
    };
    let command = prepare(&first.id).unwrap();
    store
        .claim_external_command(&principal, &profile.id, &first.id, &command.id)
        .unwrap();
    let late = prepare(&second.id).unwrap();
    let claim_late = || store.claim_external_command(&principal, &profile.id, &second.id, &late.id);
    assert!(matches!(claim_late(), Err(Error::Conflict)));
    assert!(matches!(
        store.admit_external(&principal, &profile.id, &both, &own),
        Err(Error::Conflict)
    ));
    // The first upload's outcome is unknown. Only the operator can release the text, only
    // after cleanup, and the record never turns that statement into a confirmed deletion.
    let state_absent = || store.confirm_external_absent(&principal, &profile.id, &first.id);
    assert!(matches!(state_absent(), Err(Error::Conflict)));
    store
        .request_external_cleanup(&principal, &profile.id, &first.id)
        .unwrap();
    let stated = state_absent().unwrap();
    assert!(stated.operator_confirmed_absent_at.is_some());
    assert!(!stated.cleanup_confirmed);
    // A request that ends after the statement may still have stored the text.
    let lost = store
        .observe_external(
            &principal,
            &profile.id,
            &first.id,
            &command.id,
            &ExternalObservation {
                binding: own.clone(),
                status: ObservationStatus::Uncertain,
                correlations: vec![],
                result: None,
            },
        )
        .unwrap();
    assert!(lost.operator_confirmed_absent_at.is_none());
    state_absent().unwrap();
    // A late receipt for the first upload disproves the statement and blocks again.
    let arrived = store
        .observe_external(
            &principal,
            &profile.id,
            &first.id,
            &command.id,
            &ExternalObservation {
                binding: own.clone(),
                status: ObservationStatus::Pending,
                correlations: vec![document(source)],
                result: None,
            },
        )
        .unwrap();
    assert!(arrived.operator_confirmed_absent_at.is_none());
    assert!(matches!(claim_late(), Err(Error::Conflict)));
    state_absent().unwrap();
    assert!(claim_late().is_ok());
    own.workspace_id = None;
    assert!(matches!(
        admit("Fourth profile", &evidence(), &own),
        Err(Error::Validation(_))
    ));
}
