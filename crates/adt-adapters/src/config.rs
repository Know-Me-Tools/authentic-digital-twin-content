use std::{collections::BTreeSet, net::IpAddr};

use serde::{Deserialize, Serialize};
use url::Url;

use crate::AdapterError;

/// EdgeQuake's shared default workspace, which `default` also resolves to.
const DEFAULT_EDGEQUAKE_WORKSPACE: &str = "00000000-0000-0000-0000-000000000003";
/// A workspace no profile may use. A credential limited to one workspace is refused here.
pub(crate) const FOREIGN_EDGEQUAKE_WORKSPACE: &str = "ffffffff-ffff-4fff-bfff-ffffffffffff";

/// Oldest stable release accepted. Later 4.x releases are accepted; 5.x is not.
pub const MINIMUM_SURREAL_VERSION: (u64, u64, u64) = (4, 0, 1);

/// Parse a supported stable release. Prerelease and build suffixes are refused.
pub(crate) fn supported_surreal_version(value: &str) -> Option<(u64, u64, u64)> {
    let mut parts = value.split('.').map(|part| {
        let canonical = !part.is_empty()
            && part.bytes().all(|byte| byte.is_ascii_digit())
            && (part.len() == 1 || !part.starts_with('0'));
        canonical.then(|| part.parse::<u64>().ok()).flatten()
    });
    let version = (parts.next()??, parts.next()??, parts.next()??);
    (parts.next().is_none()
        && version.0 == MINIMUM_SURREAL_VERSION.0
        && version >= MINIMUM_SURREAL_VERSION)
        .then_some(version)
}

