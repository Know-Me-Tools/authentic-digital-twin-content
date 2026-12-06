use adt_core::*;
use std::fs;

fn principal(tenant: &str) -> Principal {
    Principal {
        tenant_id: tenant.into(),
        subject: format!("operator-{tenant}"),
        profile_ids: vec!["*".into()],
        can_create_profiles: true,
    }
}

fn input(source: &str, text: &str) -> EvidenceInput {
    EvidenceInput {
        source_id: source.into(),
        text: text.into(),
        authorship: Authorship::HumanOriginal,
        context: EvidenceContext {
            channel: "synthetic-test".into(),
            audience: "test reviewers".into(),
            occurred_at: None,
        },
        permissions: EvidencePermissions {
            consent_confirmed: true,
            allowed_uses: vec!["voice_analysis".into()],
            source_authority: "Synthetic fixture created for this test".into(),
        },
        split: EvidenceSplit::Training,
        reviewed_spans: vec![ReviewedSpan {
            start_byte: 0,
            end_byte: text.len(),
            authorship: Authorship::HumanOriginal,
        }],
        span_review_confirmed: true,
    }
}

#[test]
fn public_store_flow_preserves_scope_provenance_dedupe_restart_and_erasure() {
    let root = tempfile::tempdir().unwrap();
    let owner = principal("tenant-one");
    let other = principal("tenant-two");
    let store =
        Store::open_with_projections(root.path(), vec!["uar".into(), "surreal-memory".into()])
            .unwrap();
    assert!(matches!(Store::open(root.path()), Err(Error::Locked)));
    let first = store
        .create_profile(&owner, "Synthetic Ada".into(), None)
        .unwrap();
    let second = store
        .create_profile(&owner, "Synthetic Bo".into(), None)
        .unwrap();
    let outsider = store
        .create_profile(&other, "Synthetic Cora".into(), None)
        .unwrap();
    assert_eq!(store.list_profiles(&owner).unwrap().len(), 2);
    assert!(matches!(
        store.get_profile(&owner, &outsider.id),
        Err(Error::NotFound)
    ));
    let restricted = Principal {
        profile_ids: vec![second.id.clone()],
        can_create_profiles: false,
        ..owner.clone()
    };
    assert!(matches!(
        store.get_profile(&restricted, &first.id),
        Err(Error::NotFound)
    ));
    assert!(matches!(
        store.create_profile(&restricted, "Denied".into(), None),
        Err(Error::Forbidden)
    ));

    let marker = "Synthetic unique original text café\r\nRetain these exact bytes.";
    let evidence_input = input("fixture:one", marker);
    let added = store
        .add_evidence(&owner, &first.id, &evidence_input)
        .unwrap();
    assert!(!added.reused);
    assert_eq!(added.evidence.input.text.as_bytes(), marker.as_bytes());
    assert_eq!(
        added
            .evidence
            .span_review
            .as_ref()
            .unwrap()
            .reviewer_subject,
        owner.subject
    );
    assert_eq!(
        added.evidence.content_sha256,
        added.evidence.span_review.as_ref().unwrap().content_sha256
    );
    let repeated = store
        .add_evidence(&owner, &first.id, &evidence_input)
        .unwrap();
    assert!(repeated.reused);
    assert_eq!(repeated.evidence.id, added.evidence.id);
    assert_eq!(store.get_profile(&owner, &first.id).unwrap().version, 1);
    let mut changed_labels = evidence_input.clone();
    changed_labels.split = EvidenceSplit::HeldOut;
    assert!(matches!(
        store.add_evidence(&owner, &first.id, &changed_labels),
        Err(Error::Conflict)
    ));
    assert!(matches!(
        store.delete_evidence(&owner, &second.id, &added.evidence.id),
        Err(Error::NotFound)
    ));
    assert!(matches!(
        store.list_evidence(&other, &first.id),
        Err(Error::NotFound)
    ));

    let queued = store.enqueue_rebuild(&owner, &first.id, Some(1)).unwrap();
    assert_eq!(
        store
            .enqueue_rebuild(&owner, &first.id, Some(1))
            .unwrap()
            .id,
        queued.id
    );
    drop(store);
    let store =
        Store::open_with_projections(root.path(), vec!["uar".into(), "surreal-memory".into()])
            .unwrap();
    assert_eq!(
        store.list_evidence(&owner, &first.id).unwrap()[0]
            .input
            .text,
        marker
    );
    assert_eq!(
        store.get_job(&owner, &first.id, &queued.id).unwrap().status,
        JobStatus::Queued
    );
    let complete = store.run_rebuild(&owner, &first.id, &queued.id).unwrap();
    assert_eq!(complete.status, JobStatus::Completed);
    assert_eq!(
        complete.inventory.as_ref().unwrap().eligible_original_words,
        marker.split_whitespace().count()
    );
    assert!(!complete.inventory.as_ref().unwrap().semantic_graph);
    assert!(!complete.inventory.as_ref().unwrap().voice_accepted);
    assert!(matches!(
        store.get_job(&other, &first.id, &queued.id),
        Err(Error::NotFound)
    ));
    let events = store.job_events(&owner, &first.id, &queued.id, 1).unwrap();
    assert_eq!(events.events.len(), 2);
    assert_eq!(events.next_sequence, 3);

    let receipt = store
        .delete_evidence(&owner, &first.id, &added.evidence.id)
        .unwrap();
    assert!(receipt.local_payload_removed);
    assert_eq!(receipt.profile_version, 2);
    assert!(
        receipt
            .projection_cleanup
            .iter()
            .all(|p| p.status == "pending_not_dispatched")
    );
    assert!(
        store
            .delete_evidence(&owner, &first.id, &added.evidence.id)
            .unwrap()
            .already_revoked
    );
    assert!(store.list_evidence(&owner, &first.id).unwrap().is_empty());
    let invalid = store.get_job(&owner, &first.id, &queued.id).unwrap();
    assert_eq!(invalid.status, JobStatus::Invalidated);
    assert!(invalid.inventory.is_none());
    drop(store);
    let store = Store::open(root.path()).unwrap();
    assert!(store.list_evidence(&owner, &first.id).unwrap().is_empty());
    assert!(
        store
            .delete_evidence(&owner, &first.id, &added.evidence.id)
            .unwrap()
            .already_revoked
    );
    for entry in fs::read_dir(root.path()).unwrap() {
        let bytes = fs::read(entry.unwrap().path()).unwrap();
        assert!(!String::from_utf8_lossy(&bytes).contains("Synthetic unique original text"));
    }
}

