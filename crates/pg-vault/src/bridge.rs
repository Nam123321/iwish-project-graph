//! 4-Layer Cross-App Artifact Bridge & `STALE_BY_CODE_CHANGE` freshness engine.
//!
//! Zero split-brain guarantee: native harness artifacts (`Antigravity`, `Claude Code`,
//! `Codex`, and generic repo docs) are bridged strictly by read-only pointer + SHA-256
//! + extracted `code_refs` in `artifact-bridge.jsonl`, never copied or modified.

use crate::layer1::{
    acquire_vault_lock, append_timeline_event_locked, ensure_vault_root, open_existing_vault_root,
    read_jsonl, validate_safe_id, write_jsonl, ScannedVaultDoc, TimelineEvent,
};
use crate::links::{link_vault_to_graph, VaultLinkStats};
use crate::patterns::{
    list_pattern_entries_in_jail, publish_pattern_entry, snapshot_code_refs,
    supersede_pattern_entry, CodeRefSnapshot, VaultPatternEntry, VaultPatternKind,
};
use crate::provenance::{scrub_and_cap_text, MAX_INLINE_TEXT_CHARS};
use crate::VaultError;
use pg_core::{redact_secrets_and_paths, sha256_hex, to_posix_rel, WorkspaceJail};
use pg_store::GraphReader;
use regex::Regex;
use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static BACKTICK_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"`([^`\n]{2,140})`").expect("valid backtick regex"));
static MD_LINK_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\]\(([^)\s#]+)(?:#[^)]*)?\)").expect("valid md link regex"));

/// Layer-1 discovered native harness or generic repo artifact (never copied).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeArtifactPointer {
    pub harness_id: String,
    pub source_path: String,
    pub source_sha256: String,
    pub linked_files: Vec<String>,
    pub linked_symbols: Vec<String>,
    pub redacted_excerpt: String,
}

/// Layer-2 pointer record stored in `<vault_root>/artifact-bridge.jsonl`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactBridgeRecord {
    pub pointer_id: String,
    pub harness_id: String,
    pub layer: String,
    #[serde(default)]
    pub repo_id: String,
    #[serde(default)]
    pub git_sha: String,
    pub source_path: String,
    pub source_sha256: String,
    #[serde(default)]
    pub linked_files: Vec<String>,
    #[serde(default)]
    pub linked_symbols: Vec<String>,
    #[serde(default)]
    pub code_refs: Vec<CodeRefSnapshot>,
    pub captured_at: String,
    pub redacted_excerpt: String,
}

/// Summary returned by [`bridge_native_artifacts`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BridgeSyncReport {
    pub scanned_native_artifacts: usize,
    pub pointers_total: usize,
    pub added: usize,
    pub updated: usize,
}

/// Freshness state computed by Layer 4 (`STALE_BY_CODE_CHANGE`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FreshnessStatus {
    Fresh,
    StaleByCodeChange,
    StaleByArtifactEdit,
    MissingTarget,
}

impl FreshnessStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Fresh => "FRESH",
            Self::StaleByCodeChange => "STALE_BY_CODE_CHANGE",
            Self::StaleByArtifactEdit => "STALE_BY_ARTIFACT_EDIT",
            Self::MissingTarget => "MISSING_TARGET",
        }
    }
}

/// Per-item freshness evaluation entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FreshnessItem {
    pub item_id: String,
    pub item_kind: String,
    pub status: FreshnessStatus,
    pub stale_files: Vec<String>,
    pub reason: String,
}

/// Workspace-wide Layer-4 freshness report.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FreshnessReport {
    pub checked_count: usize,
    pub fresh_count: usize,
    pub stale_by_code_change_count: usize,
    pub stale_by_artifact_edit_count: usize,
    pub missing_target_count: usize,
    pub items: Vec<FreshnessItem>,
}

fn is_safe_code_token(tok: &str) -> bool {
    !tok.is_empty()
        && tok.len() <= 120
        && !tok.contains(' ')
        && !tok.starts_with("http://")
        && !tok.starts_with("https://")
        && tok
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | ':' | '-' | '/'))
}

fn extract_refs_from_markdown(
    repo_jail: &WorkspaceJail,
    content: &str,
) -> (Vec<String>, Vec<String>, String) {
    let mut linked_files = BTreeSet::new();
    let mut linked_symbols = BTreeSet::new();

    for cap in BACKTICK_RE.captures_iter(content) {
        let token = cap.get(1).map(|m| m.as_str().trim()).unwrap_or("");
        if !is_safe_code_token(token) {
            continue;
        }
        let posix = token.replace('\\', "/");
        if (posix.contains('/') || posix.contains('.'))
            && !posix.starts_with('/')
            && !posix.contains("..")
        {
            if let Ok(resolved) = repo_jail.resolve(Path::new(&posix)) {
                if resolved.is_file() {
                    if let Ok(rel) = to_posix_rel(repo_jail.root(), &resolved) {
                        linked_files.insert(rel);
                        continue;
                    }
                }
            }
        }
        if token.contains('_') || token.contains("::") || token.contains('.') {
            linked_symbols.insert(redact_secrets_and_paths(token));
        }
    }

    for cap in MD_LINK_RE.captures_iter(content) {
        let link = cap.get(1).map(|m| m.as_str().trim()).unwrap_or("");
        if link.is_empty()
            || link.starts_with("http://")
            || link.starts_with("https://")
            || link.starts_with('/')
            || link.contains("..")
        {
            continue;
        }
        if let Ok(resolved) = repo_jail.resolve(Path::new(link)) {
            if resolved.is_file() {
                if let Ok(rel) = to_posix_rel(repo_jail.root(), &resolved) {
                    linked_files.insert(rel);
                }
            }
        }
    }

    let first_lines: String = content
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("---"))
        .take(5)
        .collect::<Vec<_>>()
        .join(" ");
    let excerpt = scrub_and_cap_text(&first_lines, 360);

    (
        linked_files.into_iter().take(32).collect(),
        linked_symbols.into_iter().take(32).collect(),
        excerpt,
    )
}

