use crate::delta::DELTA_BUDGET_BYTES;
use crate::manifest::{read_manifest, resolve_base_commit};
use crate::overlay::{OverlayReader, StalenessReport};
use crate::WorktreeError;
use pg_core::{RepoIdentity, StoragePaths};
use pg_store::GraphReader;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Portable environment descriptor injected into external headless coding CLI subagents.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SwarmEnvDescriptor {
    pub repo_id: String,
    pub worktree_id: String,
    pub base_sha: String,
    pub read_only: bool,
    pub cache_root: String,
    pub base_db_path: String,
    pub delta_db_path: String,
    pub vault_root: String,
    pub env: BTreeMap<String, String>,
}

/// Comprehensive health report for a worktree's shared `base.db` + `wt-<id>.delta.db` overlay.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct OverlayDoctorReport {
    pub repo_id: String,
    pub worktree_id: String,
    pub healthy: bool,
    pub base_db_exists: bool,
    pub base_db_sealed_delete: bool,
    pub delta_db_exists: bool,
    pub delta_db_sealed_delete: bool,
    pub delta_size_bytes: u64,
    pub delta_within_budget: bool,
    pub manifest_present: bool,
    pub manifest_base_sha: Option<String>,
    pub tombstones_count: usize,
    pub merged_nodes_count: usize,
    pub merged_edges_count: usize,
    pub staleness: StalenessReport,
    pub issues: Vec<String>,
}

