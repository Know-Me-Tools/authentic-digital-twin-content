use std::collections::BTreeSet;

use adt_adapters::*;

fn memory_config() -> AdapterConfig {
    serde_json::from_value(serde_json::json!({
        "surreal_memory": {
            "database_endpoint": "wss://database.example.invalid/rpc",
            "expected_server_version": "4.0.1",
            "bindings": [{
                "tenant_id": "synthetic-tenant", "profile_id": "synthetic-profile",
                "memory_endpoint": "https://memory.example.invalid",
                "bearer_token_env": "ADT_MEMORY_TOKEN",
                "namespace": "synthetic_tenant", "database": "synthetic_profile",
                "database_username_env": "ADT_DB_USERNAME", "database_password_env": "ADT_DB_PASSWORD"
            }]
        }
    })).expect("synthetic config")
}

fn authorization(tenant: &str) -> OperationAuthorization {
    OperationAuthorization::from_verified_principal(
        tenant.into(),
        "synthetic-subject".into(),
        BTreeSet::from(["synthetic-profile".into()]),
        RemotePermission::ExplicitlyAuthorized,
    )
    .expect("synthetic verified identity")
}

fn deletion() -> ProjectionRequest {
    ProjectionRequest {
        operation_id: "delete-synthetic-source-v2".into(),
        profile_id: "synthetic-profile".into(),
        evidence_id: "synthetic-evidence".into(),
        content_sha256: "a".repeat(64),
        source_version: 2,
        current_version: 2,
        consent_confirmed: false,
        remote_projection_allowed: false,
        revoked: true,
        remote_object_id: Some("memory:synthetic-id".into()),
        action: ProjectionAction::Delete,
        remote_expected_revision: None,
        adapter: AdapterKind::SurrealMemory,
    }
}

#[test]
fn disabled_adapters_leave_local_core_status_available() {
    let adapters = AdapterConfig::default()
        .validate()
        .expect("disabled is valid");
    assert!(
        adapters
            .capabilities()
            .adapters
            .iter()
            .all(|a| a.status == CapabilityStatus::Disabled)
    );
    assert_eq!(
        adapters.capabilities().generation.status,
        CapabilityStatus::Unavailable
    );
}

#[test]
fn remote_config_never_becomes_a_compatibility_or_connection_claim() {
    let adapters = memory_config().validate().expect("pure validation");
    let status = adapters.capabilities();
    assert_eq!(
        status.adapters[1].status,
        CapabilityStatus::ConfiguredUnverified
    );
    let public_status = serde_json::to_string(&status).expect("serializable");
    assert!(!public_status.contains("ADT_DB_PASSWORD"));
    assert!(!public_status.contains("memory.example.invalid"));
    for accepted in ["4.0.1", "4.0.2", "4.1.5", "4.10.0"] {
        assert!(
            adapters.check_observed_surreal_version(accepted).is_ok(),
            "{accepted}"
        );
    }
    for refused in [
        "3.3.0",
        "4.0.0",
        "5.0.0",
        "4.1.0-beta",
        "4.1.5+build",
        "4.1",
        "4.1.5.1",
        "04.1.5",
        "4.+1.5",
        "",
    ] {
        assert!(
            adapters.check_observed_surreal_version(refused).is_err(),
            "{refused}"
        );
    }
    let mut newer = memory_config();
    newer
        .surreal_memory
        .as_mut()
        .expect("memory")
        .expected_server_version = "4.1.5".into();
    let newer = newer.validate().expect("newer minimum");
    assert!(newer.check_observed_surreal_version("4.0.1").is_err());
    assert!(newer.check_observed_surreal_version("4.2.0").is_ok());
    assert_eq!(
        adapters.capabilities().adapters[1].status,
        CapabilityStatus::ConfiguredUnverified
    );
}

#[test]
fn embedded_secret_bearing_and_wrong_version_configs_fail_closed() {
    for endpoint in [
        "mem://",
        "rocksdb:///tmp/store",
        "file:///tmp/store",
        "https://user:secret@example.invalid",
        "https://example.invalid?token=secret",
        "https://example.invalid/#secret",
    ] {
        let mut config = memory_config();
        config
            .surreal_memory
            .as_mut()
            .expect("memory")
            .database_endpoint = endpoint.into();
        assert!(config.validate().is_err(), "{endpoint}");
    }
    let mut config = memory_config();
    config
        .surreal_memory
        .as_mut()
        .expect("memory")
        .expected_server_version = "3.3.0".into();
    assert!(config.validate().is_err());
    let invalid = r#"{"surreal_memory":{"database_endpoint":"wss://example.invalid","expected_server_version":"4.0.1","password":"not-a-reference","bindings":[]}}"#;
    assert!(serde_json::from_str::<AdapterConfig>(invalid).is_err());
}

#[test]
fn profiles_cannot_reuse_one_database_or_memory_service() {
    let mut config = memory_config();
    let memory = config.surreal_memory.as_mut().expect("memory");
    let mut other = memory.bindings[0].clone();
    other.profile_id = "other-profile".into();
    memory.bindings.push(other);
    assert!(config.validate().is_err());
}