#[test]
fn reviewed_mixed_spans_exclude_quotes_ai_unreviewed_and_held_out() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open(root.path()).unwrap();
    let owner = principal("tenant");
    let profile = store
        .create_profile(&owner, "Synthetic author".into(), None)
        .unwrap();
    let text = "My café words. Quoted words. Machine words.";
    let quote = text.find("Quoted").unwrap();
    let ai = text.find("Machine").unwrap();
    let mut mixed = input("mixed", text);
    mixed.authorship = Authorship::Uncertain;
    mixed.reviewed_spans = vec![
        ReviewedSpan {
            start_byte: 0,
            end_byte: quote,
            authorship: Authorship::HumanOriginal,
        },
        ReviewedSpan {
            start_byte: quote,
            end_byte: ai,
            authorship: Authorship::Quoted,
        },
        ReviewedSpan {
            start_byte: ai,
            end_byte: text.len(),
            authorship: Authorship::AiGenerated,
        },
    ];
    store.add_evidence(&owner, &profile.id, &mixed).unwrap();
    let mut duplicate_export = mixed.clone();
    duplicate_export.source_id = "same-bytes-another-export".into();
    let duplicate = store
        .add_evidence(&owner, &profile.id, &duplicate_export)
        .unwrap();
    assert!(!duplicate.reused);
    let mut held_out = input("held-out", "Held out original words.");
    held_out.split = EvidenceSplit::HeldOut;
    store.add_evidence(&owner, &profile.id, &held_out).unwrap();
    let mut unreviewed = input("unreviewed", "Unreviewed original words.");
    unreviewed.reviewed_spans.clear();
    unreviewed.span_review_confirmed = false;
    store
        .add_evidence(&owner, &profile.id, &unreviewed)
        .unwrap();
    let job = store.enqueue_rebuild(&owner, &profile.id, None).unwrap();
    let result = store.run_rebuild(&owner, &profile.id, &job.id).unwrap();
    let inventory = result.inventory.unwrap();
    assert_eq!(inventory.eligible_original_words, 3);
    let duplicate_items: Vec<_> = inventory
        .evidence
        .iter()
        .filter(|item| item.content_sha256 == duplicate.evidence.content_sha256)
        .collect();
    assert_eq!(duplicate_items.len(), 2);
    assert_eq!(duplicate_items[0].eligible_original_words, 3);
    assert_eq!(duplicate_items[1].eligible_original_words, 0);
    assert_eq!(store.list_evidence(&owner, &profile.id).unwrap().len(), 4);

    let previous = store.get_profile(&owner, &profile.id).unwrap().version;
    let mut invalid = input("bad-range", "café");
    invalid.reviewed_spans[0].end_byte = 4;
    assert!(matches!(
        store.add_evidence(&owner, &profile.id, &invalid),
        Err(Error::Validation(_))
    ));
    invalid.reviewed_spans[0].end_byte = 5;
    invalid.span_review_confirmed = false;
    assert!(matches!(
        store.add_evidence(&owner, &profile.id, &invalid),
        Err(Error::Validation(_))
    ));
    invalid.span_review_confirmed = true;
    invalid.permissions.consent_confirmed = false;
    assert!(matches!(
        store.add_evidence(&owner, &profile.id, &invalid),
        Err(Error::Validation(_))
    ));
    assert_eq!(
        store.get_profile(&owner, &profile.id).unwrap().version,
        previous
    );
}

