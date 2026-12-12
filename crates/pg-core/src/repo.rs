use crate::CoreError;
use sha2::{Digest, Sha256};
use std::env;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Resolved Git/filesystem identity for a workspace checkout or linked worktree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoIdentity {
    /// Canonical 12-char hex SHA-256 key anchored to `abs_git_common_dir` (or canonical root if non-git).
    pub repo_id: String,
    /// Stable slug identifying this specific worktree (`wt-<hash8>` or `wt-main`).
    pub worktree_id: String,
    /// Canonical path to the active worktree or non-git workspace root.
    pub worktree_root: PathBuf,
    /// Canonical path to the shared git common directory (`.git`), if inside a git repository.
    pub git_common_dir: Option<PathBuf>,
    /// True when this checkout is a linked git worktree distinct from the primary checkout.
    pub is_linked_worktree: bool,
    /// Current `HEAD` commit hash (`""` when unborn or non-git).
    pub head_sha: String,
    /// Current branch short name (`"DETACHED"` or `"non-git"` fallback).
    pub branch: String,
}

/// Content-addressed storage directories isolated cleanly from `$HOME` and dirty working trees.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoragePaths {
    /// Root cache directory holding sealed `base.db` snapshots and per-worktree delta overlays.
    pub cache_root: PathBuf,
    /// Path to the sealed base snapshot for the resolved `base_sha`.
    pub base_db_path: PathBuf,
    /// Path to this worktree's WAL delta overlay DB.
    pub delta_db_path: PathBuf,
    /// Advisory single-writer coordinator lock file path.
    pub coordinator_lock_path: PathBuf,
    /// Root federated Vault directory (`PG_VAULT_DIR` or `<git_common_dir>/project-graph-vault/`).
    pub vault_root: PathBuf,
}

/// Computes lowercase hex SHA-256 of arbitrary bytes.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(digest.len() * 2);
    for b in digest {
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn run_git_capture(cwd: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(cwd)
        .args(args)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

fn sanitize_path_for_hash(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// Resolves canonical repository and linked-worktree identity without touching `$HOME`.
pub fn resolve_repo_identity(path: &Path) -> Result<RepoIdentity, CoreError> {
    if !path.is_dir() {
        return Err(CoreError::InvalidRoot(path.display().to_string()));
    }
    let canon_input = path.canonicalize()?;

    let Some(toplevel_str) = run_git_capture(&canon_input, &["rev-parse", "--show-toplevel"]) else {
        let key = sanitize_path_for_hash(&canon_input);
        let repo_id = sha256_hex(key.as_bytes())[..12].to_string();
        return Ok(RepoIdentity {
            repo_id,
            worktree_id: "wt-main".to_string(),
            worktree_root: canon_input,
            git_common_dir: None,
            is_linked_worktree: false,
            head_sha: String::new(),
            branch: "non-git".to_string(),
        });
    };

    let worktree_root = PathBuf::from(&toplevel_str)
        .canonicalize()
        .unwrap_or_else(|_| PathBuf::from(toplevel_str));

    let common_raw = run_git_capture(
        &worktree_root,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )
    .or_else(|| run_git_capture(&worktree_root, &["rev-parse", "--git-common-dir"]));

    let git_common_dir = common_raw.map(|raw| {
        let p = PathBuf::from(raw);
        let joined = if p.is_absolute() {
            p
        } else {
            worktree_root.join(p)
        };
        joined.canonicalize().unwrap_or(joined)
    });

    let git_dir = run_git_capture(
        &worktree_root,
        &["rev-parse", "--path-format=absolute", "--git-dir"],
    )
    .map(|raw| {
        let p = PathBuf::from(raw);
        p.canonicalize().unwrap_or(p)
    });

    let is_linked_worktree = match (&git_dir, &git_common_dir) {
        (Some(gd), Some(gcd)) => gd != gcd,
        _ => false,
    };

    let common_key = git_common_dir
        .as_ref()
        .map(|p| sanitize_path_for_hash(p))
        .unwrap_or_else(|| sanitize_path_for_hash(&worktree_root));
    let repo_id = sha256_hex(common_key.as_bytes())[..12].to_string();

    let worktree_id = if is_linked_worktree {
        let wt_hash = &sha256_hex(sanitize_path_for_hash(&worktree_root).as_bytes())[..8];
        format!("wt-{wt_hash}")
    } else {
        "wt-main".to_string()
    };

    let head_sha =
        run_git_capture(&worktree_root, &["rev-parse", "--verify", "HEAD"]).unwrap_or_default();
    let branch = run_git_capture(&worktree_root, &["symbolic-ref", "--quiet", "--short", "HEAD"])
        .unwrap_or_else(|| "DETACHED".to_string());

    Ok(RepoIdentity {
        repo_id,
        worktree_id,
        worktree_root,
        git_common_dir,
        is_linked_worktree,
        head_sha,
        branch,
    })
}

/// Resolves content-addressed cache & Vault locations strictly isolated from `$HOME`.
///
/// Precedence:
/// 1. Explicit `cache_override` / `PG_CACHE_DIR` (or `PG_VAULT_DIR` for Vault)
/// 2. `<git_common_dir>/project-graph/` and `<git_common_dir>/project-graph-vault/`
/// 3. Non-git fallback under `<worktree_root>/.project-graph/`
pub fn resolve_storage_paths(
    identity: &RepoIdentity,
    base_sha_key: &str,
    cache_override: Option<&Path>,
    vault_override: Option<&Path>,
) -> StoragePaths {
    let env_cache = env::var_os("PG_CACHE_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from);
    let env_vault = env::var_os("PG_VAULT_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from);

    let cache_root = match cache_override.map(PathBuf::from).or(env_cache) {
        Some(base) => base.join(&identity.repo_id),
        None => match &identity.git_common_dir {
            Some(gcd) => gcd.join("project-graph"),
            None => identity.worktree_root.join(".project-graph"),
        },
    };

    let vault_root = match vault_override.map(PathBuf::from).or(env_vault) {
        Some(dir) => dir,
        None => match &identity.git_common_dir {
            Some(gcd) => gcd.join("project-graph-vault"),
            None => identity
                .worktree_root
                .join(".project-graph")
                .join("vault"),
        },
    };

    let safe_base: String = base_sha_key
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(16)
        .collect();
    let base_tag = if safe_base.is_empty() {
        "head".to_string()
    } else {
        safe_base
    };

    StoragePaths {
        base_db_path: cache_root
            .join("base")
            .join(format!("merge-base-{base_tag}.db")),
        delta_db_path: cache_root
            .join("overlays")
            .join(format!("{}.delta.db", identity.worktree_id)),
        coordinator_lock_path: cache_root.join("coordinator.lock"),
        cache_root,
        vault_root,
    }
}