fn push_if_safe_file(
    repo_jail: &WorkspaceJail,
    abs_path: &Path,
    harness_id: &str,
    source_path: String,
    seen: &mut HashSet<String>,
    out: &mut Vec<NativeArtifactPointer>,
) -> Result<(), VaultError> {
    if !seen.insert(source_path.clone()) {
        return Ok(());
    }
    let Ok(meta) = fs::symlink_metadata(abs_path) else {
        return Ok(());
    };
    if meta.file_type().is_symlink()
        || !meta.is_file()
        || pg_core::is_hardlinked_regular_file(&meta)
        || pg_core::is_sensitive_filename(&source_path)
        || meta.len() > 2 * 1024 * 1024
    {
        return Ok(());
    }
    let bytes = fs::read(abs_path)?;
    let text = String::from_utf8_lossy(&bytes);
    let (linked_files, linked_symbols, excerpt) = extract_refs_from_markdown(repo_jail, &text);
    out.push(NativeArtifactPointer {
        harness_id: harness_id.to_string(),
        source_path: redact_secrets_and_paths(&source_path),
        source_sha256: sha256_hex(&bytes),
        linked_files,
        linked_symbols,
        redacted_excerpt: excerpt,
    });
    Ok(())
}

fn collect_md_recursive(
    dir: &Path,
    depth: usize,
    max_depth: usize,
    out: &mut Vec<PathBuf>,
) -> Result<(), VaultError> {
    if depth > max_depth || !dir.is_dir() {
        return Ok(());
    }
    if fs::symlink_metadata(dir)?.file_type().is_symlink() {
        return Ok(());
    }
    let mut entries: Vec<PathBuf> = Vec::new();
    for item in fs::read_dir(dir)? {
        entries.push(item?.path());
    }
    entries.sort();
    for p in entries {
        let Ok(meta) = fs::symlink_metadata(&p) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            collect_md_recursive(&p, depth + 1, max_depth, out)?;
        } else if meta.is_file()
            && !pg_core::is_hardlinked_regular_file(&meta)
            && p.extension().and_then(|s| s.to_str()) == Some("md")
        {
            out.push(p);
        }
    }
    Ok(())
}

fn scan_md_dir_shallow(
    repo_jail: &WorkspaceJail,
    dir: &Path,
    harness_id: &str,
    prefix: Option<&str>,
    max_depth: usize,
    seen: &mut HashSet<String>,
    out: &mut Vec<NativeArtifactPointer>,
) -> Result<(), VaultError> {
    if !dir.is_dir() {
        return Ok(());
    }
    if let Ok(meta) = fs::symlink_metadata(dir) {
        if meta.file_type().is_symlink() {
            return Ok(());
        }
    }
    let mut files = Vec::new();
    collect_md_recursive(dir, 1, max_depth, &mut files)?;
    for p in files {
        let rel = if let Some(pfx) = prefix {
            let sub = to_posix_rel(dir, &p).unwrap_or_else(|_| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("artifact.md")
                    .to_string()
            });
            format!("{pfx}/{sub}")
        } else {
            to_posix_rel(repo_jail.root(), &p)?
        };
        push_if_safe_file(repo_jail, &p, harness_id, rel, seen, out)?;
    }
    Ok(())
}

