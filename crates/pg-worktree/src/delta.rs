use crate::manifest::run_git_bytes;
use crate::WorktreeError;
use pg_core::{CoreError, StoragePaths, WorkspaceJail};
use pg_store::GraphWriter;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static DELTA_TMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// Default per-worktree delta size ceiling (`2 MiB`) enforced in diagnostics and canary gates.
pub const DELTA_BUDGET_BYTES: u64 = 2 * 1024 * 1024;

/// Repo-relative POSIX paths that changed or were deleted relative to `base_sha` (commits + dirty tree).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct GitDelta {
    pub base_sha: String,
    pub added_or_modified: Vec<String>,
    pub deleted: Vec<String>,
    pub dirty_files: Vec<String>,
}

/// Summary receipt returned after materializing and sealing `wt-<id>.delta.db`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeltaMaterializeReport {
    pub delta_db_path: PathBuf,
    pub base_sha: String,
    pub changed_files_count: usize,
    pub deleted_files_count: usize,
    pub tombstones_count: usize,
    pub indexed_records: usize,
    pub delta_size_bytes: u64,
}

pub(crate) fn validate_base_sha(raw: &str) -> Result<String, WorktreeError> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.starts_with('-')
        || trimmed.contains("..")
        || trimmed
            .bytes()
            .any(|b| b.is_ascii_control() || b.is_ascii_whitespace())
        || !trimmed
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'/' | b'@' | b'-'))
    {
        return Err(WorktreeError::GitFailed(format!(
            "invalid base_sha reference: {raw:?}"
        )));
    }
    Ok(trimmed.to_string())
}

pub(crate) fn validate_rel_posix(raw: &str) -> Result<String, WorktreeError> {
    let normalized = raw.trim().replace('\\', "/");
    if normalized.is_empty() || normalized.contains('\0') {
        return Err(WorktreeError::Core(CoreError::PathEscape(raw.to_string())));
    }
    let p = Path::new(&normalized);
    if p.is_absolute() {
        return Err(WorktreeError::Core(CoreError::PathEscape(raw.to_string())));
    }
    let mut parts: Vec<String> = Vec::new();
    for comp in p.components() {
        match comp {
            Component::Normal(seg) => parts.push(seg.to_string_lossy().into_owned()),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(WorktreeError::Core(CoreError::PathEscape(raw.to_string())));
            }
        }
    }
    if parts.is_empty() {
        return Err(WorktreeError::Core(CoreError::PathEscape(raw.to_string())));
    }
    Ok(parts.join("/"))
}

pub(crate) fn normalize_rel_posix(raw: &str) -> String {
    validate_rel_posix(raw).unwrap_or_default()
}

fn parse_diff_name_status_z(
    bytes: &[u8],
    changed: &mut BTreeSet<String>,
    deleted: &mut BTreeSet<String>,
) -> Result<(), WorktreeError> {
    let parts: Vec<&[u8]> = bytes
        .split(|&b| b == 0)
        .filter(|slice| !slice.is_empty())
        .collect();
    let mut i = 0usize;
    while i < parts.len() {
        let status = String::from_utf8_lossy(parts[i]);
        i += 1;
        if status.starts_with('R') {
            if i + 1 >= parts.len() {
                return Err(WorktreeError::GitFailed(
                    "malformed NUL rename entry in git diff --name-status".into(),
                ));
            }
            let old_path = normalize_rel_posix(&String::from_utf8_lossy(parts[i]));
            let new_path = normalize_rel_posix(&String::from_utf8_lossy(parts[i + 1]));
            i += 2;
            if !old_path.is_empty() {
                changed.remove(&old_path);
                deleted.insert(old_path);
            }
            if !new_path.is_empty() {
                deleted.remove(&new_path);
                changed.insert(new_path);
            }
        } else if status.starts_with('C') {
            if i + 1 >= parts.len() {
                return Err(WorktreeError::GitFailed(
                    "malformed NUL copy entry in git diff --name-status".into(),
                ));
            }
            let new_path = normalize_rel_posix(&String::from_utf8_lossy(parts[i + 1]));
            i += 2;
            if !new_path.is_empty() {
                deleted.remove(&new_path);
                changed.insert(new_path);
            }
        } else {
            if i >= parts.len() {
                return Err(WorktreeError::GitFailed(
                    "malformed NUL path entry in git diff --name-status".into(),
                ));
            }
            let path = normalize_rel_posix(&String::from_utf8_lossy(parts[i]));
            i += 1;
            if path.is_empty() {
                continue;
            }
            if status.starts_with('D') {
                changed.remove(&path);
                deleted.insert(path);
            } else {
                deleted.remove(&path);
                changed.insert(path);
            }
        }
    }
    Ok(())
}