/// True when the observed release is supported and not older than the configured minimum.
pub(crate) fn accepts_surreal_version(minimum: &str, observed: &str) -> bool {
    matches!(
        (
            supported_surreal_version(minimum),
            supported_surreal_version(observed),
        ),
        (Some(minimum), Some(observed)) if observed >= minimum
    )
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdapterConfig {
    pub uar: Option<UarConfig>,
    pub surreal_memory: Option<SurrealMemoryConfig>,
    pub edgequake: Option<EdgeQuakeConfig>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UarConfig {
    pub endpoint: String,
    /// Omit only for a UAR on this machine that runs with sign-in turned off.
    #[serde(default)]
    pub bearer_token_env: Option<String>,
    pub bindings: Vec<UarBinding>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UarBinding {
    pub tenant_id: String,
    pub profile_id: String,
    pub owner_key: String,
    /// Owner key on UAR's ingestion jobs, when it differs. UAR 1.4 adds the issuer there.
    #[serde(default)]
    pub document_owner_key: Option<String>,
    pub workspace_id: String,
    /// Needed for generation only. Document operations work without a team.
    #[serde(default)]
    pub team_instance_id: Option<String>,
    pub knowledge_base_id: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SurrealMemoryConfig {
    pub database_endpoint: String,
    /// Oldest server release this configuration accepts, within the supported range.
    pub expected_server_version: String,
    pub bindings: Vec<SurrealMemoryBinding>,
}

/// Each memory service is bound to one database/profile, since existing entity
/// operations can be database-wide. These are references, never credentials.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SurrealMemoryBinding {
    pub tenant_id: String,
    pub profile_id: String,
    pub memory_endpoint: String,
    pub bearer_token_env: String,
    pub namespace: String,
    pub database: String,
    pub database_username_env: String,
    pub database_password_env: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EdgeQuakeConfig {
    pub mcp_endpoint: String,
    /// Exact release whose workspace and error behavior was checked.
    pub expected_server_version: String,
    pub bearer_token_env: String,
    pub bindings: Vec<EdgeQuakeBinding>,
}

impl EdgeQuakeConfig {
    /// One spelling per address, so a respelled URL cannot hide a shared workspace.
    pub fn canonical_endpoint(&self) -> Result<String, AdapterError> {
        let url = endpoint(&self.mcp_endpoint, false)?;
        Ok(url.as_str().trim_end_matches('/').to_owned())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EdgeQuakeBinding {
    pub tenant_id: String,
    pub profile_id: String,
    pub workspace_id: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AdapterKind {
    Uar,
    SurrealMemory,
    Edgequake,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityStatus {
    Disabled,
    ConfiguredUnverified,
    Unavailable,
}

#[derive(Clone, Debug, Serialize)]
pub struct AdapterCapability {
    pub name: AdapterKind,
    pub status: CapabilityStatus,
    pub reason: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct AdapterCapabilities {
    pub adapters: Vec<AdapterCapability>,
    pub generation: AdapterCapability,
}

/// Private validated configuration cannot be populated by deserialization.
#[derive(Clone, Debug)]
pub struct ValidatedAdapters {
    pub(crate) config: AdapterConfig,
}

impl AdapterConfig {
    pub fn validate(&self) -> Result<ValidatedAdapters, AdapterError> {
        if let Some(uar) = &self.uar {
            let uar_url = endpoint(&uar.endpoint, false)?;
            match &uar.bearer_token_env {
                Some(reference) => env_reference(reference)?,
                None if numeric_loopback(&uar_url) => (),
                None => {
                    return Err(AdapterError::InvalidConfig(
                        "only a UAR on a numeric loopback address may omit a credential",
                    ));
                }
            }
            let mut scopes = BTreeSet::new();
            let mut stores = BTreeSet::new();
            let mut teams = BTreeSet::new();
            nonempty_bindings(uar.bindings.len())?;
            for binding in &uar.bindings {
                scope(&binding.tenant_id, &binding.profile_id, &mut scopes)?;
                for value in [
                    &binding.owner_key,
                    &binding.workspace_id,
                    &binding.knowledge_base_id,
                ] {
                    identifier(value)?;
                }
                if !stores.insert((&binding.owner_key, &binding.knowledge_base_id)) {
                    return Err(AdapterError::InvalidConfig(
                        "profiles must not share a UAR knowledge base",
                    ));
                }
                if let Some(owner) = &binding.document_owner_key {
                    identifier(owner)?;
                }
                if let Some(team) = &binding.team_instance_id {
                    identifier(team)?;
                    if !teams.insert((&binding.owner_key, &binding.workspace_id, team)) {
                        return Err(AdapterError::InvalidConfig(
                            "profiles must not share a UAR team instance",
                        ));
                    }
                }
            }
        }
        if let Some(memory) = &self.surreal_memory {
            endpoint(&memory.database_endpoint, true)?;
            if supported_surreal_version(&memory.expected_server_version).is_none() {
                return Err(AdapterError::InvalidConfig(
                    "expected remote SurrealDB version must be a stable 4.x release from 4.0.1",
                ));
            }
            let mut scopes = BTreeSet::new();
            let mut databases = BTreeSet::new();
            let mut services = BTreeSet::new();
            nonempty_bindings(memory.bindings.len())?;
            for binding in &memory.bindings {
                scope(&binding.tenant_id, &binding.profile_id, &mut scopes)?;
                let memory_url = endpoint(&binding.memory_endpoint, false)?;
                for value in [&binding.namespace, &binding.database] {
                    identifier(value)?;
                }
                for value in [
                    &binding.bearer_token_env,
                    &binding.database_username_env,
                    &binding.database_password_env,
                ] {
                    env_reference(value)?;
                }
                if !databases.insert((&binding.namespace, &binding.database))
                    || !services.insert(memory_url.to_string())
                {
                    return Err(AdapterError::InvalidConfig(
                        "profiles require isolated memory services and databases",
                    ));
                }
            }
        }
        if let Some(edgequake) = &self.edgequake {
            endpoint(&edgequake.mcp_endpoint, false)?;
            identifier(&edgequake.expected_server_version)?;
            env_reference(&edgequake.bearer_token_env)?;
            let mut scopes = BTreeSet::new();
            let mut workspaces = BTreeSet::new();
            nonempty_bindings(edgequake.bindings.len())?;
            for binding in &edgequake.bindings {
                scope(&binding.tenant_id, &binding.profile_id, &mut scopes)?;
                // One spelling per workspace, so two profiles cannot share it by alias.
                if !canonical_uuid(&binding.workspace_id)
                    || [DEFAULT_EDGEQUAKE_WORKSPACE, FOREIGN_EDGEQUAKE_WORKSPACE]
                        .contains(&binding.workspace_id.as_str())
                {
                    return Err(AdapterError::InvalidConfig(
                        "EdgeQuake workspace must be a lowercase UUID other than the default",
                    ));
                }
                if !workspaces.insert(&binding.workspace_id) {
                    return Err(AdapterError::InvalidConfig(
                        "profiles must not share an EdgeQuake workspace",
                    ));
                }
            }
        }
        Ok(ValidatedAdapters {
            config: self.clone(),
        })
    }
}

impl ValidatedAdapters {
    /// Public status deliberately excludes endpoint, binding and env-reference data.
    pub fn capabilities(&self) -> AdapterCapabilities {
        let adapters = [
            (AdapterKind::Uar, self.config.uar.is_some()),
            (AdapterKind::SurrealMemory, self.config.surreal_memory.is_some()),
            (AdapterKind::Edgequake, self.config.edgequake.is_some()),
        ].into_iter().map(|(name, configured)| AdapterCapability {
            name,
            status: if configured { CapabilityStatus::ConfiguredUnverified } else { CapabilityStatus::Disabled },
            reason: if configured {
                "Configuration validated only; no credentials resolved or network calls made. Remote capability, authorization, durability and compatibility remain unverified."
            } else {
                "Not configured; canonical local administration remains available."
            }.to_string(),
        }).collect();
        AdapterCapabilities {
            adapters,
            generation: AdapterCapability {
                name: AdapterKind::Uar,
                status: CapabilityStatus::Unavailable,
                reason: "Configuration alone does not enable generation. The trusted host must explicitly authorize execution and verify the UAR binding before any operation.".to_string(),
            },
        }
    }

    /// Require a supported observed version before any remote data operation.
    /// Passing this check alone does not attest auth, migrations or durability.
    pub fn check_observed_surreal_version(&self, observed: &str) -> Result<(), AdapterError> {
        let memory = self
            .config
            .surreal_memory
            .as_ref()
            .ok_or(AdapterError::Disabled)?;
        if !accepts_surreal_version(&memory.expected_server_version, observed) {
            return Err(AdapterError::InvalidConfig(
                "observed remote SurrealDB version is outside the accepted 4.x range",
            ));
        }
        Ok(())
    }
}

fn canonical_uuid(value: &str) -> bool {
    value.len() == 36
        && value.bytes().enumerate().all(|(index, byte)| match index {
            8 | 13 | 18 | 23 => byte == b'-',
            _ => matches!(byte, b'0'..=b'9' | b'a'..=b'f'),
        })
}

/// Host names are excluded, because they depend on name resolution.
pub(crate) fn numeric_loopback(url: &Url) -> bool {
    url.host_str()
        .unwrap_or_default()
        .trim_matches(['[', ']'])
        .parse::<IpAddr>()
        .is_ok_and(|ip| ip.is_loopback())
}

fn nonempty_bindings(length: usize) -> Result<(), AdapterError> {
    if length == 0 || length > 10_000 {
        return Err(AdapterError::InvalidConfig(
            "configured adapter requires a bounded nonempty binding list",
        ));
    }
    Ok(())
}

pub(crate) fn identifier(value: &str) -> Result<(), AdapterError> {
    if value.is_empty()
        || value.len() > 512
        || value.trim() != value
        || value.chars().any(char::is_control)
    {
        return Err(AdapterError::InvalidConfig(
            "binding identifiers must be nonempty bounded text",
        ));
    }
    Ok(())
}

fn scope<'a>(
    tenant: &'a str,
    profile: &'a str,
    seen: &mut BTreeSet<(&'a str, &'a str)>,
) -> Result<(), AdapterError> {
    identifier(tenant)?;
    identifier(profile)?;
    if !seen.insert((tenant, profile)) {
        return Err(AdapterError::InvalidConfig(
            "duplicate tenant/profile binding",
        ));
    }
    Ok(())
}

fn env_reference(value: &str) -> Result<(), AdapterError> {
    let mut chars = value.chars();
    let first = chars
        .next()
        .is_some_and(|c| c == '_' || c.is_ascii_uppercase());
    if !first
        || value.len() > 128
        || !chars.all(|c| c == '_' || c.is_ascii_uppercase() || c.is_ascii_digit())
    {
        return Err(AdapterError::InvalidConfig(
            "credentials must be uppercase environment-variable names only",
        ));
    }
    Ok(())
}

fn endpoint(value: &str, database: bool) -> Result<Url, AdapterError> {
    let invalid = || {
        AdapterError::InvalidConfig(
            "endpoint must be an absolute remote URL without credentials, query or fragment",
        )
    };
    if value.len() > 2048 || value.trim() != value || value.chars().any(char::is_control) {
        return Err(invalid());
    }
    let url = Url::parse(value).map_err(|_| invalid())?;
    let allowed = matches!(url.scheme(), "http" | "https")
        || (database && matches!(url.scheme(), "ws" | "wss"));
    if !allowed
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || url.cannot_be_a_base()
    {
        return Err(invalid());
    }
    Ok(url)
}