/// Layer 1: Discovers native harness artifacts (`Antigravity`, `Claude Code`, `Codex`)
/// and generic repo docs (`README.md`, `docs/`, `adr/`) read-only with zero duplication.
/// Works 100% on repositories without `.iwish/` or `specs/`.
pub fn scan_native_artifacts(
    repo_root: &Path,
    extra_antigravity_dirs: &[PathBuf],
) -> Result<Vec<NativeArtifactPointer>, VaultError> {
    let repo_jail = WorkspaceJail::new(repo_root)?;
    let root = repo_jail.root().to_path_buf();
    let mut seen = HashSet::new();
    let mut out = Vec::new();

    // Workspace-local native harness files
    let fixed_candidates = [
        ("claude_code", "CLAUDE.md"),
        ("claude_code", "MEMORY.md"),
        ("claude_code", ".claude/MEMORY.md"),
        ("codex", "AGENTS.md"),
        ("generic_doc", "README.md"),
        ("generic_doc", "ARCHITECTURE.md"),
        ("generic_doc", "CONTRIBUTING.md"),
    ];
    for (harness, rel) in fixed_candidates {
        let cand = root.join(rel);
        if cand.is_file() {
            push_if_safe_file(&repo_jail, &cand, harness, rel.to_string(), &mut seen, &mut out)?;
        }
    }

    let dir_candidates = [
        ("antigravity", ".antigravity", 2usize),
        ("claude_code", ".claude/plans", 2),
        ("claude_code", ".claude/rules", 2),
        ("codex", ".codex", 2),
        ("omp", ".omp", 2),
        ("generic_doc", "docs", 4),
        ("generic_doc", "adr", 3),
    ];
    for (harness, rel_dir, depth) in dir_candidates {
        let dir = root.join(rel_dir);
        scan_md_dir_shallow(&repo_jail, &dir, harness, None, depth, &mut seen, &mut out)?;
    }

    // Optional external native artifact directories (`PG_ANTIGRAVITY_BRAIN_DIR`, `PG_CLAUDE_MEMORY_DIR`, `PG_OMP_DIR`)
    let mut brain_dirs = extra_antigravity_dirs.to_vec();
    if let Some(env_dir) = env::var_os("PG_ANTIGRAVITY_BRAIN_DIR").filter(|v| !v.is_empty()) {
        brain_dirs.push(PathBuf::from(env_dir));
    }
    for bdir in brain_dirs {
        if bdir.is_dir() {
            scan_md_dir_shallow(
                &repo_jail,
                &bdir,
                "antigravity",
                Some("antigravity-brain"),
                2,
                &mut seen,
                &mut out,
            )?;
        }
    }
    if let Some(claude_mem) = env::var_os("PG_CLAUDE_MEMORY_DIR").filter(|v| !v.is_empty()) {
        let dir = PathBuf::from(claude_mem);
        if dir.is_dir() {
            scan_md_dir_shallow(
                &repo_jail,
                &dir,
                "claude_code",
                Some("claude-memory"),
                2,
                &mut seen,
                &mut out,
            )?;
        }
    }
    if let Some(omp_dir) = env::var_os("PG_OMP_DIR").filter(|v| !v.is_empty()) {
        let dir = PathBuf::from(omp_dir);
        if dir.is_dir() {
            scan_md_dir_shallow(
                &repo_jail,
                &dir,
                "omp",
                Some("omp-memory"),
                2,
                &mut seen,
                &mut out,
            )?;
        }
    }

    out.sort_by(|a, b| (&a.harness_id, &a.source_path).cmp(&(&b.harness_id, &b.source_path)));
    Ok(out)
}

fn pointer_id_for(harness_id: &str, source_path: &str) -> String {
    let hash = sha256_hex(format!("{harness_id}:{source_path}").as_bytes());
    format!("ptr-{}", &hash[..12])
}

/// Reads all Layer-2 bridge pointers from `<vault_root>/artifact-bridge.jsonl`.
pub fn read_artifact_bridge(vault_root: &Path) -> Result<Vec<ArtifactBridgeRecord>, VaultError> {
    let Some(jail) = open_existing_vault_root(vault_root)? else {
        return Ok(Vec::new());
    };
    let mut items: Vec<ArtifactBridgeRecord> = read_jsonl(&jail, "artifact-bridge.jsonl")?;
    for rec in &mut items {
        rec.source_path = redact_secrets_and_paths(&rec.source_path);
        rec.redacted_excerpt = scrub_and_cap_text(&rec.redacted_excerpt, MAX_INLINE_TEXT_CHARS);
    }
    items.sort_by(|a, b| a.pointer_id.cmp(&b.pointer_id));
    Ok(items)
}

/// Layer 2: Scans native artifacts and writes idempotent pointer+hash records into `artifact-bridge.jsonl`.
pub fn bridge_native_artifacts(
    repo_root: &Path,
    vault_root: &Path,
    extra_antigravity_dirs: &[PathBuf],
    captured_at: &str,
) -> Result<BridgeSyncReport, VaultError> {
    bridge_native_artifacts_with_axis(
        repo_root,
        vault_root,
        extra_antigravity_dirs,
        "",
        "",
        captured_at,
    )
}

/// Layer 2 with explicit 4-layer axis (`repo_id` + `git_sha`) stamped into `artifact-bridge.jsonl`.
pub fn bridge_native_artifacts_with_axis(
    repo_root: &Path,
    vault_root: &Path,
    extra_antigravity_dirs: &[PathBuf],
    repo_id: &str,
    git_sha: &str,
    captured_at: &str,
) -> Result<BridgeSyncReport, VaultError> {
    let pointers = scan_native_artifacts(repo_root, extra_antigravity_dirs)?;
    let vault_jail = ensure_vault_root(vault_root)?;
    let _lock = acquire_vault_lock(&vault_jail)?;

    let existing: Vec<ArtifactBridgeRecord> = read_jsonl(&vault_jail, "artifact-bridge.jsonl")?;
    let mut by_id: BTreeMap<String, ArtifactBridgeRecord> = existing
        .into_iter()
        .map(|r| (r.pointer_id.clone(), r))
        .collect();

    let mut report = BridgeSyncReport {
        scanned_native_artifacts: pointers.len(),
        ..Default::default()
    };

    for ptr in pointers {
        let pid = pointer_id_for(&ptr.harness_id, &ptr.source_path);
        let code_refs = snapshot_code_refs(repo_root, &ptr.linked_files, &ptr.linked_symbols);
        let rec = ArtifactBridgeRecord {
            pointer_id: pid.clone(),
            harness_id: ptr.harness_id,
            layer: "native_artifact".to_string(),
            repo_id: redact_secrets_and_paths(repo_id),
            git_sha: redact_secrets_and_paths(git_sha),
            source_path: ptr.source_path,
            source_sha256: ptr.source_sha256,
            linked_files: ptr.linked_files,
            linked_symbols: ptr.linked_symbols,
            code_refs,
            captured_at: redact_secrets_and_paths(captured_at),
            redacted_excerpt: ptr.redacted_excerpt,
        };
        match by_id.get(&pid) {
            Some(prev)
                if prev.source_sha256 == rec.source_sha256
                    && prev.code_refs == rec.code_refs
                    && prev.linked_files == rec.linked_files => {}
            Some(_) => {
                report.updated += 1;
                by_id.insert(pid, rec);
            }
            None => {
                report.added += 1;
                by_id.insert(pid, rec);
            }
        }
    }

    let ordered: Vec<ArtifactBridgeRecord> = by_id.into_values().collect();
    report.pointers_total = ordered.len();
    write_jsonl(&vault_jail, "artifact-bridge.jsonl", &ordered)?;
    Ok(report)
}