#[test]
fn distinct_profile_knowledge_bases_cannot_share_a_team_execution_history() {
    let config: AdapterConfig = serde_json::from_value(serde_json::json!({
        "uar": {
            "endpoint": "https://uar.example.invalid",
            "bearer_token_env": "ADT_UAR_TOKEN",
            "bindings": [
                {"tenant_id":"tenant","profile_id":"first","owner_key":"owner","workspace_id":"workspace","team_instance_id":"shared-team","knowledge_base_id":"first-kb"},
                {"tenant_id":"tenant","profile_id":"second","owner_key":"owner","workspace_id":"workspace","team_instance_id":"shared-team","knowledge_base_id":"second-kb"}
            ]
        }
    })).expect("synthetic config");
    assert!(matches!(
        config.validate(),
        Err(AdapterError::InvalidConfig(
            "profiles must not share a UAR team instance"
        ))
    ));
}

#[test]
fn deletion_outbox_is_scoped_and_pending_not_erasure() {
    let adapters = memory_config().validate().expect("config");
    let operation = adapters
        .prepare_operation(&authorization("synthetic-tenant"), &deletion())
        .expect("authorized metadata preparation");
    assert_eq!(operation.receipt.status, ProjectionReceiptStatus::Pending);
    assert!(!operation.receipt.remote_request_sent);
    assert!(!operation.receipt.erased_everywhere);
    assert_eq!(operation.tenant_id, "synthetic-tenant");
    assert_eq!(
        adapters
            .prepare_operation(&authorization("foreign-tenant"), &deletion())
            .unwrap_err(),
        AdapterError::MissingBinding
    );
    let mut stale = deletion();
    stale.current_version = 3;
    assert_eq!(
        adapters
            .prepare_operation(&authorization("synthetic-tenant"), &stale)
            .unwrap_err(),
        AdapterError::StaleVersion
    );
}

#[test]
fn uploads_require_current_consent_and_remote_permission() {
    let adapters = memory_config().validate().expect("config");
    let mut request = deletion();
    request.action = ProjectionAction::Ingest;
    request.revoked = false;
    assert_eq!(
        adapters
            .prepare_operation(&authorization("synthetic-tenant"), &request)
            .unwrap_err(),
        AdapterError::Unauthorized
    );
    request.consent_confirmed = true;
    request.remote_projection_allowed = true;
    assert!(
        adapters
            .prepare_operation(&authorization("synthetic-tenant"), &request)
            .is_ok()
    );
    let denied = OperationAuthorization::from_verified_principal(
        "synthetic-tenant".into(),
        "subject".into(),
        BTreeSet::from(["synthetic-profile".into()]),
        RemotePermission::Denied,
    )
    .expect("identity");
    assert_eq!(
        adapters.prepare_operation(&denied, &request).unwrap_err(),
        AdapterError::Unauthorized
    );
}

#[test]
fn uar_and_edgequake_bindings_prepare_only_their_supported_scoped_intents() {
    let config: AdapterConfig = serde_json::from_value(serde_json::json!({
        "uar": {
            "endpoint": "https://uar.example.invalid", "bearer_token_env": "ADT_UAR_TOKEN",
            "bindings": [{ "tenant_id": "synthetic-tenant", "profile_id": "synthetic-profile",
                "owner_key": "owner", "workspace_id": "workspace", "team_instance_id": "team", "knowledge_base_id": "kb" }]
        },
        "edgequake": {
            "mcp_endpoint": "https://edgequake.example.invalid/mcp", "expected_server_version": "0.34.0", "bearer_token_env": "ADT_EDGEQUAKE_TOKEN",
            "bindings": [{ "tenant_id": "synthetic-tenant", "profile_id": "synthetic-profile", "workspace_id": "11111111-1111-4111-8111-111111111111" }]
        }
    })).expect("synthetic bindings");
    let adapters = config.validate().expect("config");
    let mut request = deletion();
    request.adapter = AdapterKind::Edgequake;
    let prepared = adapters
        .prepare_operation(&authorization("synthetic-tenant"), &request)
        .expect("delete plan");
    assert!(
        matches!(prepared.target, RemoteTarget::Edgequake { workspace_id } if workspace_id == "11111111-1111-4111-8111-111111111111")
    );
    assert!(!prepared.receipt.remote_request_sent);
    request.adapter = AdapterKind::Uar;
    request.action = ProjectionAction::RunAgent;
    request.revoked = false;
    request.consent_confirmed = true;
    request.remote_projection_allowed = true;
    assert_eq!(
        adapters
            .prepare_operation(&authorization("synthetic-tenant"), &request)
            .unwrap_err(),
        AdapterError::InvalidOperation
    );
    request.remote_expected_revision = Some(3);
    assert!(
        adapters
            .prepare_operation(&authorization("synthetic-tenant"), &request)
            .is_ok()
    );
    request.action = ProjectionAction::Rebuild;
    assert_eq!(
        adapters
            .prepare_operation(&authorization("synthetic-tenant"), &request)
            .unwrap_err(),
        AdapterError::UnsupportedOperation
    );
}

