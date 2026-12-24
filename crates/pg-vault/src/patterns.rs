//! 6 Layer-1 Markdown+YAML Vault Patterns (`decisions`, `lessons`, `runbooks`,
//! `checkpoints`, `profiles`, `garden`) with SHA-256 `code_refs` snapshots.

use crate::layer1::{
    acquire_vault_lock, atomic_write_bytes, ensure_no_symlink_child, ensure_vault_root,
    open_existing_vault_root, validate_safe_id, ScannedVaultDoc,
};
use crate::provenance::{scrub_and_cap_text, ProvenanceEnvelope, MAX_INLINE_TEXT_CHARS};
use crate::VaultError;
use pg_core::{redact_secrets_and_paths, sha256_hex, to_posix_rel, WorkspaceJail};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// The 6 structured knowledge patterns stored in Layer 1 (`PG_VAULT_DIR`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VaultPatternKind {
    Decision,
    Lesson,
    Runbook,
    Checkpoint,
    Profile,
    Garden,
}

impl VaultPatternKind {
    pub fn parse(raw: &str) -> Result<Self, VaultError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "decision" | "decisions" => Ok(Self::Decision),
            "lesson" | "lessons" => Ok(Self::Lesson),
            "runbook" | "runbooks" => Ok(Self::Runbook),
            "checkpoint" | "checkpoints" => Ok(Self::Checkpoint),
            "profile" | "profiles" => Ok(Self::Profile),
            "garden" => Ok(Self::Garden),
            other => Err(VaultError::InvalidFormat(format!(
                "unsupported vault pattern '{other}' (expected decision|lesson|runbook|checkpoint|profile|garden)"
            ))),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Decision => "decision",
            Self::Lesson => "lesson",
            Self::Runbook => "runbook",
            Self::Checkpoint => "checkpoint",
            Self::Profile => "profile",
            Self::Garden => "garden",
        }
    }

    pub fn dir_name(self) -> &'static str {
        match self {
            Self::Decision => "decisions",
            Self::Lesson => "lessons",
            Self::Runbook => "runbooks",
            Self::Checkpoint => "checkpoints",
            Self::Profile => "profiles",
            Self::Garden => "garden",
        }
    }

    pub fn all() -> [Self; 6] {
        [
            Self::Decision,
            Self::Lesson,
            Self::Runbook,
            Self::Checkpoint,
            Self::Profile,
            Self::Garden,
        ]
    }
}

/// Snapshot of a referenced code file/symbol at publish/checkpoint time for `STALE_BY_CODE_CHANGE`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CodeRefSnapshot {
    pub file_path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symbol_qn: Option<String>,
    pub file_sha256: String,
}

/// Structured Layer-1 entry for any of the 6 Vault Patterns with bi-temporal lineage (`valid_from_sha`/`superseded_by`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultPatternEntry {
    pub id: String,
    pub kind: VaultPatternKind,
    pub title: String,
    pub harness_id: String,
    #[serde(default)]
    pub session_id: String,
    #[serde(default)]
    pub repo_id: String,
    #[serde(default)]
    pub git_sha: String,
    #[serde(default)]
    pub branch: String,
    #[serde(default)]
    pub worktree_id: String,
    #[serde(default = "default_pattern_status")]
    pub status: String,
    #[serde(default)]
    pub valid_from_sha: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valid_to_sha: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub superseded_by: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub touched_files: Vec<String>,
    #[serde(default)]
    pub touched_symbols: Vec<String>,
    #[serde(default)]
    pub code_refs: Vec<CodeRefSnapshot>,
    #[serde(default)]
    pub native_artifact_refs: Vec<String>,
    pub updated_at: String,
    #[serde(default)]
    pub summary: String,
    #[serde(skip)]
    pub body: String,
}

