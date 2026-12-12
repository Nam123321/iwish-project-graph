use crate::config::ProjectGraphConfig;
use crate::jail::{to_posix_rel, WorkspaceJail};
use crate::CoreError;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub const IGNORED_INTERNAL_DIRS: &[&str] = &[
    ".git",
    ".project-graph",
    ".codegraph",
    "node_modules",
    "target",
    "__pycache__",
    ".venv",
    "venv",
    ".mypy_cache",
    ".pytest_cache",
    "dist",
    "build",
    ".agents",
    ".claude",
    ".cursor",
    ".codex",
    ".iwish/state",
    ".iwish/vault",
    ".iwish/telemetry",
    ".iwish/flows",
    ".iwish/skills",
    ".iwish/references",
    ".iwish/tools",
    ".iwish/receipts",
];

/// Honest accounting category matching `index_coverage.kind` for skipped/partial workspace files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoverageKind {
    SkippedSensitive,
    SkippedCatalog,
    SkippedOversized,
    SkippedSymlink,
    SkippedHardlink,
    SkippedExcluded,
}

impl CoverageKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SkippedSensitive => "skipped_sensitive",
            Self::SkippedCatalog => "skipped_catalog",
            Self::SkippedOversized => "skipped_oversized",
            Self::SkippedSymlink => "skipped_symlink",
            Self::SkippedHardlink => "skipped_hardlink",
            Self::SkippedExcluded => "skipped_excluded",
        }
    }
}

/// Discovered source file ready for extraction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalkedFile {
    pub rel_path: String,
    pub abs_path: PathBuf,
    pub size_bytes: u64,
    pub ext: String,
}

/// Diagnostic record for every omitted file so coverage stays transparent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverageRecord {
    pub rel_path: String,
    pub kind: CoverageKind,
    pub detail: String,
}

/// Complete deterministic result of workspace traversal.
#[derive(Debug, Clone, Default)]
pub struct WalkResult {
    pub files: Vec<WalkedFile>,
    pub skipped: Vec<CoverageRecord>,
}

pub fn is_sensitive_filename(rel_posix: &str) -> bool {
    let base = rel_posix
        .rsplit('/')
        .next()
        .unwrap_or(rel_posix)
        .to_ascii_lowercase();
    base == ".env"
        || base.starts_with(".env.")
        || base.ends_with(".pem")
        || base.ends_with(".key")
        || base.ends_with(".p12")
        || base.ends_with(".pfx")
        || base.contains("credentials")
        || base.contains("secret")
}

pub fn is_internal_excluded_dir(rel_posix: &str, extra_excludes: &[String]) -> bool {
    for pat in IGNORED_INTERNAL_DIRS {
        if rel_posix == *pat || rel_posix.starts_with(&format!("{pat}/")) {
            return true;
        }
    }
    for pat in extra_excludes {
        let clean = pat.trim().trim_matches('/');
        if !clean.is_empty() && (rel_posix == clean || rel_posix.starts_with(&format!("{clean}/")))
        {
            return true;
        }
    }
    false
}

fn load_ignore_patterns(root: &Path) -> Vec<String> {
    let mut patterns = Vec::new();
    for fname in [".gitignore", ".pgignore"] {
        let p = root.join(fname);
        if let Ok(raw) = fs::read_to_string(p) {
            for line in raw.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('!') {
                    continue;
                }
                patterns.push(trimmed.to_string());
            }
        }
    }
    patterns
}

fn matches_ignore_pattern(rel_posix: &str, patterns: &[String]) -> bool {
    let base = rel_posix.rsplit('/').next().unwrap_or(rel_posix);
    for raw in patterns {
        let pat = raw.trim_start_matches('/').trim_end_matches('/');
        if pat.is_empty() {
            continue;
        }
        if let Some(suffix) = pat.strip_prefix("*.") {
            if base.ends_with(&format!(".{suffix}")) {
                return true;
            }
        } else if rel_posix == pat || rel_posix.starts_with(&format!("{pat}/")) || base == pat {
            return true;
        }
    }
    false
}