fn is_allowed_external_bridge_path(raw_p: &Path) -> Result<PathBuf, VaultError> {
    if raw_p
        .components()
        .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err(VaultError::PathEscape(raw_p.display().to_string()));
    }
    let meta = fs::symlink_metadata(raw_p).map_err(|_| {
        VaultError::PathEscape(format!("unreadable native artifact: {}", raw_p.display()))
    })?;
    if meta.file_type().is_symlink()
        || !meta.is_file()
        || pg_core::is_hardlinked_regular_file(&meta)
    {
        return Err(VaultError::PathEscape(format!(
            "symlink or hardlink native artifact rejected: {}",
            raw_p.display()
        )));
    }
    if meta.len() > 2 * 1024 * 1024 {
        return Err(VaultError::InvalidFormat(format!(
            "native artifact exceeds 2 MiB cap: {}",
            raw_p.display()
        )));
    }
    let canon = raw_p.canonicalize()?;
    let canon_posix = canon.to_string_lossy().replace('\\', "/");
    if pg_core::is_sensitive_filename(&canon_posix) {
        return Err(VaultError::PathEscape(format!(
            "sensitive native artifact filename rejected: {}",
            raw_p.display()
        )));
    }

    let mut allowed_roots: Vec<PathBuf> = Vec::new();
    for env_key in [
        "PG_ANTIGRAVITY_BRAIN_DIR",
        "PG_CLAUDE_MEMORY_DIR",
        "PG_CODEX_DIR",
        "PG_OMP_DIR",
    ] {
        if let Some(dir) = env::var_os(env_key).filter(|v| !v.is_empty()) {
            if let Ok(c) = PathBuf::from(dir).canonicalize() {
                allowed_roots.push(c);
            }
        }
    }
    if allowed_roots.iter().any(|root| canon.starts_with(root)) {
        return Ok(canon);
    }

    if let Some(home) = env::var_os("HOME")
        .or_else(|| env::var_os("USERPROFILE"))
        .filter(|v| !v.is_empty())
    {
        let home_p = PathBuf::from(home);
        for rel in [
            ".gemini/antigravity/brain",
            ".claude",
            ".codex",
            ".omp",
        ] {
            if let Ok(c) = home_p.join(rel).canonicalize() {
                if canon.starts_with(&c) {
                    return Ok(canon);
                }
            }
        }
    }
    let _ = canon_posix;

    Err(VaultError::PathEscape(format!(
        "external native_artifact_path outside repo_jail and harness dirs rejected: {}",
        raw_p.display()
    )))
}

/// Registers a single explicit native artifact pointer (e.g. from `pg_checkpoint --native-artifact`)
/// without duplicating its content.
pub fn register_native_artifact_pointer(
    repo_root: &Path,
    vault_root: &Path,
    harness_id: &str,
    artifact_rel_or_abs: &str,
    linked_files: &[String],
    linked_symbols: &[String],
    captured_at: &str,
) -> Result<ArtifactBridgeRecord, VaultError> {
    let repo_jail = WorkspaceJail::new(repo_root)?;
    let vault_jail = ensure_vault_root(vault_root)?;
    let _lock = acquire_vault_lock(&vault_jail)?;

    let raw_p = Path::new(artifact_rel_or_abs.trim());
    if raw_p
        .components()
        .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err(VaultError::PathEscape(artifact_rel_or_abs.to_string()));
    }

    let (source_path, source_sha256, excerpt) = match repo_jail.resolve(raw_p) {
        Ok(resolved) => {
            if let Ok(meta) = fs::symlink_metadata(&resolved) {
                if meta.file_type().is_symlink() || pg_core::is_hardlinked_regular_file(&meta) {
                    return Err(VaultError::PathEscape(artifact_rel_or_abs.to_string()));
                }
                if meta.is_file() {
                    let rel = to_posix_rel(repo_jail.root(), &resolved)?;
                    if pg_core::is_sensitive_filename(&rel) {
                        return Err(VaultError::PathEscape(rel));
                    }
                    if meta.len() > 2 * 1024 * 1024 {
                        return Err(VaultError::InvalidFormat(format!(
                            "native artifact exceeds 2 MiB cap: {rel}"
                        )));
                    }
                    let bytes = fs::read(&resolved)?;
                    let text = String::from_utf8_lossy(&bytes);
                    let (_, _, ex) = extract_refs_from_markdown(&repo_jail, &text);
                    (rel, sha256_hex(&bytes), ex)
                } else {
                    (
                        redact_secrets_and_paths(artifact_rel_or_abs),
                        sha256_hex(artifact_rel_or_abs.as_bytes()),
                        String::new(),
                    )
                }
            } else {
                (
                    redact_secrets_and_paths(artifact_rel_or_abs),
                    sha256_hex(artifact_rel_or_abs.as_bytes()),
                    String::new(),
                )
            }
        }
        Err(err) => {
            if raw_p.is_absolute() {
                let canon = is_allowed_external_bridge_path(raw_p)?;
                let bytes = fs::read(&canon)?;
                let text = String::from_utf8_lossy(&bytes);
                let (_, _, ex) = extract_refs_from_markdown(&repo_jail, &text);
                let redacted = redact_secrets_and_paths(&canon.to_string_lossy().replace('\\', "/"));
                (redacted, sha256_hex(&bytes), ex)
            } else {
                // Relative paths that failed WorkspaceJail are symlink/traversal escapes and
                // must never be resolved against arbitrary process CWD.
                return Err(err.into());
            }
        }
    };

    let pid = pointer_id_for(harness_id, &source_path);
    let code_refs = snapshot_code_refs(repo_root, linked_files, linked_symbols);
    let rec = ArtifactBridgeRecord {
        pointer_id: pid.clone(),
        harness_id: harness_id.to_string(),
        layer: "native_artifact".to_string(),
        repo_id: String::new(),
        git_sha: String::new(),
        source_path,
        source_sha256,
        linked_files: linked_files
            .iter()
            .map(|s| redact_secrets_and_paths(s))
            .collect(),
        linked_symbols: linked_symbols
            .iter()
            .map(|s| redact_secrets_and_paths(s))
            .collect(),
        code_refs,
        captured_at: redact_secrets_and_paths(captured_at),
        redacted_excerpt: excerpt,
    };

    let mut existing: Vec<ArtifactBridgeRecord> = read_jsonl(&vault_jail, "artifact-bridge.jsonl")?;
    existing.retain(|r| r.pointer_id != pid);
    existing.push(rec.clone());
    existing.sort_by(|a, b| a.pointer_id.cmp(&b.pointer_id));
    write_jsonl(&vault_jail, "artifact-bridge.jsonl", &existing)?;
    Ok(rec)
}

