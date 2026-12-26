//! Scoped configuration, operation boundaries and explicit remote HTTP clients.
//!
//! Configuration validation stays side-effect free. Concrete clients require
//! host-supplied credentials and explicit calls; no constructor migrates a database.

pub mod composition;
mod config;
pub mod edgequake;
pub mod http;
pub mod memory;
mod operations;
pub mod uar;

pub use config::*;
pub use edgequake::{
    EdgeQuakeClient, EdgeQuakeHit, EdgeQuakeRetrieval, EdgeQuakeState, VerifiedWorkspace,
};
pub use http::{BoundedHttpClient, EndpointMode, HttpError, HttpPolicy, RequestEffect};
pub use memory::{
    MemoryClient, MemoryDeleteReceipt, MemoryEntity, MemoryEntityInput, MemoryGraph,
    MemoryRelation, MemoryVersionReceipt,
};
pub use operations::*;

/// A bounded error whose message never echoes input URLs, secrets or evidence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AdapterError {
    InvalidConfig(&'static str),
    Unauthorized,
    MissingBinding,
    Disabled,
    UnsupportedOperation,
    InvalidOperation,
    StaleVersion,
}

impl std::fmt::Display for AdapterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidConfig(message) => write!(f, "invalid adapter configuration: {message}"),
            Self::Unauthorized => f.write_str("remote operation is not authorized"),
            Self::MissingBinding => f.write_str("no authorized profile binding is configured"),
            Self::Disabled => f.write_str("adapter is disabled"),
            Self::UnsupportedOperation => f.write_str("adapter does not support this operation"),
            Self::InvalidOperation => f.write_str("invalid remote operation metadata"),
            Self::StaleVersion => f.write_str("source revision changed before preparation"),
        }
    }
}

impl std::error::Error for AdapterError {}