fn path_posix_string(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// Emits portable environment variables (`PG_CACHE_DIR`, `PG_VAULT_DIR`, `PG_REPO_ID`,
/// `PG_WORKTREE_ID`, `PG_BASE_SHA`, `PG_READ_ONLY`, plus DB paths) for external swarm agents.
pub fn build_swarm_env_descriptor(
    identity: &RepoIdentity,
    paths: &StoragePaths,
    read_only: bool,
) -> SwarmEnvDescriptor {
    // Emit PG_CACHE_DIR ONLY when an explicit cache override base was used (cache_root/<repo_id>).
    // For default `<git_common_dir>/project-graph` layouts, omitting PG_CACHE_DIR prevents
    // child processes calling `resolve_storage_paths` from double-nesting `<repo_id>`.
    let override_cache_base = if paths
        .cache_root
        .file_name()
        .and_then(|s| s.to_str())
        == Some(identity.repo_id.as_str())
    {
        paths
            .cache_root
            .parent()
            .map(path_posix_string)
    } else {
        None
    };

    let base_sha = read_manifest(&paths.cache_root)
        .ok()
        .flatten()
        .map(|m| m.base_sha)
        .or_else(|| resolve_base_commit(&identity.worktree_root).ok())
        .unwrap_or_else(|| identity.head_sha.clone());

    let vault_dir_str = path_posix_string(&paths.vault_root);
    let base_db_str = path_posix_string(&paths.base_db_path);
    let delta_db_str = path_posix_string(&paths.delta_db_path);
    let ro_str = if read_only { "1" } else { "0" }.to_string();

    let mut env = BTreeMap::new();
    if let Some(cache_dir_str) = override_cache_base {
        env.insert("PG_CACHE_DIR".to_string(), cache_dir_str);
    }
    env.insert("PG_VAULT_DIR".to_string(), vault_dir_str.clone());
    env.insert("PG_REPO_ID".to_string(), identity.repo_id.clone());
    env.insert("PG_WORKTREE_ID".to_string(), identity.worktree_id.clone());
    env.insert("PG_BASE_SHA".to_string(), base_sha.clone());
    env.insert("PG_READ_ONLY".to_string(), ro_str);
    env.insert("PG_BASE_DB".to_string(), base_db_str.clone());
    env.insert("PG_DELTA_DB".to_string(), delta_db_str.clone());

    SwarmEnvDescriptor {
        repo_id: identity.repo_id.clone(),
        worktree_id: identity.worktree_id.clone(),
        base_sha,
        read_only,
        cache_root: path_posix_string(&paths.cache_root),
        base_db_path: base_db_str,
        delta_db_path: delta_db_str,
        vault_root: vault_dir_str,
        env,
    }
}

fn check_sealed_delete(db_path: &Path) -> Result<(bool, Option<String>), WorktreeError> {
    let wal_exists = Path::new(&format!("{}-wal", db_path.display())).exists();
    let shm_exists = Path::new(&format!("{}-shm", db_path.display())).exists();
    let reader = GraphReader::open_immutable_readonly(db_path)?;
    let stats = reader.get_stats()?;
    let is_delete = stats.journal_mode.eq_ignore_ascii_case("delete");
    Ok((is_delete && !wal_exists && !shm_exists, Some(stats.journal_mode)))
}

/// Inspects base snapshot sealing, optional delta overlay size/sealing, manifest coherence,
/// and disk staleness for a worktree.
pub fn doctor_overlay(
    identity: &RepoIdentity,
    paths: &StoragePaths,
) -> Result<OverlayDoctorReport, WorktreeError> {
    let mut issues = Vec::new();

    let base_db_exists = paths.base_db_path.is_file();
    let base_db_sealed_delete = if base_db_exists {
        let (sealed, mode) = check_sealed_delete(&paths.base_db_path)?;
        if !sealed {
            issues.push(format!(
                "base.db is not sealed to DELETE mode (journal_mode={})",
                mode.unwrap_or_else(|| "unknown".to_string())
            ));
        }
        sealed
    } else {
        issues.push(format!(
            "missing base.db at {}",
            paths.base_db_path.display()
        ));
        false
    };

    let delta_db_exists = paths.delta_db_path.is_file();
    let (delta_db_sealed_delete, delta_size_bytes) = if delta_db_exists {
        let size = fs::metadata(&paths.delta_db_path)?.len();
        let (sealed, mode) = check_sealed_delete(&paths.delta_db_path)?;
        if !sealed {
            issues.push(format!(
                "delta overlay is not sealed to DELETE mode (journal_mode={})",
                mode.unwrap_or_else(|| "unknown".to_string())
            ));
        }
        (sealed, size)
    } else {
        (true, 0)
    };

    let delta_within_budget = delta_size_bytes <= DELTA_BUDGET_BYTES;
    if !delta_within_budget {
        issues.push(format!(
            "delta overlay size {delta_size_bytes} B exceeds {} B budget",
            DELTA_BUDGET_BYTES
        ));
    }

    let manifest = read_manifest(&paths.cache_root)?;
    let manifest_present = manifest.is_some();
    let manifest_base_sha = manifest.as_ref().map(|m| m.base_sha.clone());
    if let Some(ref m) = manifest {
        if m.repo_id != identity.repo_id {
            issues.push(format!(
                "manifest repo_id {} mismatches identity {}",
                m.repo_id, identity.repo_id
            ));
        }
    }

    let (tombstones_count, merged_nodes_count, merged_edges_count, staleness) = if base_db_exists {
        let reader = OverlayReader::open(paths)?;
        let st = reader.stats()?;
        let stale = reader.check_staleness(&identity.worktree_root)?;
        (
            st.tombstones_count,
            st.nodes_count,
            st.edges_count,
            stale,
        )
    } else {
        (
            0,
            0,
            0,
            StalenessReport {
                changed_on_disk: false,
                stale_files_count: 0,
                stale_files: Vec::new(),
            },
        )
    };

    let healthy = base_db_exists
        && base_db_sealed_delete
        && (!delta_db_exists || delta_db_sealed_delete)
        && delta_within_budget
        && issues.is_empty();

    Ok(OverlayDoctorReport {
        repo_id: identity.repo_id.clone(),
        worktree_id: identity.worktree_id.clone(),
        healthy,
        base_db_exists,
        base_db_sealed_delete,
        delta_db_exists,
        delta_db_sealed_delete,
        delta_size_bytes,
        delta_within_budget,
        manifest_present,
        manifest_base_sha,
        tombstones_count,
        merged_nodes_count,
        merged_edges_count,
        staleness,
        issues,
    })
}
