//! Executable entity projection client for an explicitly isolated memory gateway.
//!
//! The source memory server is unauthenticated and stores memory history. This
//! client therefore requires a separate gateway attestation and uses entity APIs
//! only. Database version observation never certifies deployment isolation.

use std::{collections::BTreeSet, sync::Arc};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::{
    ValidatedAdapters,
    config::{accepts_surreal_version, identifier, supported_surreal_version},
    http::{BoundedHttpClient, HttpError, HttpPolicy, Method, RequestEffect},
};

/// Source-backed entity creation body. The host supplies approved projected spans.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MemoryEntityInput {
    pub name: String,
    pub entity_type: String,
    pub observations: Vec<String>,
}

impl MemoryEntityInput {
    fn validate(&self) -> Result<(), HttpError> {
        validate_name(&self.name)?;
        identifier(&self.entity_type).map_err(|_| HttpError::InvalidRequest)?;
        if self.observations.is_empty()
            || self
                .observations
                .iter()
                .any(|value| value.trim().is_empty())
        {
            return Err(HttpError::InvalidRequest);
        }
        Ok(())
    }

    fn matches(&self, entity: &MemoryEntity) -> bool {
        self.name == entity.name
            && self.entity_type == entity.entity_type
            && self.observations == entity.observations
    }
}

/// Relevant source entity fields. Vectors are intentionally not propagated.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MemoryEntity {
    #[serde(default)]
    pub id: Option<Value>,
    pub name: String,
    pub entity_type: String,
    pub observations: Vec<String>,
    pub created_at: Value,
    pub updated_at: Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MemoryRelation {
    #[serde(default)]
    pub id: Option<Value>,
    pub from: String,
    pub to: String,
    pub relation_type: String,
    pub created_at: Value,
}

/// Only entities and edges present in the host's current projection mapping.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MemoryGraph {
    pub entities: Vec<MemoryEntity>,
    pub relations: Vec<MemoryRelation>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MemoryVersionReceipt {
    pub observed_server_version: String,
}

/// Confirmation is limited to the live entity/relations transaction.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MemoryDeleteReceipt {
    pub entity_name: String,
    pub entity_and_relations_deleted: bool,
    pub erased_everywhere: bool,
}

/// Does not implement Debug: its gateway client holds an in-memory credential.
pub struct MemoryClient {
    gateway: BoundedHttpClient,
    database: BoundedHttpClient,
    minimum_version: String,
    dispatch_check: Option<Arc<dyn Fn() -> Result<(), HttpError> + Send + Sync>>,
}

impl MemoryClient {
    /// Resolve an exact host-owned binding. Confirmation is an operator assertion,
    /// not inferred from URL syntax or a successful version probe. The host must
    /// separately authorize each operation and persist intent before calling it.
    pub fn new(
        adapters: &ValidatedAdapters,
        tenant_id: &str,
        profile_id: &str,
        bearer: &str,
        gateway_isolation_confirmed: bool,
        policy: HttpPolicy,
    ) -> Result<Self, HttpError> {
        if !gateway_isolation_confirmed {
            return Err(HttpError::InvalidConfiguration);
        }
        let config = adapters
            .config
            .surreal_memory
            .as_ref()
            .ok_or(HttpError::InvalidConfiguration)?;
        if supported_surreal_version(&config.expected_server_version).is_none() {
            return Err(HttpError::InvalidConfiguration);
        }
        let binding = config
            .bindings
            .iter()
            .find(|binding| binding.tenant_id == tenant_id && binding.profile_id == profile_id)
            .ok_or(HttpError::IdentityMismatch)?;
        let database_endpoint = version_probe_base(&config.database_endpoint)?;
        Ok(Self {
            gateway: BoundedHttpClient::new(
                &binding.memory_endpoint,
                Some(bearer),
                policy.clone(),
            )?,
            // Never send the gateway bearer or database-user credentials to this
            // read-only endpoint. A protected version endpoint fails closed.
            database: BoundedHttpClient::new(database_endpoint.as_str(), None, policy)?,
            minimum_version: config.expected_server_version.clone(),
            dispatch_check: None,
        })
    }

    /// Recheck host-owned consent and version after the awaited version probe.
    /// This guards source-bearing dispatch when revocation occurs during that
    /// probe. Cleanup and identity-only reads deliberately remain available.
    pub fn with_dispatch_check(
        mut self,
        check: Arc<dyn Fn() -> Result<(), HttpError> + Send + Sync>,
    ) -> Self {
        self.dispatch_check = Some(check);
        self
    }

    /// Observe the configured database endpoint directly. The memory server's
    /// /health version is its package version and is never used here.
    pub async fn verify_version(&self) -> Result<MemoryVersionReceipt, HttpError> {
        let text = self
            .database
            .text(
                Method::GET,
                &["version"],
                &[],
                None,
                200,
                RequestEffect::Read,
            )
            .await?;
        let observed = text.trim();
        let observed = observed.strip_prefix("surrealdb-").unwrap_or(observed);
        if !accepts_surreal_version(&self.minimum_version, observed) {
            return Err(HttpError::VersionMismatch);
        }
        Ok(MemoryVersionReceipt {
            observed_server_version: observed.to_owned(),
        })
    }

