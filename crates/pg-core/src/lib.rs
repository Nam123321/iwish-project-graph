//! Core repository identity, path jail, workspace traversal, secret redaction,
//! and neutral configuration loading for `iwish-project-graph`.

pub mod config;
pub mod jail;
pub mod redact;
pub mod repo;
pub mod walker;

pub use config::{AnnotationRule, ProjectGraphConfig};
pub use jail::{to_posix_rel, WorkspaceJail};
pub use redact::redact_secrets_and_paths;
pub use repo::{
    resolve_repo_identity, resolve_storage_paths, sha256_hex, RepoIdentity, StoragePaths,
};
pub use walker::{walk_workspace, CoverageKind, CoverageRecord, WalkResult, WalkedFile};

/// Canonical error type for `pg-core` operations.
#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    /// Path attempted to escape the canonical project or git-common root via traversal or symlink.
    #[error("path escapes sandbox root: {0}")]
    PathEscape(String),

    /// Input path does not exist or is not a directory.
    #[error("invalid workspace root: {0}")]
    InvalidRoot(String),

    /// Underlying filesystem I/O failure.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    /// Configuration parse failure.
    #[error("config parse error: {0}")]
    Config(String),
}