fn default_pattern_status() -> String {
    "active".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PatternFrontmatter {
    id: String,
    kind: VaultPatternKind,
    title: String,
    harness_id: String,
    #[serde(default)]
    session_id: String,
    #[serde(default)]
    repo_id: String,
    #[serde(default)]
    git_sha: String,
    #[serde(default)]
    branch: String,
    #[serde(default)]
    worktree_id: String,
    #[serde(default = "default_pattern_status")]
    status: String,
    #[serde(default)]
    valid_from_sha: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    valid_to_sha: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    superseded_by: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    touched_files: Vec<String>,
    #[serde(default)]
    touched_symbols: Vec<String>,
    #[serde(default)]
    code_refs: Vec<CodeRefSnapshot>,
    #[serde(default)]
    native_artifact_refs: Vec<String>,
    updated_at: String,
    #[serde(default)]
    summary: String,
}

impl VaultPatternEntry {
    fn to_redacted(&self) -> Self {
        Self {
            id: self.id.clone(),
            kind: self.kind,
            title: redact_secrets_and_paths(&self.title),
            harness_id: self.harness_id.clone(),
            session_id: self.session_id.clone(),
            repo_id: redact_secrets_and_paths(&self.repo_id),
            git_sha: redact_secrets_and_paths(&self.git_sha),
            branch: redact_secrets_and_paths(&self.branch),
            worktree_id: redact_secrets_and_paths(&self.worktree_id),
            status: redact_secrets_and_paths(&self.status),
            valid_from_sha: redact_secrets_and_paths(&self.valid_from_sha),
            valid_to_sha: self.valid_to_sha.as_deref().map(redact_secrets_and_paths),
            superseded_by: self.superseded_by.as_deref().map(redact_secrets_and_paths),
            tags: self.tags.iter().map(|t| redact_secrets_and_paths(t)).collect(),
            touched_files: self
                .touched_files
                .iter()
                .map(|f| redact_secrets_and_paths(f))
                .collect(),
            touched_symbols: self
                .touched_symbols
                .iter()
                .map(|s| redact_secrets_and_paths(s))
                .collect(),
            code_refs: self
                .code_refs
                .iter()
                .map(|r| CodeRefSnapshot {
                    file_path: redact_secrets_and_paths(&r.file_path),
                    symbol_qn: r.symbol_qn.as_deref().map(redact_secrets_and_paths),
                    file_sha256: r.file_sha256.clone(),
                })
                .collect(),
            native_artifact_refs: self
                .native_artifact_refs
                .iter()
                .map(|a| redact_secrets_and_paths(a))
                .collect(),
            updated_at: redact_secrets_and_paths(&self.updated_at),
            summary: redact_secrets_and_paths(&self.summary),
            body: redact_secrets_and_paths(&self.body),
        }
    }

    pub fn rel_path(&self) -> PathBuf {
        match self.kind {
            VaultPatternKind::Checkpoint => PathBuf::from(self.kind.dir_name())
                .join(&self.harness_id)
                .join(format!("{}.md", self.id)),
            _ => PathBuf::from(self.kind.dir_name()).join(format!("{}.md", self.id)),
        }
    }
}

/// Computes live `CodeRefSnapshot` entries for repo-relative files within `repo_root`.
pub fn snapshot_code_refs(
    repo_root: &Path,
    files: &[String],
    symbols: &[String],
) -> Vec<CodeRefSnapshot> {
    let Ok(jail) = WorkspaceJail::new(repo_root) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for raw in files {
        let rel = raw.trim().replace('\\', "/");
        if rel.is_empty() {
            continue;
        }
        let Ok(resolved) = jail.resolve(Path::new(&rel)) else {
            continue;
        };
        if let Ok(meta) = fs::symlink_metadata(&resolved) {
            if meta.file_type().is_symlink() || !meta.is_file() {
                continue;
            }
        } else {
            continue;
        }
        if let Ok(bytes) = fs::read(&resolved) {
            let sym_hint = symbols
                .iter()
                .find(|s| !s.trim().is_empty())
                .map(|s| redact_secrets_and_paths(s));
            out.push(CodeRefSnapshot {
                file_path: to_posix_rel(jail.root(), &resolved).unwrap_or(rel),
                symbol_qn: sym_hint,
                file_sha256: sha256_hex(&bytes),
            });
        }
    }
    out
}

pub fn format_pattern_entry_md(entry: &VaultPatternEntry) -> Result<String, VaultError> {
    let clean = entry.to_redacted();
    let fm = PatternFrontmatter {
        id: clean.id,
        kind: clean.kind,
        title: clean.title,
        harness_id: clean.harness_id,
        session_id: clean.session_id,
        repo_id: clean.repo_id,
        git_sha: clean.git_sha,
        branch: clean.branch,
        worktree_id: clean.worktree_id,
        status: clean.status,
        valid_from_sha: clean.valid_from_sha,
        valid_to_sha: clean.valid_to_sha,
        superseded_by: clean.superseded_by,
        tags: clean.tags,
        touched_files: clean.touched_files,
        touched_symbols: clean.touched_symbols,
        code_refs: clean.code_refs,
        native_artifact_refs: clean.native_artifact_refs,
        updated_at: clean.updated_at,
        summary: clean.summary,
    };
    let yaml = serde_saphyr::to_string(&fm)?;
    let yaml_body = yaml.strip_prefix("---\n").unwrap_or(&yaml);
    let yaml_trimmed = yaml_body.trim_end_matches('\n');
    Ok(format!(
        "---\n{yaml_trimmed}\n---\n\n{}\n",
        clean.body.trim_end_matches('\n')
    ))
}

pub fn parse_pattern_entry_md(content: &str) -> Result<VaultPatternEntry, VaultError> {
    let normalized = content.replace("\r\n", "\n");
    let rest = normalized
        .strip_prefix("---\n")
        .ok_or_else(|| VaultError::InvalidFormat("missing YAML frontmatter opening ---".into()))?;
    let (yaml_str, body_raw) = if let Some(idx) = rest.find("\n---\n") {
        (&rest[..idx], &rest[idx + 5..])
    } else if let Some(stripped) = rest.strip_suffix("\n---") {
        (stripped, "")
    } else {
        return Err(VaultError::InvalidFormat(
            "missing YAML frontmatter closing ---".into(),
        ));
    };

    let fm: PatternFrontmatter = serde_saphyr::from_str(yaml_str)?;
    let body = body_raw
        .strip_prefix('\n')
        .unwrap_or(body_raw)
        .trim_end_matches('\n');
    Ok(VaultPatternEntry {
        id: fm.id,
        kind: fm.kind,
        title: fm.title,
        harness_id: fm.harness_id,
        session_id: fm.session_id,
        repo_id: fm.repo_id,
        git_sha: fm.git_sha,
        branch: fm.branch,
        worktree_id: fm.worktree_id,
        status: fm.status,
        valid_from_sha: fm.valid_from_sha,
        valid_to_sha: fm.valid_to_sha,
        superseded_by: fm.superseded_by,
        tags: fm.tags,
        touched_files: fm.touched_files,
        touched_symbols: fm.touched_symbols,
        code_refs: fm.code_refs,
        native_artifact_refs: fm.native_artifact_refs,
        updated_at: fm.updated_at,
        summary: fm.summary,
        body: body.to_string(),
    })
}

/// Publishes a secret-redacted pattern entry atomically into its canonical Layer-1 directory.
pub fn publish_pattern_entry(
    vault_root: &Path,
    entry: &VaultPatternEntry,
) -> Result<PathBuf, VaultError> {
    validate_safe_id("pattern_id", &entry.id)?;
    validate_safe_id("harness_id", &entry.harness_id)?;
    if !entry.session_id.is_empty() {
        validate_safe_id("session_id", &entry.session_id)?;
    }

    let jail = ensure_vault_root(vault_root)?;
    let _lock = acquire_vault_lock(&jail)?;

    let rel = entry.rel_path();
    let target_path = ensure_no_symlink_child(&jail, &rel)?;
    let md = format_pattern_entry_md(entry)?;
    atomic_write_bytes(&target_path, md.as_bytes())?;
    Ok(target_path)
}

/// Atomically marks an older `Decision` or `Checkpoint` as `superseded` with bi-temporal `valid_to_sha` & `superseded_by`.
pub fn supersede_pattern_entry(
    vault_root: &Path,
    kind: VaultPatternKind,
    harness_id: Option<&str>,
    old_id: &str,
    new_id: &str,
    valid_to_sha: &str,
) -> Result<bool, VaultError> {
    validate_safe_id("pattern_id", old_id)?;
    validate_safe_id("pattern_id", new_id)?;
    let rel = match kind {
        VaultPatternKind::Checkpoint => {
            let h = harness_id.ok_or_else(|| {
                VaultError::InvalidId("checkpoint supersede requires harness_id".into())
            })?;
            validate_safe_id("harness_id", h)?;
            PathBuf::from(kind.dir_name())
                .join(h)
                .join(format!("{old_id}.md"))
        }
        _ => PathBuf::from(kind.dir_name()).join(format!("{old_id}.md")),
    };

    let Some(jail) = open_existing_vault_root(vault_root)? else {
        return Ok(false);
    };
    let _lock = acquire_vault_lock(&jail)?;
    let target = ensure_no_symlink_child(&jail, &rel)?;
    if !target.is_file() {
        return Ok(false);
    }
    let raw = fs::read_to_string(&target)?;
    let mut entry = parse_pattern_entry_md(&raw)?;
    entry.status = "superseded".to_string();
    entry.superseded_by = Some(new_id.to_string());
    if !valid_to_sha.trim().is_empty() {
        entry.valid_to_sha = Some(valid_to_sha.trim().to_string());
    }
    let md = format_pattern_entry_md(&entry)?;
    atomic_write_bytes(&target, md.as_bytes())?;
    Ok(true)
}

/// Reads and IDPI-wraps a single Layer-1 pattern entry.
pub fn read_pattern_entry(
    vault_root: &Path,
    kind: VaultPatternKind,
    harness_id: Option<&str>,
    id: &str,
) -> Result<ProvenanceEnvelope<VaultPatternEntry>, VaultError> {
    validate_safe_id("pattern_id", id)?;
    let rel = match kind {
        VaultPatternKind::Checkpoint => {
            let h = harness_id.ok_or_else(|| {
                VaultError::InvalidId("checkpoint read requires harness_id".into())
            })?;
            validate_safe_id("harness_id", h)?;
            PathBuf::from(kind.dir_name()).join(h).join(format!("{id}.md"))
        }
        _ => PathBuf::from(kind.dir_name()).join(format!("{id}.md")),
    };

    let jail = open_existing_vault_root(vault_root)?
        .ok_or_else(|| VaultError::NotFound(format!("vault_root {}", vault_root.display())))?;
    let target = ensure_no_symlink_child(&jail, &rel)?;
    if !target.exists() {
        return Err(VaultError::NotFound(format!(
            "pattern {}/{id}",
            kind.as_str()
        )));
    }
    let raw = fs::read_to_string(&target)?;
    let mut entry = parse_pattern_entry_md(&raw)?;
    entry.title = scrub_and_cap_text(&entry.title, MAX_INLINE_TEXT_CHARS);
    entry.summary = scrub_and_cap_text(&entry.summary, MAX_INLINE_TEXT_CHARS);
    entry.body = scrub_and_cap_text(&entry.body, MAX_INLINE_TEXT_CHARS);
    entry.tags = entry
        .tags
        .iter()
        .map(|t| redact_secrets_and_paths(t))
        .collect();
    entry.touched_files = entry
        .touched_files
        .iter()
        .map(|f| redact_secrets_and_paths(f))
        .collect();
    entry.touched_symbols = entry
        .touched_symbols
        .iter()
        .map(|s| redact_secrets_and_paths(s))
        .collect();

    let prov = format!("vault:pattern:{}:{}", kind.as_str(), rel.to_string_lossy());
    Ok(ProvenanceEnvelope::wrap(
        prov,
        entry.harness_id.clone(),
        entry.session_id.clone(),
        entry.worktree_id.clone(),
        entry.updated_at.clone(),
        entry,
    ))
}

fn collect_md_files_in_dir(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), VaultError> {
    if !dir.is_dir() {
        return Ok(());
    }
    if fs::symlink_metadata(dir)?.file_type().is_symlink() {
        return Err(VaultError::PathEscape(format!(
            "symlinked pattern dir rejected: {}",
            dir.display()
        )));
    }
    let mut entries: Vec<PathBuf> = Vec::new();
    for item in fs::read_dir(dir)? {
        entries.push(item?.path());
    }
    entries.sort();
    for path in entries {
        let meta = fs::symlink_metadata(&path)?;
        if meta.file_type().is_symlink() || pg_core::is_hardlinked_regular_file(&meta) {
            return Err(VaultError::PathEscape(format!(
                "symlinked or hardlinked pattern file rejected: {}",
                path.display()
            )));
        }
        if meta.is_dir() {
            collect_md_files_in_dir(&path, out)?;
        } else if meta.is_file() && path.extension().and_then(|s| s.to_str()) == Some("md") {
            out.push(path);
        }
    }
    Ok(())
}

/// Lists all Layer-1 pattern entries (optionally filtered by `kind`), sorted deterministically.
pub fn list_pattern_entries(
    vault_root: &Path,
    kind_filter: Option<VaultPatternKind>,
) -> Result<Vec<VaultPatternEntry>, VaultError> {
    let Some(jail) = open_existing_vault_root(vault_root)? else {
        return Ok(Vec::new());
    };
    list_pattern_entries_in_jail(&jail, kind_filter)
}

pub(crate) fn list_pattern_entries_in_jail(
    jail: &WorkspaceJail,
    kind_filter: Option<VaultPatternKind>,
) -> Result<Vec<VaultPatternEntry>, VaultError> {
    let mut out = Vec::new();
    let kinds: Vec<VaultPatternKind> = match kind_filter {
        Some(k) => vec![k],
        None => VaultPatternKind::all().to_vec(),
    };

    for kind in kinds {
        let dir = ensure_no_symlink_child(jail, Path::new(kind.dir_name()))?;
        let mut files = Vec::new();
        collect_md_files_in_dir(&dir, &mut files)?;
        for file in files {
            let raw = fs::read_to_string(&file)?;
            let Ok(entry) = parse_pattern_entry_md(&raw) else {
                continue;
            };
            if validate_safe_id("pattern_id", &entry.id).is_err()
                || validate_safe_id("harness_id", &entry.harness_id).is_err()
            {
                continue;
            }
            out.push(entry.to_redacted());
        }
    }

    out.sort_by(|a, b| {
        b.updated_at
            .cmp(&a.updated_at)
            .then_with(|| a.kind.cmp(&b.kind))
            .then_with(|| a.id.cmp(&b.id))
    });
    Ok(out)
}

pub(crate) fn scan_pattern_docs(jail: &WorkspaceJail) -> Result<Vec<ScannedVaultDoc>, VaultError> {
    let mut docs = Vec::new();
    for kind in VaultPatternKind::all() {
        let dir = ensure_no_symlink_child(jail, Path::new(kind.dir_name()))?;
        let mut files = Vec::new();
        collect_md_files_in_dir(&dir, &mut files)?;
        for file in files {
            let raw_bytes = fs::read(&file)?;
            let raw_text = String::from_utf8_lossy(&raw_bytes);
            let Ok(entry) = parse_pattern_entry_md(&raw_text) else {
                continue;
            };
            if validate_safe_id("pattern_id", &entry.id).is_err()
                || validate_safe_id("harness_id", &entry.harness_id).is_err()
            {
                continue;
            }
            let rel = to_posix_rel(jail.root(), &file)?;
            let mut touched_files = entry.touched_files.clone();
            for cr in &entry.code_refs {
                if !touched_files.contains(&cr.file_path) {
                    touched_files.push(cr.file_path.clone());
                }
            }
            let mut touched_symbols = entry.touched_symbols.clone();
            for cr in &entry.code_refs {
                if let Some(ref sym) = cr.symbol_qn {
                    if !touched_symbols.contains(sym) {
                        touched_symbols.push(sym.clone());
                    }
                }
            }
            let title = if entry.title.trim().is_empty() {
                format!("{}:{}", entry.kind.as_str(), entry.id)
            } else {
                redact_secrets_and_paths(&entry.title)
            };
            let doc_id = match entry.kind {
                VaultPatternKind::Checkpoint => {
                    format!("checkpoint:{}:{}", entry.harness_id, entry.id)
                }
                other => format!("{}:{}", other.as_str(), entry.id),
            };
            docs.push(ScannedVaultDoc {
                doc_id,
                kind: entry.kind.as_str().to_string(),
                harness_id: entry.harness_id,
                session_id: entry.session_id,
                branch: redact_secrets_and_paths(&entry.branch),
                worktree_id: redact_secrets_and_paths(&entry.worktree_id),
                story_id: String::new(),
                file_path: rel,
                sha256: sha256_hex(&raw_bytes),
                updated_at: redact_secrets_and_paths(&entry.updated_at),
                title,
                body_md: redact_secrets_and_paths(&raw_text),
                touched_files: touched_files
                    .into_iter()
                    .map(|s| redact_secrets_and_paths(&s))
                    .collect(),
                touched_symbols: touched_symbols
                    .into_iter()
                    .map(|s| redact_secrets_and_paths(&s))
                    .collect(),
                annotations: entry
                    .tags
                    .iter()
                    .map(|s| redact_secrets_and_paths(s))
                    .collect(),
                tags: entry
                    .tags
                    .into_iter()
                    .map(|s| redact_secrets_and_paths(&s))
                    .collect(),
            });
        }
    }
    Ok(docs)
}