#[test]
fn stale_work_cannot_publish_after_revocation_and_source_revisions_are_distinct() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open(root.path()).unwrap();
    let owner = principal("tenant");
    let profile = store
        .create_profile(&owner, "Synthetic".into(), None)
        .unwrap();
    let first = store
        .add_evidence(
            &owner,
            &profile.id,
            &input("same-source", "Original revision."),
        )
        .unwrap();
    let revised = store
        .add_evidence(
            &owner,
            &profile.id,
            &input("same-source", "Second revision."),
        )
        .unwrap();
    assert_ne!(first.evidence.id, revised.evidence.id);
    let job = store.enqueue_rebuild(&owner, &profile.id, Some(2)).unwrap();
    store
        .delete_evidence(&owner, &profile.id, &first.evidence.id)
        .unwrap();
    let stale = store.run_rebuild(&owner, &profile.id, &job.id).unwrap();
    assert_eq!(stale.status, JobStatus::Invalidated);
    assert!(stale.inventory.is_none());
    assert!(matches!(
        store.enqueue_rebuild(&owner, &profile.id, Some(2)),
        Err(Error::Conflict)
    ));
    assert_eq!(store.list_evidence(&owner, &profile.id).unwrap().len(), 1);
}

#[test]
fn capacity_rejection_keeps_existing_tenants_readable_and_deletable() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open(root.path()).unwrap();
    let owner = principal("capacity-tenant");
    let other = principal("unaffected-tenant");
    let profile = store
        .create_profile(&owner, "Capacity fixture".into(), None)
        .unwrap();
    let other_profile = store
        .create_profile(&other, "Other tenant".into(), None)
        .unwrap();
    // JSON expands each NUL to six bytes; cross the real 64 MiB snapshot boundary
    // using valid 1 MiB sources, without lowering a production limit for this test.
    let text = "\0".repeat(MAX_EVIDENCE_BYTES);
    let mut evidence_ids = Vec::new();
    let mut rejected = false;
    for index in 0..12 {
        let source = input(&format!("capacity-source-{index}"), &text);
        match store.add_evidence(&owner, &profile.id, &source) {
            Ok(added) => evidence_ids.push(added.evidence.id),
            Err(Error::Validation("Local store capacity reached")) => {
                rejected = true;
                break;
            }
            Err(error) => panic!("Unexpected capacity fixture failure: {error}"),
        }
    }
    assert!(rejected);
    assert!(!evidence_ids.is_empty());
    let size_before_delete = fs::metadata(root.path().join("state.json")).unwrap().len();
    assert_eq!(
        store.get_profile(&owner, &profile.id).unwrap().version,
        evidence_ids.len() as u64
    );
    assert_eq!(
        store.list_evidence(&owner, &profile.id).unwrap().len(),
        evidence_ids.len()
    );
    assert_eq!(
        store
            .get_profile(&other, &other_profile.id)
            .unwrap()
            .version,
        0
    );
    assert!(!root.path().join(".state.pending").exists());
    store
        .delete_evidence(&owner, &profile.id, &evidence_ids[0])
        .unwrap();
    assert!(fs::metadata(root.path().join("state.json")).unwrap().len() < size_before_delete);
    let surviving = store
        .add_evidence(
            &other,
            &other_profile.id,
            &input("after-capacity", "Existing tenants remain usable."),
        )
        .unwrap();
    drop(store);
    let store = Store::open(root.path()).unwrap();
    assert_eq!(
        store.list_evidence(&owner, &profile.id).unwrap().len(),
        evidence_ids.len() - 1
    );
    assert_eq!(
        store.list_evidence(&other, &other_profile.id).unwrap()[0].id,
        surviving.evidence.id
    );
}

