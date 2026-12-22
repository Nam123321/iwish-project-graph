//! Core repository identity, path jail, workspace traversal, secret redaction,
//! and neutral configuration loading for `iwish-project-graph`.

pub mod census;
pub mod config;
pub mod jail;
pub mod portable_io;
pub mod redact;
pub mod repo;
pub mod segments;
pub mod source_slice;
pub mod walker;

pub use census::{
    classify_corpus_file, is_fixture_path, is_generated_file, is_test_path, run_corpus_census,
    CorpusCensusReport, CorpusFileRole,
};
pub use config::{AnnotationRule, ProjectGraphConfig};
pub use jail::{to_posix_rel, WorkspaceJail};
pub use portable_io::{is_inside_git_dir, write_file_0600_atomic_nofollow};
pub use redact::redact_secrets_and_paths;
pub use repo::{
    resolve_repo_identity, resolve_storage_paths, sha256_hex, RepoIdentity, StoragePaths,
};
pub use segments::{build_node_segments, fold_latin_diacritics, split_identifier_segments};
pub use source_slice::{
    merge_line_ranges, number_source_lines, read_verified_source_slices, AdaptiveSourceBudget,
    SourceFreshness, SourceSlice,
};
pub use walker::{
    is_internal_excluded_dir, is_sensitive_filename, walk_workspace, CoverageKind,
    CoverageRecord, WalkResult, WalkedFile, IGNORED_INTERNAL_DIRS,
};

/// Formats UNIX seconds since epoch as an RFC3339 UTC timestamp (`YYYY-MM-DDTHH:MM:SSZ`)
/// using Howard Hinnant's civil-from-days algorithm with zero external dependencies.
pub fn format_unix_secs_rfc3339(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let hour = rem / 3_600;
    let min = (rem % 3_600) / 60;
    let sec = rem % 60;

    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    if month <= 2 {
        year += 1;
    }
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        year, month, day, hour, min, sec
    )
}

/// Returns the current system wall-clock UTC timestamp in RFC3339 format (`YYYY-MM-DDTHH:MM:SSZ`).
pub fn utc_now_rfc3339() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format_unix_secs_rfc3339(secs)
}

/// Returns `true` when `meta` describes a Unix regular file with more than 1 hard link (`st_nlink > 1`).
/// Directories naturally have `nlink >= 2`, so only regular files are checked.
#[cfg(unix)]
pub fn is_hardlinked_regular_file(meta: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    meta.is_file() && meta.nlink() > 1
}

#[cfg(not(unix))]
pub fn is_hardlinked_regular_file(_meta: &std::fs::Metadata) -> bool {
    false
}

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