/// Traverses `root` honoring `.gitignore`, `.pgignore`, path jail rules, sensitive-file stripping,
/// and oversized data-catalog pruning using pure offline traversal (`walkdir`).
pub fn walk_workspace(root: &Path, config: &ProjectGraphConfig) -> Result<WalkResult, CoreError> {
    let jail = WorkspaceJail::new(root)?;
    let canon_root = jail.root().to_path_buf();
    let ignore_patterns = load_ignore_patterns(&canon_root);

    let mut result = WalkResult::default();
    let walker = WalkDir::new(&canon_root)
        .follow_links(false)
        .into_iter()
        .filter_entry(|entry| {
            if entry.depth() == 0 {
                return true;
            }
            if let Ok(rel) = to_posix_rel(&canon_root, entry.path()) {
                if is_internal_excluded_dir(&rel, &config.extra_exclude_dirs)
                    || matches_ignore_pattern(&rel, &ignore_patterns)
                {
                    return false;
                }
            }
            true
        });

    for dent in walker.flatten() {
        let ftype = dent.file_type();
        if ftype.is_symlink() {
            let rel = to_posix_rel(&canon_root, dent.path())
                .unwrap_or_else(|_| dent.path().to_string_lossy().to_string());
            result.skipped.push(CoverageRecord {
                rel_path: rel,
                kind: CoverageKind::SkippedSymlink,
                detail: "symlink skipped under sandbox policy".to_string(),
            });
            continue;
        }
        if !ftype.is_file() {
            continue;
        }
        let abs = match jail.resolve(dent.path()) {
            Ok(p) => p,
            Err(_) => continue,
        };
        let rel_path = to_posix_rel(&canon_root, &abs)?;
        if is_internal_excluded_dir(&rel_path, &config.extra_exclude_dirs)
            || matches_ignore_pattern(&rel_path, &ignore_patterns)
        {
            result.skipped.push(CoverageRecord {
                rel_path,
                kind: CoverageKind::SkippedExcluded,
                detail: "internal/ignored excluded".to_string(),
            });
            continue;
        }
        if is_sensitive_filename(&rel_path) {
            result.skipped.push(CoverageRecord {
                rel_path,
                kind: CoverageKind::SkippedSensitive,
                detail: "sensitive key/env pattern".to_string(),
            });
            continue;
        }
        let meta = match fs::symlink_metadata(&abs) {
            Ok(m) => m,
            Err(_) => continue,
        };
        if meta.file_type().is_symlink() {
            result.skipped.push(CoverageRecord {
                rel_path,
                kind: CoverageKind::SkippedSymlink,
                detail: "symlink skipped under sandbox policy".to_string(),
            });
            continue;
        }
        if crate::is_hardlinked_regular_file(&meta) {
            result.skipped.push(CoverageRecord {
                rel_path,
                kind: CoverageKind::SkippedHardlink,
                detail: "hardlinked regular file (nlink > 1) skipped under sandbox policy"
                    .to_string(),
            });
            continue;
        }
        let size_bytes = meta.len();
        let ext = abs
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();

        if ext == "json" && size_bytes > config.catalog_max_bytes {
            result.skipped.push(CoverageRecord {
                rel_path,
                kind: CoverageKind::SkippedCatalog,
                detail: format!(
                    "passive json catalog ({size_bytes} B > {} B)",
                    config.catalog_max_bytes
                ),
            });
            continue;
        }
        if size_bytes > config.max_file_bytes {
            result.skipped.push(CoverageRecord {
                rel_path,
                kind: CoverageKind::SkippedOversized,
                detail: format!("file {size_bytes} B > {} B", config.max_file_bytes),
            });
            continue;
        }

        result.files.push(WalkedFile {
            rel_path,
            abs_path: abs,
            size_bytes,
            ext,
        });
    }

    result.files.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));
    result.skipped.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));
    Ok(result)
}