#[test]
fn claimed_work_is_blocked_after_restart_and_stale_workers_cannot_publish() {
    let root = tempfile::tempdir().unwrap();
    let owner = principal("worker-tenant");
    let store = Store::open(root.path()).unwrap();
    let profile = store
        .create_profile(&owner, "Worker fixture".into(), None)
        .unwrap();
    let added = store
        .add_evidence(
            &owner,
            &profile.id,
            &input("worker-input", "Original source words."),
        )
        .unwrap();
    let job = store.enqueue_rebuild(&owner, &profile.id, None).unwrap();
    let interrupted = store
        .start_rebuild(&owner, &profile.id, &job.id)
        .unwrap()
        .unwrap();
    assert_eq!(
        store.get_job(&owner, &profile.id, &job.id).unwrap().status,
        JobStatus::Running
    );
    assert!(
        store
            .start_rebuild(&owner, &profile.id, &job.id)
            .unwrap()
            .is_none()
    );
    drop(store);
    let store = Store::open(root.path()).unwrap();
    let recovered = store.get_job(&owner, &profile.id, &job.id).unwrap();
    assert_eq!(recovered.status, JobStatus::Blocked);
    assert!(recovered.inventory.is_none());
    assert_eq!(
        store.complete_rebuild(&owner, interrupted).unwrap().status,
        JobStatus::Blocked
    );
    let events = store.job_events(&owner, &profile.id, &job.id, 0).unwrap();
    assert_eq!(
        events
            .events
            .iter()
            .map(|event| event.status)
            .collect::<Vec<_>>(),
        vec![JobStatus::Queued, JobStatus::Running, JobStatus::Blocked]
    );

    let replacement = store.enqueue_rebuild(&owner, &profile.id, None).unwrap();
    let stale_work = store
        .start_rebuild(&owner, &profile.id, &replacement.id)
        .unwrap()
        .unwrap();
    store
        .delete_evidence(&owner, &profile.id, &added.evidence.id)
        .unwrap();
    let stale = store.complete_rebuild(&owner, stale_work).unwrap();
    assert_eq!(stale.status, JobStatus::Invalidated);
    assert!(stale.inventory.is_none());
    assert!(
        store
            .job_events(&owner, &profile.id, &replacement.id, 0)
            .unwrap()
            .events
            .iter()
            .all(|event| event.status != JobStatus::Completed)
    );
}

