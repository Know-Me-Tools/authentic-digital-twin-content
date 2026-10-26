//! Host-owned, durable application operations shared by HTTP and MCP.
//!
//! This crate is deliberately independent of transports, credentials and remote clients.
mod article;
mod external;
mod models;
mod store;

pub use article::*;
pub use external::*;
pub use models::*;
pub use store::{MAX_EVIDENCE_BYTES, RebuildWork, Store};

pub type Result<T> = std::result::Result<T, Error>;

/// Bounded errors never include raw evidence, filesystem paths or credentials.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    Validation(&'static str),
    NotFound,
    Forbidden,
    Conflict,
    Storage,
    Locked,
}

impl Error {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Validation(_) => "invalid_input",
            Self::NotFound => "not_found",
            Self::Forbidden => "forbidden",
            Self::Conflict => "version_conflict",
            Self::Storage => "storage_unavailable",
            Self::Locked => "store_locked",
        }
    }

    pub fn message(&self) -> &'static str {
        match self {
            Self::Validation(message) => message,
            Self::NotFound => "Resource not found",
            Self::Forbidden => "Operation is not permitted",
            Self::Conflict => "Version or evidence metadata conflicts with current state",
            Self::Storage => {
                "Durable storage is unavailable; operation outcome may require reconciliation"
            }
            Self::Locked => "Another process owns this data root",
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.message())
    }
}

impl std::error::Error for Error {}