    /// One POST only. A lost/malformed/mismatched response remains uncertain; the
    /// host must reconcile the original immutable input instead of replaying it.
    pub async fn create_entity(
        &self,
        input: &MemoryEntityInput,
    ) -> Result<MemoryEntity, HttpError> {
        input.validate()?;
        self.verify_version().await?;
        let body = serde_json::to_value(input).map_err(|_| HttpError::InvalidRequest)?;
        if let Some(check) = &self.dispatch_check {
            check()?;
        }
        let entity: MemoryEntity = self
            .gateway
            .json(
                Method::POST,
                &["api", "v1", "entities"],
                &[],
                Some(&body),
                201,
                RequestEffect::Write,
            )
            .await?;
        if !input.matches(&entity) {
            return Err(HttpError::InvalidResponse { uncertain: true });
        }
        Ok(entity)
    }

    /// Search is substring-based upstream. Only one exact matching identity and
    /// payload establishes reconciliation; absence never triggers another POST.
    pub async fn reconcile_entity(
        &self,
        input: &MemoryEntityInput,
    ) -> Result<Option<MemoryEntity>, HttpError> {
        input.validate()?;
        self.verify_version().await?;
        let results: Vec<MemoryEntity> = self
            .gateway
            .json_query(
                Method::GET,
                &["api", "v1", "entities", "search"],
                &[],
                None,
                200,
                RequestEffect::Read,
                &[("q", input.name.as_str())],
            )
            .await?;
        let mut matches = results
            .into_iter()
            .filter(|entity| entity.name == input.name);
        let Some(entity) = matches.next() else {
            return Ok(None);
        };
        if matches.next().is_some() || !input.matches(&entity) {
            return Err(HttpError::IdentityMismatch);
        }
        Ok(Some(entity))
    }

    /// Filter graph responses by the host's current profile/version mapping.
    /// Upstream graph storage is database-wide; its names are not authorization.
    pub async fn neighborhood(
        &self,
        name: &str,
        mapped_names: &BTreeSet<String>,
        depth: u8,
        limit: usize,
    ) -> Result<MemoryGraph, HttpError> {
        require_mapped(name, mapped_names)?;
        if !(1..=5).contains(&depth) || !(1..=100).contains(&limit) {
            return Err(HttpError::InvalidRequest);
        }
        self.verify_version().await?;
        let depth = depth.to_string();
        let limit_text = limit.to_string();
        let graph: MemoryGraph = self
            .gateway
            .json_query(
                Method::GET,
                &["api", "v1", "entities", name, "neighbors"],
                &[],
                None,
                200,
                RequestEffect::Read,
                &[("depth", depth.as_str()), ("limit", limit_text.as_str())],
            )
            .await?;
        let mut identities = BTreeSet::new();
        let mut entities = Vec::new();
        for entity in graph.entities {
            if !mapped_names.contains(&entity.name) {
                continue;
            }
            if !identities.insert(entity.name.clone()) {
                return Err(HttpError::IdentityMismatch);
            }
            if entities.len() < limit {
                entities.push(entity);
            }
        }
        let returned_names: BTreeSet<&str> =
            entities.iter().map(|entity| entity.name.as_str()).collect();
        let mut relations = Vec::new();
        let mut edges = BTreeSet::new();
        for relation in graph.relations {
            // An edge to a withheld/out-of-page entity is omitted as well. This
            // yields a self-contained bounded result rather than dangling IDs.
            if returned_names.contains(relation.from.as_str())
                && returned_names.contains(relation.to.as_str())
                && edges.insert((
                    relation.from.clone(),
                    relation.to.clone(),
                    relation.relation_type.clone(),
                ))
                && relations.len() < 1_000
            {
                relations.push(relation);
            }
        }
        Ok(MemoryGraph {
            entities,
            relations,
        })
    }

    /// Delete only a host-mapped entity name after local revocation. The host may
    /// retain cleanup mappings after consent withdrawal; no source body is sent.
    pub async fn delete_entity(
        &self,
        name: &str,
        mapped_names: &BTreeSet<String>,
    ) -> Result<MemoryDeleteReceipt, HttpError> {
        require_mapped(name, mapped_names)?;
        self.verify_version().await?;
        self.gateway
            .empty(
                Method::DELETE,
                &["api", "v1", "entities", name],
                &[],
                None,
                204,
                RequestEffect::Write,
            )
            .await?;
        Ok(MemoryDeleteReceipt {
            entity_name: name.to_owned(),
            entity_and_relations_deleted: true,
            erased_everywhere: false,
        })
    }
}

fn validate_name(name: &str) -> Result<(), HttpError> {
    identifier(name).map_err(|_| HttpError::InvalidRequest)?;
    if name == "." || name == ".." {
        return Err(HttpError::InvalidRequest);
    }
    Ok(())
}

fn require_mapped(name: &str, mapped_names: &BTreeSet<String>) -> Result<(), HttpError> {
    validate_name(name)?;
    if !mapped_names.contains(name) {
        return Err(HttpError::IdentityMismatch);
    }
    Ok(())
}

fn version_probe_base(endpoint: &str) -> Result<Url, HttpError> {
    let mut url = Url::parse(endpoint).map_err(|_| HttpError::InvalidConfiguration)?;
    let scheme = match url.scheme() {
        "http" | "ws" => "http",
        "https" | "wss" => "https",
        _ => return Err(HttpError::InvalidConfiguration),
    };
    // The database config historically accepts a WebSocket /rpc endpoint. Its
    // documented version probe is at the same origin's /version. Arbitrary proxy
    // path prefixes require explicit future configuration, never guessed joins.
    if !matches!(url.path(), "" | "/" | "/rpc" | "/rpc/") {
        return Err(HttpError::InvalidConfiguration);
    }
    url.set_scheme(scheme)
        .map_err(|_| HttpError::InvalidConfiguration)?;
    url.set_path("/");
    Ok(url)
}