/// Input payload for refreshing a bridged native artifact pointer in place.
#[derive(Debug, Clone, Copy)]
pub struct BridgeRefreshInput<'a> {
    pub pointer_id: &'a str,
    pub linked_files: &'a [String],
    pub linked_symbols: &'a [String],
    pub repo_id: &'a str,
    pub git_sha: &'a str,
    pub captured_at: &'a str,
}

/// Refreshes an existing bridged native artifact pointer's `code_refs`, `source_sha256` (when inside
/// the workspace jail), and git metadata in place without creating duplicate pointers.
pub fn refresh_bridge_pointer(
    repo_root: &Path,
    vault_root: &Path,
    input: &BridgeRefreshInput<'_>,
) -> Result<Option<ArtifactBridgeRecord>, VaultError> {
    validate_safe_id("pointer_id", input.pointer_id)?;
    let repo_jail = WorkspaceJail::new(repo_root)?;
    let vault_jail = ensure_vault_root(vault_root)?;
    let _lock = acquire_vault_lock(&vault_jail)?;

    let mut records: Vec<ArtifactBridgeRecord> = read_jsonl(&vault_jail, "artifact-bridge.jsonl")?;
    let Some(pos) = records.iter().position(|r| r.pointer_id == input.pointer_id) else {
        return Ok(None);
    };

    let mut rec = records[pos].clone();
    let mut file_set: BTreeSet<String> = rec.linked_files.iter().cloned().collect();
    for f in input.linked_files {
        file_set.insert(redact_secrets_and_paths(f));
    }
    let mut sym_set: BTreeSet<String> = rec.linked_symbols.iter().cloned().collect();
    for s in input.linked_symbols {
        sym_set.insert(redact_secrets_and_paths(s));
    }
    let merged_files: Vec<String> = file_set.into_iter().collect();
    let merged_symbols: Vec<String> = sym_set.into_iter().collect();

    if let Ok(resolved) = repo_jail.resolve(Path::new(&rec.source_path)) {
        if let Ok(meta) = fs::symlink_metadata(&resolved) {
            if !meta.file_type().is_symlink()
                && !pg_core::is_hardlinked_regular_file(&meta)
                && meta.is_file()
                && meta.len() <= 2 * 1024 * 1024
            {
                if let Ok(bytes) = fs::read(&resolved) {
                    rec.source_sha256 = sha256_hex(&bytes);
                    let text = String::from_utf8_lossy(&bytes);
                    let (_, _, ex) = extract_refs_from_markdown(&repo_jail, &text);
                    if !ex.is_empty() {
                        rec.redacted_excerpt = ex;
                    }
                }
            }
        }
    }

    rec.linked_files = merged_files.clone();
    rec.linked_symbols = merged_symbols.clone();
    rec.code_refs = snapshot_code_refs(repo_root, &merged_files, &merged_symbols);
    if !input.repo_id.is_empty() {
        rec.repo_id = redact_secrets_and_paths(input.repo_id);
    }
    if !input.git_sha.is_empty() {
        rec.git_sha = redact_secrets_and_paths(input.git_sha);
    }
    if !input.captured_at.trim().is_empty() {
        rec.captured_at = redact_secrets_and_paths(input.captured_at);
    }

    records[pos] = rec.clone();
    write_jsonl(&vault_jail, "artifact-bridge.jsonl", &records)?;
    Ok(Some(rec))
}