#[test]
fn plain_http_is_limited_to_numeric_loopback_addresses() {
    let allowed = |mode, endpoint: &str| {
        BoundedHttpClient::new(
            endpoint,
            None,
            HttpPolicy {
                mode,
                ..HttpPolicy::default()
            },
        )
        .is_ok()
    };
    for endpoint in [
        "http://127.0.0.1:1906",
        "http://[::1]:1906",
        "https://edgequake.example.invalid/mcp",
    ] {
        assert!(allowed(EndpointMode::LocalLoopback, endpoint), "{endpoint}");
    }
    for endpoint in [
        "http://localhost:1906",
        "http://192.168.1.10:1906",
        "http://[::ffff:127.0.0.1]:1906",
        "http://0.0.0.0:1906",
        "http://127.0.0.1.example.invalid",
        "http://example.invalid",
        "ws://127.0.0.1:1906",
    ] {
        assert!(
            !allowed(EndpointMode::LocalLoopback, endpoint),
            "{endpoint}"
        );
    }
    assert!(!allowed(EndpointMode::HttpsOnly, "http://127.0.0.1:1906"));
    assert!(!allowed(
        EndpointMode::SyntheticLoopback,
        "https://example.invalid"
    ));
}

#[test]
fn edgequake_workspace_has_one_spelling_and_is_never_the_shared_default() {
    let config = |endpoint: &str, workspace: &str| -> AdapterConfig {
        serde_json::from_value(serde_json::json!({"edgequake": {
            "mcp_endpoint": endpoint, "expected_server_version": "0.34.0",
            "bearer_token_env": "ADT_EDGEQUAKE_TOKEN",
            "bindings": [{"tenant_id": "tenant", "profile_id": "profile", "workspace_id": workspace}]
        }}))
        .unwrap()
    };
    let endpoint = "https://edgequake.example.invalid/mcp";
    assert!(
        config(endpoint, "abcdef01-1111-4111-8111-111111111111")
            .validate()
            .is_ok()
    );
    for workspace in [
        "default",
        "00000000-0000-0000-0000-000000000003",
        "ffffffff-ffff-4fff-bfff-ffffffffffff",
        "ABCDEF01-1111-4111-8111-111111111111",
        "abcdef01111141118111111111111111",
    ] {
        assert!(
            config(endpoint, workspace).validate().is_err(),
            "{workspace}"
        );
    }
    let canonical = |value: &str| {
        config(value, "11111111-1111-4111-8111-111111111111")
            .edgequake
            .unwrap()
            .canonical_endpoint()
            .unwrap()
    };
    assert_eq!(canonical(endpoint), endpoint);
    assert_eq!(
        canonical("https://EdgeQuake.example.invalid:443/mcp/"),
        endpoint
    );
}

#[test]
fn only_a_uar_on_this_machine_may_omit_a_credential() {
    let valid = |endpoint: &str| {
        serde_json::from_value::<AdapterConfig>(serde_json::json!({"uar": {
            "endpoint": endpoint,
            "bindings": [{"tenant_id": "tenant", "profile_id": "profile", "owner_key": "owner",
                "workspace_id": "workspace", "knowledge_base_id": "kb"}]
        }}))
        .unwrap()
        .validate()
        .is_ok()
    };
    assert!(valid("http://127.0.0.1:1906"));
    assert!(!valid("http://localhost:1906"));
    assert!(!valid("https://uar.example.invalid"));
}

#[test]
fn uar_team_is_optional_for_documents_and_required_for_agents() {
    let config: AdapterConfig = serde_json::from_value(serde_json::json!({
        "uar": {
            "endpoint": "http://127.0.0.1:1906", "bearer_token_env": "ADT_UAR_TOKEN",
            "bindings": [
                {"tenant_id": "synthetic-tenant", "profile_id": "synthetic-profile", "owner_key": "owner", "workspace_id": "workspace", "knowledge_base_id": "kb-a"},
                {"tenant_id": "synthetic-tenant", "profile_id": "other-profile", "owner_key": "owner", "workspace_id": "workspace", "knowledge_base_id": "kb-b"}
            ]
        }
    }))
    .expect("team-free bindings");
    let adapters = config.validate().expect("valid without teams");
    let mut request = deletion();
    request.adapter = AdapterKind::Uar;
    assert!(
        adapters
            .prepare_operation(&authorization("synthetic-tenant"), &request)
            .is_ok()
    );
    request.action = ProjectionAction::RunAgent;
    request.revoked = false;
    request.consent_confirmed = true;
    request.remote_projection_allowed = true;
    request.remote_expected_revision = Some(1);
    assert_eq!(
        adapters
            .prepare_operation(&authorization("synthetic-tenant"), &request)
            .unwrap_err(),
        AdapterError::MissingBinding
    );
}