pub(crate) fn parse_status_porcelain_z(
    bytes: &[u8],
    changed: &mut BTreeSet<String>,
    deleted: &mut BTreeSet<String>,
    dirty: &mut BTreeSet<String>,
) -> Result<(), WorktreeError> {
    let parts: Vec<&[u8]> = bytes
        .split(|&b| b == 0)
        .filter(|slice| !slice.is_empty())
        .collect();
    let mut i = 0usize;
    while i < parts.len() {
        let entry = parts[i];
        i += 1;
        if entry.len() < 4 || entry[2] != b' ' {
            return Err(WorktreeError::GitFailed(format!(
                "malformed git status --porcelain=v1 -z entry: {}",
                String::from_utf8_lossy(entry)
            )));
        }
        let x = entry[0];
        let y = entry[1];
        let path = normalize_rel_posix(&String::from_utf8_lossy(&entry[3..]));
        let is_rename = x == b'R' || y == b'R';
        let is_copy = x == b'C' || y == b'C';

        if is_rename || is_copy {
            if i >= parts.len() {
                return Err(WorktreeError::GitFailed(
                    "missing orig_path in git status -z rename/copy".into(),
                ));
            }
            let orig_path = normalize_rel_posix(&String::from_utf8_lossy(parts[i]));
            i += 1;
            if is_rename && !orig_path.is_empty() {
                changed.remove(&orig_path);
                deleted.insert(orig_path.clone());
                dirty.insert(orig_path);
            }
        }

        if path.is_empty() {
            continue;
        }
        dirty.insert(path.clone());
        let is_deleted = y == b'D' || (x == b'D' && y == b' ');
        if is_deleted {
            changed.remove(&path);
            deleted.insert(path);
        } else {
            deleted.remove(&path);
            changed.insert(path);
        }
    }
    Ok(())
}

/// Detects added/modified and deleted repo-relative POSIX paths across `base_sha..HEAD`
/// plus dirty staged, unstaged, and untracked files in the working tree.
pub fn detect_git_delta(worktree_root: &Path, base_sha: &str) -> Result<GitDelta, WorktreeError> {
    let jail = WorkspaceJail::new(worktree_root)?;
    let root = jail.root();

    let clean_base = validate_base_sha(base_sha)?;

    let mut changed = BTreeSet::new();
    let mut deleted = BTreeSet::new();
    let mut dirty = BTreeSet::new();

    let range = format!("{clean_base}..HEAD");
    let diff_bytes = run_git_bytes(root, &["diff", "--name-status", "-z", &range, "--"])?;
    parse_diff_name_status_z(&diff_bytes, &mut changed, &mut deleted)?;

    let status_bytes =
        run_git_bytes(root, &["status", "--porcelain=v1", "-z", "--untracked-files=all"])?;
    parse_status_porcelain_z(&status_bytes, &mut changed, &mut deleted, &mut dirty)?;

    Ok(GitDelta {
        base_sha: clean_base,
        added_or_modified: changed.into_iter().collect(),
        deleted: deleted.into_iter().collect(),
        dirty_files: dirty.into_iter().collect(),
    })
}