pub(crate) fn scan_bridge_docs(jail: &WorkspaceJail) -> Result<Vec<ScannedVaultDoc>, VaultError> {
    let records: Vec<ArtifactBridgeRecord> = read_jsonl(jail, "artifact-bridge.jsonl")?;
    let mut docs = Vec::with_capacity(records.len());
    for rec in records {
        let body_md = redact_secrets_and_paths(&format!(
            "# Native Artifact Pointer: {}\nharness: {}\nsource_sha256: {}\nfiles: {}\nsymbols: {}\n\n{}",
            rec.source_path,
            rec.harness_id,
            rec.source_sha256,
            rec.linked_files.join(", "),
            rec.linked_symbols.join(", "),
            rec.redacted_excerpt,
        ));
        docs.push(ScannedVaultDoc {
            doc_id: format!("native:{}", rec.pointer_id),
            kind: "native_artifact".to_string(),
            harness_id: rec.harness_id,
            session_id: String::new(),
            branch: String::new(),
            worktree_id: String::new(),
            story_id: String::new(),
            file_path: rec.source_path.clone(),
            sha256: rec.source_sha256,
            updated_at: rec.captured_at,
            title: rec.source_path,
            body_md,
            touched_files: rec.linked_files,
            touched_symbols: rec.linked_symbols,
            annotations: vec!["native_artifact".to_string()],
            tags: vec!["native_artifact".to_string()],
        });
    }
    Ok(docs)
}

fn load_delta_tombstones(delta_db: Option<&Path>) -> HashSet<String> {
    let Some(path) = delta_db else {
        return HashSet::new();
    };
    if !path.is_file() {
        return HashSet::new();
    }
    if pg_store::disable_sqlite_memstatus().is_err() {
        return HashSet::new();
    }
    let Ok(conn) = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    ) else {
        return HashSet::new();
    };
    let Ok(mut stmt) = conn.prepare("SELECT rel_path FROM tombstones") else {
        return HashSet::new();
    };
    let Ok(rows) = stmt.query_map([], |r| r.get::<_, String>(0)) else {
        return HashSet::new();
    };
    rows.flatten().collect()
}

fn classify_code_refs_freshness(
    repo_jail: &WorkspaceJail,
    code_refs: &[CodeRefSnapshot],
    tombstones: &HashSet<String>,
) -> (FreshnessStatus, Vec<String>) {
    let mut stale_files = Vec::new();
    let mut missing_files = Vec::new();

    for cr in code_refs {
        let rel = cr.file_path.as_str();
        if tombstones.contains(rel) {
            stale_files.push(rel.to_string());
            continue;
        }
        match repo_jail.resolve(Path::new(rel)) {
            Ok(abs) if abs.is_file() => match fs::read(&abs) {
                Ok(bytes) => {
                    if sha256_hex(&bytes) != cr.file_sha256 {
                        stale_files.push(rel.to_string());
                    }
                }
                Err(_) => missing_files.push(rel.to_string()),
            },
            _ => missing_files.push(rel.to_string()),
        }
    }

    if !stale_files.is_empty() {
        stale_files.extend(missing_files);
        stale_files.sort();
        stale_files.dedup();
        (FreshnessStatus::StaleByCodeChange, stale_files)
    } else if !missing_files.is_empty() {
        missing_files.sort();
        missing_files.dedup();
        (FreshnessStatus::MissingTarget, missing_files)
    } else {
        (FreshnessStatus::Fresh, Vec::new())
    }
}

