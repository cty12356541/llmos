//! Offline, first-party application activity. This host only admits the
//! field-survey worker pinned at build time. It has no system-control plane.
use serde::{Deserialize, Serialize};

pub mod documents;
pub mod runtime;

/// Stable, non-sensitive refusal codes. Do not forward child stderr or paths.
pub type Result<T> = std::result::Result<T, &'static str>;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Identity {
    pub publisher_key: String,
    pub package_sha256: String,
    pub executable_sha256: String,
    pub application_id: String,
    pub installation_id: String,
    pub generation: u64,
    pub principal: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Verb {
    Create,
    Open,
    Edit,
    Search,
    Export,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Execution {
    pub pid: u32,
    pub verb: Verb,
    pub input_sha256: String,
    pub output_sha256: String,
    pub executed_at_ms: u64,
}

pub trait Runner {
    fn identity(&self) -> &Identity;
    fn recheck(&self) -> Result<()>;
    fn run(&self, action: Verb, input: &[u8]) -> Result<(Vec<u8>, Execution)>;
}

/// Recheck at use and serialize each data publication against revocation.
pub trait Grant {
    fn check(&self) -> Result<()>;
    fn publish<T>(&self, write: impl FnOnce() -> Result<T>) -> Result<T>;
}
