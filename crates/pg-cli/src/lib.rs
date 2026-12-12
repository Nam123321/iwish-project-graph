//! Chromeless CLI router and Canonical Graph JSON IR v1 / Mermaid / DOT exporter.

pub mod context_pack;
pub mod export;
pub mod html_export;
pub mod markdown_vault_export;
pub mod router;
pub mod ui_server;

pub use router::{run_cli_args, GlobalOptions};

/// Canonical error type for `pg-cli` operations with deterministic exit-code mapping.
#[derive(Debug, thiserror::Error)]
pub enum CliError {
    #[error("core error: {0}")]
    Core(#[from] pg_core::CoreError),

    #[error("store error: {0}")]
    Store(#[from] pg_store::StoreError),

    #[error("extract error: {0}")]
    Extract(#[from] pg_extract::ExtractError),

    #[error("worktree error: {0}")]
    Worktree(#[from] pg_worktree::WorktreeError),

    #[error("vault error: {0}")]
    Vault(#[from] pg_vault::VaultError),

    #[error("mcp error: {0}")]
    Mcp(#[from] pg_mcp::McpError),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("invalid arguments: {0}")]
    InvalidArgs(String),

    #[error("read-only mode forbids mutating command: {0}")]
    ReadOnlyForbidden(String),
}

impl CliError {
    /// Maps each error class to a stable non-zero process exit code:
    /// - `2`: invalid arguments
    /// - `3`: `--read-only` PEP violation
    /// - `4`: path jail / symlink escape violation
    /// - `1`: runtime / store / extraction / I/O failure
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::InvalidArgs(_)
            | Self::Vault(pg_vault::VaultError::InvalidId(_))
            | Self::Vault(pg_vault::VaultError::InvalidFormat(_)) => 2,
            Self::ReadOnlyForbidden(_) => 3,
            Self::Core(pg_core::CoreError::PathEscape(_))
            | Self::Extract(pg_extract::ExtractError::Core(pg_core::CoreError::PathEscape(_)))
            | Self::Worktree(pg_worktree::WorktreeError::Core(pg_core::CoreError::PathEscape(_)))
            | Self::Vault(pg_vault::VaultError::PathEscape(_))
            | Self::Vault(pg_vault::VaultError::Core(pg_core::CoreError::PathEscape(_)))
            | Self::Mcp(pg_mcp::McpError::Core(pg_core::CoreError::PathEscape(_))) => 4,
            _ => 1,
        }
    }
}