/// Layer 4: Evaluates `STALE_BY_CODE_CHANGE` across all 6 Vault Patterns and `artifact-bridge.jsonl`.
pub fn evaluate_freshness(
    repo_root: &Path,
    vault_root: &Path,
    _base_db: Option<&Path>,
    delta_db: Option<&Path>,
) -> Result<FreshnessReport, VaultError> {
    let repo_jail = WorkspaceJail::new(repo_root)?;
    let Some(vault_jail) = open_existing_vault_root(vault_root)? else {
        return Ok(FreshnessReport::default());
    };
    let tombstones = load_delta_tombstones(delta_db);

    let mut report = FreshnessReport::default();

    for entry in list_pattern_entries_in_jail(&vault_jail, None)? {
        if entry.code_refs.is_empty() {
            continue;
        }
        let (status, stale_files) =
            classify_code_refs_freshness(&repo_jail, &entry.code_refs, &tombstones);
        let reason = match status {
            FreshnessStatus::Fresh => "all linked code_refs match live SHA-256".to_string(),
            FreshnessStatus::StaleByCodeChange => format!(
                "linked code modified since capture: {}",
                stale_files.join(", ")
            ),
            FreshnessStatus::MissingTarget => {
                format!("linked code missing on disk: {}", stale_files.join(", "))
            }
            FreshnessStatus::StaleByArtifactEdit => "artifact updated".to_string(),
        };
        let item_id = match entry.kind {
            VaultPatternKind::Checkpoint => {
                format!("checkpoint:{}:{}", entry.harness_id, entry.id)
            }
            other => format!("{}:{}", other.as_str(), entry.id),
        };
        report.items.push(FreshnessItem {
            item_id,
            item_kind: entry.kind.as_str().to_string(),
            status,
            stale_files,
            reason,
        });
    }

    for session in crate::layer1::list_session_capsules_in_jail(&vault_jail)? {
        if session.code_refs.is_empty() {
            continue;
        }
        let (status, stale_files) =
            classify_code_refs_freshness(&repo_jail, &session.code_refs, &tombstones);
        let reason = match status {
            FreshnessStatus::Fresh => "all session code_refs match live SHA-256".to_string(),
            FreshnessStatus::StaleByCodeChange => format!(
                "linked code modified since session capture: {}",
                stale_files.join(", ")
            ),
            FreshnessStatus::MissingTarget => format!(
                "linked code missing on disk: {}",
                stale_files.join(", ")
            ),
            FreshnessStatus::StaleByArtifactEdit => "session updated".to_string(),
        };
        report.items.push(FreshnessItem {
            item_id: format!("session:{}:{}", session.harness_id, session.session_id),
            item_kind: "session_capsule".to_string(),
            status,
            stale_files,
            reason,
        });
    }

    let bridge_records: Vec<ArtifactBridgeRecord> = read_jsonl(&vault_jail, "artifact-bridge.jsonl")?;
    for rec in bridge_records {
        let (code_status, stale_files) =
            classify_code_refs_freshness(&repo_jail, &rec.code_refs, &tombstones);

        let mut status = code_status;
        let mut reason = match status {
            FreshnessStatus::Fresh => "bridge pointer and code_refs are fresh".to_string(),
            FreshnessStatus::StaleByCodeChange => format!(
                "code linked by {} changed on disk: {}",
                rec.source_path,
                stale_files.join(", ")
            ),
            FreshnessStatus::MissingTarget => format!(
                "code linked by {} missing on disk: {}",
                rec.source_path,
                stale_files.join(", ")
            ),
            FreshnessStatus::StaleByArtifactEdit => String::new(),
        };

        if status == FreshnessStatus::Fresh {
            if let Ok(resolved) = repo_jail.resolve(Path::new(&rec.source_path)) {
                if resolved.is_file() {
                    if let Ok(bytes) = fs::read(&resolved) {
                        if sha256_hex(&bytes) != rec.source_sha256 {
                            status = FreshnessStatus::StaleByArtifactEdit;
                            reason = format!(
                                "native artifact {} edited since bridge capture",
                                rec.source_path
                            );
                        }
                    }
                }
            }
        }

        report.items.push(FreshnessItem {
            item_id: rec.pointer_id,
            item_kind: format!("native_artifact:{}", rec.harness_id),
            status,
            stale_files,
            reason,
        });
    }

    report.checked_count = report.items.len();
    for item in &report.items {
        match item.status {
            FreshnessStatus::Fresh => report.fresh_count += 1,
            FreshnessStatus::StaleByCodeChange => report.stale_by_code_change_count += 1,
            FreshnessStatus::StaleByArtifactEdit => report.stale_by_artifact_edit_count += 1,
            FreshnessStatus::MissingTarget => report.missing_target_count += 1,
        }
    }

    Ok(report)
}

/// Input parameters for saving a cross-harness checkpoint or Vault pattern (`pg_checkpoint` / `checkpoint`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckpointInput {
    pub checkpoint_id: Option<String>,
    #[serde(default)]
    pub pattern: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub repo_id: String,
    #[serde(default)]
    pub git_sha: String,
    #[serde(default)]
    pub supersedes: Option<String>,
    pub harness_id: String,
    pub session_id: String,
    pub goal: String,
    #[serde(default)]
    pub completed_steps: Vec<String>,
    #[serde(default)]
    pub next_steps: Vec<String>,
    #[serde(default)]
    pub blockers: Vec<String>,
    #[serde(default)]
    pub touched_files: Vec<String>,
    #[serde(default)]
    pub touched_symbols: Vec<String>,
    #[serde(default)]
    pub native_artifact_path: Option<String>,
    #[serde(default)]
    pub branch: String,
    #[serde(default)]
    pub worktree_id: String,
    #[serde(default)]
    pub updated_at: String,
}

/// Outcome returned by [`create_checkpoint`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckpointOutcome {
    pub checkpoint_id: String,
    pub kind: String,
    pub file_path: String,
    pub code_refs_count: usize,
    pub superseded_id: Option<String>,
    pub bridged_pointer: Option<ArtifactBridgeRecord>,
    pub link_stats: VaultLinkStats,
}

/// Persists a `Checkpoint` (or any of the 6 Vault Patterns) with live `code_refs` SHA-256
/// snapshots and bi-temporal `valid_from_sha`/`superseded_by` lineage, optionally bridges a
/// native artifact pointer without duplication, appends a timeline event, and syncs SQLite.
pub fn create_checkpoint(
    repo_root: &Path,
    vault_root: &Path,
    graph_reader: Option<&GraphReader>,
    input: &CheckpointInput,
) -> Result<CheckpointOutcome, VaultError> {
    create_checkpoint_with_options(repo_root, vault_root, graph_reader, input, None, None)
}

