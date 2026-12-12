use crate::WorktreeError;
use pg_core::WorkspaceJail;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// Per-worktree overlay summary stored inside [`WorktreeManifest`].
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorktreeOverlayEntry {
    pub worktree_id: String,
    pub branch: String,
    pub head_sha: String,
    pub delta_db_filename: String,
    pub tombstones_count: usize,
    pub changed_files_count: usize,
}

/// Persisted base snapshot and overlay index stored at `<cache_root>/base/manifest.json`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorktreeManifest {
    pub schema_version: u32,
    pub repo_id: String,
    pub base_sha: String,
    pub base_db_filename: String,
    pub sealed: bool,
    pub nodes_count: i64,
    pub edges_count: i64,
    pub worktrees: BTreeMap<String, WorktreeOverlayEntry>,
}

pub(crate) fn run_git_bytes(cwd: &Path, args: &[&str]) -> Result<Vec<u8>, WorktreeError> {
    let out = Command::new("git")
        .arg("-C")
        .arg(cwd)
        .args(args)
        .output()
        .map_err(|e| WorktreeError::GitFailed(format!("failed to spawn git {args:?}: {e}")))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(WorktreeError::GitFailed(format!(
            "git {} exited with {}: {stderr}",
            args.join(" "),
            out.status
        )));
    }
    Ok(out.stdout)
}

fn try_git_sha(cwd: &Path, args: &[&str]) -> Option<String> {
    let bytes = run_git_bytes(cwd, args).ok()?;
    let sha = String::from_utf8_lossy(&bytes).trim().to_string();
    if sha.is_empty() {
        None
    } else {
        Some(sha)
    }
}

/// Resolves the shared base commit SHA for a checkout or linked git worktree using argv `git`.
///
/// Checks `merge-base HEAD origin/main`, `merge-base HEAD main`, `merge-base HEAD master`,
/// and falls back cleanly to `HEAD` when no upstream/main branch exists.
pub fn resolve_base_commit(worktree_root: &Path) -> Result<String, WorktreeError> {
    let jail = WorkspaceJail::new(worktree_root)?;
    let root = jail.root();

    for target in ["origin/main", "main", "master"] {
        if let Some(sha) = try_git_sha(root, &["merge-base", "HEAD", target]) {
            return Ok(sha);
        }
    }

    try_git_sha(root, &["rev-parse", "--verify", "HEAD"]).ok_or_else(|| {
        WorktreeError::GitFailed(format!(
            "unable to resolve merge-base or HEAD inside {}",
            root.display()
        ))
    })
}

/// Canonical manifest file path under `<cache_root>/base/manifest.json`.
pub fn manifest_path(cache_root: &Path) -> PathBuf {
    cache_root.join("base").join("manifest.json")
}

/// Atomically writes `manifest` to `<cache_root>/base/manifest.json` via a same-directory temp file + rename.
pub fn write_manifest(
    cache_root: &Path,
    manifest: &WorktreeManifest,
) -> Result<PathBuf, WorktreeError> {
    let target = manifest_path(cache_root);
    let base_dir = target
        .parent()
        .ok_or_else(|| WorktreeError::GitFailed("invalid manifest parent".into()))?;
    fs::create_dir_all(base_dir)?;

    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp_path = base_dir.join(format!("manifest.json.tmp.{}.{seq}", std::process::id()));
    let json_bytes = serde_json::to_vec_pretty(manifest)?;

    let write_res = (|| -> Result<(), WorktreeError> {
        let mut f = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&tmp_path)?;
        f.write_all(&json_bytes)?;
        f.sync_all()?;
        Ok(())
    })();

    if let Err(err) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(err);
    }

    if let Err(err) = fs::rename(&tmp_path, &target) {
        let _ = fs::remove_file(&tmp_path);
        return Err(WorktreeError::Io(err));
    }

    Ok(target)
}

/// Reads `<cache_root>/base/manifest.json` if present; returns `Ok(None)` when missing.
pub fn read_manifest(cache_root: &Path) -> Result<Option<WorktreeManifest>, WorktreeError> {
    let target = manifest_path(cache_root);
    match fs::read(&target) {
        Ok(bytes) => {
            let manifest: WorktreeManifest = serde_json::from_slice(&bytes)?;
            Ok(Some(manifest))
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(WorktreeError::Io(err)),
    }
}