#[test]
fn interrupted_worker_process_recovers_as_blocked_without_published_inventory() {
    let root = tempfile::tempdir().unwrap();
    let owner = principal("process-worker-tenant");
    let store = Store::open(root.path()).unwrap();
    let profile = store
        .create_profile(&owner, "Process worker fixture".into(), None)
        .unwrap();
    store
        .add_evidence(
            &owner,
            &profile.id,
            &input("process-worker-input", "Synthetic interrupted source."),
        )
        .unwrap();
    let job = store.enqueue_rebuild(&owner, &profile.id, None).unwrap();
    drop(store);

    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "rebuild_worker_process_fixture",
            "--ignored",
            "--nocapture",
        ])
        .env("ADT_TEST_WORKER_ROOT", root.path())
        .env("ADT_TEST_WORKER_PROFILE", &profile.id)
        .env("ADT_TEST_WORKER_JOB", &job.id)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "Child worker failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let store = Store::open(root.path()).unwrap();
    let recovered = store.get_job(&owner, &profile.id, &job.id).unwrap();
    assert_eq!(recovered.status, JobStatus::Blocked);
    assert!(recovered.inventory.is_none());
    let events = store.job_events(&owner, &profile.id, &job.id, 0).unwrap();
    assert_eq!(
        events
            .events
            .iter()
            .map(|event| event.status)
            .collect::<Vec<_>>(),
        vec![JobStatus::Queued, JobStatus::Running, JobStatus::Blocked]
    );
    assert!(
        store
            .start_rebuild(&owner, &profile.id, &job.id)
            .unwrap()
            .is_none()
    );
}

#[test]
#[ignore = "Invoked as a child process by interrupted_worker_process_recovers_as_blocked_without_published_inventory"]
fn rebuild_worker_process_fixture() {
    let root = std::env::var_os("ADT_TEST_WORKER_ROOT").expect("child fixture data root");
    let profile_id = std::env::var("ADT_TEST_WORKER_PROFILE").expect("child fixture profile");
    let job_id = std::env::var("ADT_TEST_WORKER_JOB").expect("child fixture job");
    let owner = principal("process-worker-tenant");
    let store = Store::open(std::path::PathBuf::from(root)).unwrap();
    let _interrupted_work = store
        .start_rebuild(&owner, &profile_id, &job_id)
        .unwrap()
        .expect("queued work claimed");
    assert_eq!(
        store.get_job(&owner, &profile_id, &job_id).unwrap().status,
        JobStatus::Running
    );
    // Exit the OS process without dropping Store or completing work. The parent
    // must recover from durable state, not an in-process destructor or mock.
    std::process::exit(0);
}

#[test]
fn held_out_duplicate_blocks_training_credit_until_conflicting_copy_is_removed() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open(root.path()).unwrap();
    let owner = principal("split-tenant");
    let profile = store
        .create_profile(&owner, "Split fixture".into(), None)
        .unwrap();
    let text = "Held out cannot train.";
    let mut reserved = input("held-out-export", text);
    reserved.split = EvidenceSplit::HeldOut;
    let held_out = store.add_evidence(&owner, &profile.id, &reserved).unwrap();
    store
        .add_evidence(&owner, &profile.id, &input("training-export", text))
        .unwrap();
    let job = store.enqueue_rebuild(&owner, &profile.id, None).unwrap();
    let result = store.run_rebuild(&owner, &profile.id, &job.id).unwrap();
    let inventory = result.inventory.unwrap();
    assert_eq!(inventory.evidence.len(), 2);
    assert_eq!(inventory.eligible_original_words, 0);
    assert!(
        inventory
            .evidence
            .iter()
            .all(|item| item.eligible_original_words == 0)
    );
    store
        .delete_evidence(&owner, &profile.id, &held_out.evidence.id)
        .unwrap();
    let job = store.enqueue_rebuild(&owner, &profile.id, None).unwrap();
    assert_eq!(
        store
            .run_rebuild(&owner, &profile.id, &job.id)
            .unwrap()
            .inventory
            .unwrap()
            .eligible_original_words,
        4
    );
}

#[cfg(unix)]
#[test]
fn existing_storage_symlink_is_rejected_without_writing_target() {
    use std::os::unix::fs::symlink;
    let root = tempfile::tempdir().unwrap();
    let outside = tempfile::NamedTempFile::new().unwrap();
    fs::write(outside.path(), "untouched synthetic file").unwrap();
    symlink(outside.path(), root.path().join("state.json")).unwrap();
    assert!(matches!(
        Store::open(root.path()),
        Err(Error::Validation(_))
    ));
    assert_eq!(
        fs::read_to_string(outside.path()).unwrap(),
        "untouched synthetic file"
    );
}