/// Extended checkpoint/pattern publisher supporting cross-harness supersession targets and
/// preserving distinct summary text separately from detailed body/goal content.
pub fn create_checkpoint_with_options(
    repo_root: &Path,
    vault_root: &Path,
    graph_reader: Option<&GraphReader>,
    input: &CheckpointInput,
    supersedes_harness: Option<&str>,
    summary_override: Option<&str>,
) -> Result<CheckpointOutcome, VaultError> {
    validate_safe_id("harness_id", &input.harness_id)?;
    validate_safe_id("session_id", &input.session_id)?;
    if input.goal.trim().is_empty() {
        return Err(VaultError::InvalidFormat(
            "checkpoint requires non-empty goal/summary".into(),
        ));
    }

    let kind = match input.pattern.as_deref().map(str::trim) {
        Some(p) if !p.is_empty() && !p.eq_ignore_ascii_case("checkpoint") => {
            VaultPatternKind::parse(p)?
        }
        _ => VaultPatternKind::Checkpoint,
    };

    let cp_id = match input.checkpoint_id.as_deref().map(str::trim) {
        Some(id) if !id.is_empty() => {
            validate_safe_id("checkpoint_id", id)?;
            id.to_string()
        }
        _ => match kind {
            VaultPatternKind::Checkpoint => format!("cp-{}", input.session_id),
            other => format!("{}-{}", other.as_str(), input.session_id),
        },
    };
    if let Some(ref old_id) = input.supersedes {
        if old_id.trim() == cp_id {
            return Err(VaultError::InvalidFormat(
                "supersedes ID must differ from entry ID".into(),
            ));
        }
    }

    let ts = if input.updated_at.trim().is_empty() {
        pg_core::utc_now_rfc3339()
    } else {
        input.updated_at.trim().to_string()
    };

    let code_refs = snapshot_code_refs(repo_root, &input.touched_files, &input.touched_symbols);
    let mut body = format!("## Goal\n{}\n", redact_secrets_and_paths(&input.goal));
    if !input.completed_steps.is_empty() {
        body.push_str("\n## Completed\n");
        for step in &input.completed_steps {
            body.push_str(&format!("- {}\n", redact_secrets_and_paths(step)));
        }
    }
    if !input.next_steps.is_empty() {
        body.push_str("\n## Next Steps\n");
        for step in &input.next_steps {
            body.push_str(&format!("- {}\n", redact_secrets_and_paths(step)));
        }
    }
    if !input.blockers.is_empty() {
        body.push_str("\n## Blockers\n");
        for blk in &input.blockers {
            body.push_str(&format!("- {}\n", redact_secrets_and_paths(blk)));
        }
    }

    let mut native_refs = Vec::new();
    let bridged_pointer = if let Some(ref nat_path) = input.native_artifact_path {
        let trimmed = nat_path.trim();
        if !trimmed.is_empty() {
            let mut rec = register_native_artifact_pointer(
                repo_root,
                vault_root,
                &input.harness_id,
                trimmed,
                &input.touched_files,
                &input.touched_symbols,
                &ts,
            )?;
            if !input.repo_id.is_empty() || !input.git_sha.is_empty() {
                rec.repo_id = redact_secrets_and_paths(&input.repo_id);
                rec.git_sha = redact_secrets_and_paths(&input.git_sha);
            }
            native_refs.push(rec.source_path.clone());
            Some(rec)
        } else {
            None
        }
    } else {
        None
    };

    let mut tags = input.tags.clone();
    if tags.is_empty() {
        tags.push(kind.as_str().to_string());
    }

    let entry_title = input
        .title
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(input.goal.as_str());

    let entry = VaultPatternEntry {
        id: cp_id.clone(),
        kind,
        title: redact_secrets_and_paths(entry_title),
        harness_id: input.harness_id.clone(),
        session_id: input.session_id.clone(),
        repo_id: input.repo_id.clone(),
        git_sha: input.git_sha.clone(),
        branch: input.branch.clone(),
        worktree_id: input.worktree_id.clone(),
        status: input
            .status
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("active")
            .to_string(),
        valid_from_sha: input.git_sha.clone(),
        valid_to_sha: None,
        superseded_by: None,
        tags,
        touched_files: input.touched_files.clone(),
        touched_symbols: input.touched_symbols.clone(),
        code_refs: code_refs.clone(),
        native_artifact_refs: native_refs,
        updated_at: ts.clone(),
        summary: redact_secrets_and_paths(
            summary_override
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or(input.goal.as_str()),
        ),
        body,
    };

    let path = publish_pattern_entry(vault_root, &entry)?;
    let target_supersede_harness = supersedes_harness
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(input.harness_id.as_str());
    let superseded_id = if let Some(ref old_id) = input.supersedes {
        let old_trimmed = old_id.trim();
        if !old_trimmed.is_empty()
            && supersede_pattern_entry(
                vault_root,
                kind,
                Some(target_supersede_harness),
                old_trimmed,
                &cp_id,
                &input.git_sha,
            )?
        {
            Some(old_trimmed.to_string())
        } else {
            None
        }
    } else {
        None
    };

    {
        let vault_jail = ensure_vault_root(vault_root)?;
        let _lock = acquire_vault_lock(&vault_jail)?;
        append_timeline_event_locked(
            &vault_jail,
            &TimelineEvent {
                event_type: format!("{}_saved", kind.as_str()),
                harness_id: input.harness_id.clone(),
                session_id: input.session_id.clone(),
                handoff_id: None,
                status: None,
                summary: format!(
                    "{} {cp_id}: {}",
                    kind.as_str(),
                    redact_secrets_and_paths(&input.goal)
                ),
                timestamp: ts,
            },
        )?;
    }

    let link_stats = link_vault_to_graph(vault_root, graph_reader)?;
    Ok(CheckpointOutcome {
        checkpoint_id: cp_id,
        kind: kind.as_str().to_string(),
        file_path: path.to_string_lossy().replace('\\', "/"),
        code_refs_count: code_refs.len(),
        superseded_id,
        bridged_pointer,
        link_stats,
    })
}
