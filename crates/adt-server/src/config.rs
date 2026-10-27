use std::{net::SocketAddr, path::PathBuf};

use adt_adapters::AdapterConfig;
use adt_core::Principal;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TokenPrincipal {
    pub token_sha256: String,
    pub principal: Principal,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServerConfig {
    pub bind: SocketAddr,
    pub data_root: PathBuf,
    pub admin_root: Option<PathBuf>,
    pub allowed_hosts: Vec<String>,
    pub allowed_origins: Vec<String>,
    pub principals: Vec<TokenPrincipal>,
    #[serde(default)]
    pub adapters: AdapterConfig,
    #[serde(default)]
    pub execution: crate::execution::ExecutionConfig,
    #[serde(default)]
    pub discovery: Option<crate::discovery::DiscoveryConfig>,
    #[serde(default)]
    pub composition: crate::composition::CompositionConfig,
}

impl ServerConfig {
    pub fn validate(&self) -> Result<(), &'static str> {
        self.execution.validate()?;
        self.composition.validate()?;
        if let Some(discovery) = &self.discovery {
            discovery.validate()?;
        }
        if !self.data_root.is_absolute()
            || self.admin_root.as_ref().is_some_and(|p| !p.is_absolute())
        {
            return Err("data_root and admin_root must be absolute paths");
        }
        if self.allowed_hosts.is_empty() || self.allowed_origins.is_empty() {
            return Err("explicit host and origin allowlists are required");
        }
        if self
            .allowed_hosts
            .iter()
            .any(|s| s.is_empty() || s.contains('*'))
            || self.allowed_origins.iter().any(|s| {
                !(s.starts_with("http://") || s.starts_with("https://")) || s.contains('*')
            })
        {
            return Err("host and origin allowlists must contain explicit values");
        }
        if self.principals.is_empty() {
            return Err("at least one token digest principal is required");
        }
        let mut digests = std::collections::HashSet::new();
        for entry in &self.principals {
            if entry.token_sha256.len() != 64
                || !entry
                    .token_sha256
                    .bytes()
                    .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
                || !digests.insert(&entry.token_sha256)
                || entry.principal.tenant_id.trim().is_empty()
                || entry.principal.subject.trim().is_empty()
                || entry.principal.profile_ids.is_empty()
            {
                return Err("invalid or duplicate token digest principal");
            }
        }
        Ok(())
    }
}

pub fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub(crate) fn authenticate(entries: &[TokenPrincipal], header: Option<&str>) -> Option<Principal> {
    let token = header?.strip_prefix("Bearer ")?;
    if token.is_empty() || token.len() > 8192 {
        return None;
    }
    let digest = sha256(token.as_bytes());
    entries.iter().find_map(|entry| {
        // Compare the fixed-length digest, not an operator's raw secret.
        let difference = digest
            .bytes()
            .zip(entry.token_sha256.bytes())
            .fold(0u8, |acc, (left, right)| acc | (left ^ right));
        (difference == 0).then(|| entry.principal.clone())
    })
}

pub(crate) fn scope_key(principal: &Principal) -> String {
    let mut principal = principal.clone();
    principal.profile_ids.sort();
    principal.profile_ids.dedup();
    // Serialization of this concrete structure cannot fail.
    sha256(&serde_json::to_vec(&principal).expect("principal serialization"))
}
