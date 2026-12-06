use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use url::Url;

use crate::AdapterError;

pub const REQUIRED_SURREAL_VERSION: &str = "3.3.0";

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
    pub bearer_token_env: String,
    pub bindings: Vec<UarBinding>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UarBinding {
    pub tenant_id: String,
    pub profile_id: String,
    pub owner_key: String,
    pub workspace_id: String,
    pub team_instance_id: String,
    pub knowledge_base_id: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SurrealMemoryConfig {
    pub database_endpoint: String,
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
    pub bearer_token_env: String,
    pub bindings: Vec<EdgeQuakeBinding>,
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
            endpoint(&uar.endpoint, false)?;
            env_reference(&uar.bearer_token_env)?;
            let mut scopes = BTreeSet::new();
            let mut stores = BTreeSet::new();
            let mut teams = BTreeSet::new();
            nonempty_bindings(uar.bindings.len())?;
            for binding in &uar.bindings {
                scope(&binding.tenant_id, &binding.profile_id, &mut scopes)?;
                for value in [
                    &binding.owner_key,
                    &binding.workspace_id,
                    &binding.team_instance_id,
                    &binding.knowledge_base_id,
                ] {
                    identifier(value)?;
                }
                if !stores.insert((&binding.owner_key, &binding.knowledge_base_id)) {
                    return Err(AdapterError::InvalidConfig(
                        "profiles must not share a UAR knowledge base",
                    ));
                }
                if !teams.insert((
                    &binding.owner_key,
                    &binding.workspace_id,
                    &binding.team_instance_id,
                )) {
                    return Err(AdapterError::InvalidConfig(
                        "profiles must not share a UAR team instance",
                    ));
                }
            }
        }
        if let Some(memory) = &self.surreal_memory {
            endpoint(&memory.database_endpoint, true)?;
            if memory.expected_server_version != REQUIRED_SURREAL_VERSION {
                return Err(AdapterError::InvalidConfig(
                    "expected remote SurrealDB version must be exactly 3.3.0",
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
            env_reference(&edgequake.bearer_token_env)?;
            let mut scopes = BTreeSet::new();
            let mut workspaces = BTreeSet::new();
            nonempty_bindings(edgequake.bindings.len())?;
            for binding in &edgequake.bindings {
                scope(&binding.tenant_id, &binding.profile_id, &mut scopes)?;
                identifier(&binding.workspace_id)?;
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

    /// Require exact observed version before any future remote data operation.
    /// Passing this check alone does not attest auth, migrations or durability.
    pub fn check_observed_surreal_version(&self, observed: &str) -> Result<(), AdapterError> {
        if self.config.surreal_memory.is_none() {
            return Err(AdapterError::Disabled);
        }
        if observed != REQUIRED_SURREAL_VERSION {
            return Err(AdapterError::InvalidConfig(
                "observed remote SurrealDB version must be exactly 3.3.0",
            ));
        }
        Ok(())
    }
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