/// Materializes `wt-<id>.delta.db` by recording tombstones for BOTH deleted and modified
/// base paths, running `index_fn` over `delta.added_or_modified`, and sealing cleanly to `DELETE` mode.
pub fn materialize_delta_overlay_with<F>(
    paths: &StoragePaths,
    worktree_root: &Path,
    delta: &GitDelta,
    mut index_fn: F,
) -> Result<DeltaMaterializeReport, WorktreeError>
where
    F: FnMut(&Path, &[String], &mut GraphWriter) -> Result<usize, WorktreeError>,
{
    let jail = WorkspaceJail::new(worktree_root)?;
    let canon_root = jail.root().to_path_buf();

    let mut clean_deleted: Vec<String> = Vec::with_capacity(delta.deleted.len());
    for raw in &delta.deleted {
        clean_deleted.push(validate_rel_posix(raw)?);
    }
    let mut clean_changed: Vec<String> = Vec::with_capacity(delta.added_or_modified.len());
    for raw in &delta.added_or_modified {
        clean_changed.push(validate_rel_posix(raw)?);
    }

    fs::create_dir_all(&paths.cache_root)?;
    if let Some(parent) = paths.delta_db_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let lock_file = OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(&paths.coordinator_lock_path)?;
    lock_file.lock()?;

    let seq = DELTA_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp_name = format!(
        "{}.tmp.{}.{seq}",
        paths
            .delta_db_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("overlay.delta.db"),
        std::process::id()
    );
    let tmp_delta_path = paths
        .delta_db_path
        .parent()
        .unwrap_or(&paths.cache_root)
        .join(tmp_name);
    let tmp_lock_path = tmp_delta_path.with_extension("writer.lock");

    let build_res = (|| -> Result<(usize, usize), WorktreeError> {
        let mut writer = GraphWriter::open(&tmp_delta_path)?;

        let mut tomb_map: BTreeMap<&str, &str> = BTreeMap::new();
        for rel in &clean_deleted {
            tomb_map.insert(rel.as_str(), "deleted");
        }
        for rel in &clean_changed {
            tomb_map.insert(rel.as_str(), "modified");
        }
        let tomb_pairs: Vec<(&str, &str)> = tomb_map.into_iter().collect();
        let tombstones_count = tomb_pairs.len();
        writer.upsert_tombstones(&tomb_pairs)?;

        let indexed_records = index_fn(&canon_root, &clean_changed, &mut writer)?;
        writer.seal_to_delete_mode()?;
        drop(writer);
        Ok((tombstones_count, indexed_records))
    })();

    let _ = fs::remove_file(&tmp_lock_path);

    let (tombstones_count, indexed_records) = match build_res {
        Ok(counts) => counts,
        Err(err) => {
            let _ = fs::remove_file(&tmp_delta_path);
            let _ = fs::remove_file(format!("{}-wal", tmp_delta_path.display()));
            let _ = fs::remove_file(format!("{}-shm", tmp_delta_path.display()));
            return Err(err);
        }
    };

    if let Err(err) = fs::rename(&tmp_delta_path, &paths.delta_db_path) {
        let _ = fs::remove_file(&tmp_delta_path);
        return Err(WorktreeError::Io(err));
    }

    let _ = fs::remove_file(format!("{}-wal", paths.delta_db_path.display()));
    let _ = fs::remove_file(format!("{}-shm", paths.delta_db_path.display()));

    let delta_size_bytes = fs::metadata(&paths.delta_db_path)?.len();

    Ok(DeltaMaterializeReport {
        delta_db_path: paths.delta_db_path.clone(),
        base_sha: delta.base_sha.clone(),
        changed_files_count: delta.added_or_modified.len(),
        deleted_files_count: delta.deleted.len(),
        tombstones_count,
        indexed_records,
        delta_size_bytes,
    })
}
