use crate::patterns::CodeRefSnapshot;
use crate::portable::{cap_write_time_text, ensure_idpi_fence, WRITE_TIME_CAPSULE_MAX_CHARS};
use crate::provenance::{scrub_and_cap_text, ProvenanceEnvelope, MAX_INLINE_TEXT_CHARS};
use crate::VaultError;
use pg_core::{is_hardlinked_regular_file, redact_secrets_and_paths, sha256_hex, WorkspaceJail};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashSet};
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static TMP_COUNTER: AtomicU64 = AtomicU64::new(1);

fn default_capsule_schema_version() -> u32 {
    2
}

fn default_true() -> bool {
    true
}

/// YAML frontmatter + Markdown body for a Layer 1 session capsule (`sessions/<harness_id>/<session_id>.md`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionCapsule {
    #[serde(default = "default_capsule_schema_version")]
    pub schema_version: u32,
    pub session_id: String,
    pub harness_id: String,
    #[serde(default)]
    pub repo_id: String,
    #[serde(default)]
    pub git_sha: String,
    #[serde(default)]
    pub valid_from_sha: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub superseded_by: Option<String>,
    #[serde(default)]
    pub branch: String,
    #[serde(default)]
    pub worktree_id: String,
    #[serde(default)]
    pub story_id: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub touched_files: Vec<String>,
    #[serde(default)]
    pub touched_symbols: Vec<String>,
    #[serde(default)]
    pub annotations: Vec<String>,
    #[serde(default)]
    pub code_refs: Vec<CodeRefSnapshot>,
    #[serde(default)]
    pub truncated: bool,
    #[serde(default = "default_true")]
    pub untrusted_data: bool,
    pub updated_at: String,
    #[serde(default)]
    pub summary: String,
    #[serde(skip)]
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct SessionFrontmatter {
    #[serde(default = "default_capsule_schema_version")]
    schema_version: u32,
    session_id: String,
    harness_id: String,
    #[serde(default)]
    repo_id: String,
    #[serde(default)]
    git_sha: String,
    #[serde(default)]
    valid_from_sha: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    superseded_by: Option<String>,
    #[serde(default)]
    branch: String,
    #[serde(default)]
    worktree_id: String,
    #[serde(default)]
    story_id: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    touched_files: Vec<String>,
    #[serde(default)]
    touched_symbols: Vec<String>,
    #[serde(default)]
    annotations: Vec<String>,
    #[serde(default)]
    code_refs: Vec<CodeRefSnapshot>,
    #[serde(default)]
    truncated: bool,
    #[serde(default = "default_true")]
    untrusted_data: bool,
    updated_at: String,
    #[serde(default)]
    summary: String,
}

impl SessionCapsule {
    fn to_redacted(&self) -> Self {
        let (summary_capped, sum_trunc) = cap_write_time_text(&self.summary, 1_000);
        let (body_capped, body_trunc) =
            cap_write_time_text(&self.body, WRITE_TIME_CAPSULE_MAX_CHARS);
        let fenced_body = ensure_idpi_fence(&body_capped);
        Self {
            schema_version: if self.schema_version == 0 {
                default_capsule_schema_version()
            } else {
                self.schema_version
            },
            session_id: self.session_id.clone(),
            harness_id: self.harness_id.clone(),
            repo_id: redact_secrets_and_paths(&self.repo_id),
            git_sha: redact_secrets_and_paths(&self.git_sha),
            valid_from_sha: redact_secrets_and_paths(&self.valid_from_sha),
            superseded_by: self
                .superseded_by
                .as_deref()
                .map(redact_secrets_and_paths),
            branch: redact_secrets_and_paths(&self.branch),
            worktree_id: redact_secrets_and_paths(&self.worktree_id),
            story_id: redact_secrets_and_paths(&self.story_id),
            tags: self
                .tags
                .iter()
                .map(|s| redact_secrets_and_paths(s))
                .collect(),
            touched_files: self
                .touched_files
                .iter()
                .map(|s| redact_secrets_and_paths(s))
                .collect(),
            touched_symbols: self
                .touched_symbols
                .iter()
                .map(|s| redact_secrets_and_paths(s))
                .collect(),
            annotations: self
                .annotations
                .iter()
                .map(|s| redact_secrets_and_paths(s))
                .collect(),
            code_refs: self
                .code_refs
                .iter()
                .map(|cr| CodeRefSnapshot {
                    file_path: redact_secrets_and_paths(&cr.file_path),
                    symbol_qn: cr.symbol_qn.as_deref().map(redact_secrets_and_paths),
                    file_sha256: cr.file_sha256.clone(),
                })
                .collect(),
            truncated: self.truncated || sum_trunc || body_trunc,
            untrusted_data: true,
            updated_at: redact_secrets_and_paths(&self.updated_at),
            summary: summary_capped,
            body: fenced_body,
        }
    }
}

fn default_lease_ttl_secs() -> u64 {
    crate::events::DEFAULT_LEASE_TTL_SECS
}

/// Active path/symbol TTL lease recorded in `vault-sessions.json` (`[@entity:SymbolLease]`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PathClaim {
    pub harness_id: String,
    pub session_id: String,
    #[serde(default)]
    pub worktree_id: String,
    #[serde(default)]
    pub paths: Vec<String>,
    #[serde(default)]
    pub symbols: Vec<String>,
    #[serde(default = "default_lease_ttl_secs")]
    pub ttl_secs: u64,
    #[serde(default)]
    pub expires_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_pid: Option<u32>,
    pub claimed_at: String,
}

/// Cross-session 1-hop blast-radius overlap warning computed against active symbol leases.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlastRadiusWarning {
    pub other_harness: String,
    pub other_session: String,
    pub other_worktree: String,
    pub overlap_kind: String,
    pub source_symbol: String,
    pub target_symbol: String,
    pub edge_type: String,
    pub summary: String,
}

fn is_claim_expired(claim: &PathClaim, now_epoch: u64) -> bool {
    if claim.expires_at.trim().is_empty() {
        // Legacy pre-E12 claims without expires_at are bounded by claimed_at + MAX_LEASE_TTL_SECS.
        return match crate::events::parse_rfc3339_epoch_secs(&claim.claimed_at) {
            Some(claimed_epoch) => {
                claimed_epoch.saturating_add(crate::events::MAX_LEASE_TTL_SECS) <= now_epoch
            }
            None => true,
        };
    }
    match crate::events::parse_rfc3339_epoch_secs(&claim.expires_at) {
        Some(exp) => exp <= now_epoch,
        None => true,
    }
}

fn resolve_claim_expires_at(
    now_epoch: u64,
    ttl_secs: u64,
    explicit_expires: &str,
) -> Result<String, VaultError> {
    let max_exp = now_epoch.saturating_add(crate::events::MAX_LEASE_TTL_SECS);
    if !explicit_expires.trim().is_empty() {
        let parsed = crate::events::parse_rfc3339_epoch_secs(explicit_expires).ok_or_else(|| {
            VaultError::InvalidFormat(format!("invalid RFC3339 expires_at: {explicit_expires}"))
        })?;
        let clamped = parsed.clamp(now_epoch, max_exp);
        return Ok(crate::events::format_epoch_secs_rfc3339(clamped));
    }
    Ok(crate::events::format_epoch_secs_rfc3339(
        now_epoch.saturating_add(ttl_secs).min(max_exp),
    ))
}

/// Pure, acyclic overlap detector comparing `touched_symbols` and their graph neighbors
/// (`(source_qn, neighbor_qn, edge_type)`) against another session's active leases.
pub fn detect_lease_blast_radius_overlaps(
    active_claims: &[PathClaim],
    actor_harness: &str,
    actor_session: &str,
    touched_symbols: &[String],
    neighbor_map: &[(String, String, String)],
) -> Vec<BlastRadiusWarning> {
    let now = crate::events::now_epoch_secs();
    let actor_syms: HashSet<&str> = touched_symbols
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    let mut warnings = Vec::new();
    let mut seen: HashSet<(String, String, String, String)> = HashSet::new();

    for claim in active_claims {
        if is_claim_expired(claim, now) {
            continue;
        }
        if claim.harness_id == actor_harness && claim.session_id == actor_session {
            continue;
        }
        let held_syms: HashSet<&str> = claim
            .symbols
            .iter()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();
        if held_syms.is_empty() {
            continue;
        }

        for sym in &actor_syms {
            if held_syms.contains(sym) {
                let key = (
                    claim.harness_id.clone(),
                    claim.session_id.clone(),
                    (*sym).to_string(),
                    (*sym).to_string(),
                );
                if seen.insert(key) {
                    warnings.push(BlastRadiusWarning {
                        other_harness: claim.harness_id.clone(),
                        other_session: claim.session_id.clone(),
                        other_worktree: claim.worktree_id.clone(),
                        overlap_kind: "shared_symbol".to_string(),
                        source_symbol: (*sym).to_string(),
                        target_symbol: (*sym).to_string(),
                        edge_type: "EXACT".to_string(),
                        summary: format!(
                            "symbol `{sym}` overlaps active lease held by {}/{}",
                            claim.harness_id, claim.session_id
                        ),
                    });
                }
            }
        }

        for (src, nbr, edge_type) in neighbor_map {
            let s_trim = src.trim();
            let n_trim = nbr.trim();
            if actor_syms.contains(s_trim) && held_syms.contains(n_trim) {
                let key = (
                    claim.harness_id.clone(),
                    claim.session_id.clone(),
                    s_trim.to_string(),
                    n_trim.to_string(),
                );
                if seen.insert(key) {
                    warnings.push(BlastRadiusWarning {
                        other_harness: claim.harness_id.clone(),
                        other_session: claim.session_id.clone(),
                        other_worktree: claim.worktree_id.clone(),
                        overlap_kind: "1hop_neighbor".to_string(),
                        source_symbol: s_trim.to_string(),
                        target_symbol: n_trim.to_string(),
                        edge_type: edge_type.clone(),
                        summary: format!(
                            "`{s_trim}` --{edge_type}--> `{n_trim}` overlaps active lease held by {}/{}",
                            claim.harness_id, claim.session_id
                        ),
                    });
                }
            }
        }
    }
    warnings
}

/// Root document stored in `vault-sessions.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultSessionsState {
    #[serde(default)]
    pub claims: Vec<PathClaim>,
}

/// Handoff lifecycle states (`open -> accepted -> completed | archived`, `completed -> archived`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HandoffStatus {
    Open,
    Accepted,
    Completed,
    Archived,
}

impl HandoffStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Accepted => "accepted",
            Self::Completed => "completed",
            Self::Archived => "archived",
        }
    }

    pub fn can_transition_to(self, next: Self) -> bool {
        matches!(
            (self, next),
            (Self::Open, Self::Accepted)
                | (Self::Accepted, Self::Completed)
                | (Self::Accepted, Self::Archived)
                | (Self::Completed, Self::Archived)
        )
    }
}

/// Cross-harness handoff item stored in `handoff-queue.jsonl`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandoffRecord {
    pub handoff_id: String,
    pub from_harness: String,
    pub from_session: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_harness: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_session: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub correlation_id: Option<String>,
    #[serde(default)]
    pub hop_count: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_capsule_id: Option<String>,
    #[serde(default)]
    pub branch: String,
    #[serde(default)]
    pub worktree_id: String,
    #[serde(default)]
    pub story_id: String,
    pub title: String,
    pub summary: String,
    pub status: HandoffStatus,
    #[serde(default)]
    pub touched_files: Vec<String>,
    #[serde(default)]
    pub touched_symbols: Vec<String>,
    #[serde(default)]
    pub annotations: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl HandoffRecord {
    fn to_redacted(&self) -> Self {
        Self {
            handoff_id: self.handoff_id.clone(),
            from_harness: self.from_harness.clone(),
            from_session: self.from_session.clone(),
            to_harness: self
                .to_harness
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string),
            to_session: self
                .to_session
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string),
            correlation_id: self
                .correlation_id
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(redact_secrets_and_paths),
            hop_count: self.hop_count,
            idempotency_key: self
                .idempotency_key
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|k| {
                    let is_digest = k
                        .strip_prefix("sha256:")
                        .is_some_and(|hex| hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()));
                    if is_digest {
                        k.to_string()
                    } else {
                        format!("sha256:{}", sha256_hex(k.as_bytes()))
                    }
                }),
            result_capsule_id: self
                .result_capsule_id
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(redact_secrets_and_paths),
            branch: redact_secrets_and_paths(&self.branch),
            worktree_id: redact_secrets_and_paths(&self.worktree_id),
            story_id: redact_secrets_and_paths(&self.story_id),
            title: redact_secrets_and_paths(&self.title),
            summary: redact_secrets_and_paths(&self.summary),
            status: self.status,
            touched_files: self
                .touched_files
                .iter()
                .map(|s| redact_secrets_and_paths(s))
                .collect(),
            touched_symbols: self
                .touched_symbols
                .iter()
                .map(|s| redact_secrets_and_paths(s))
                .collect(),
            annotations: self
                .annotations
                .iter()
                .map(|s| redact_secrets_and_paths(s))
                .collect(),
            created_at: redact_secrets_and_paths(&self.created_at),
            updated_at: redact_secrets_and_paths(&self.updated_at),
        }
    }
}

/// Append-only audit event stored in `timeline.jsonl`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimelineEvent {
    pub event_type: String,
    pub harness_id: String,
    pub session_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handoff_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<HandoffStatus>,
    pub summary: String,
    pub timestamp: String,
}

/// Normalized Layer 1 document scanned from `sessions/**/*.md` or `handoff-queue.jsonl`.
#[derive(Debug, Clone)]
pub(crate) struct ScannedVaultDoc {
    pub doc_id: String,
    pub kind: String,
    pub harness_id: String,
    pub session_id: String,
    pub branch: String,
    pub worktree_id: String,
    pub story_id: String,
    pub file_path: String,
    pub sha256: String,
    pub updated_at: String,
    pub title: String,
    pub body_md: String,
    pub touched_files: Vec<String>,
    pub touched_symbols: Vec<String>,
    pub annotations: Vec<String>,
    pub tags: Vec<String>,
}

/// Validates an identifier used inside Vault file paths (`harness_id`, `session_id`, `handoff_id`).
pub fn validate_safe_id(kind: &str, id: &str) -> Result<(), VaultError> {
    if id.is_empty()
        || id.len() > 128
        || id == "."
        || id == ".."
        || id.starts_with('.')
        || id.contains("..")
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
    {
        return Err(VaultError::InvalidId(format!("{kind}: {id:?}")));
    }
    Ok(())
}

fn validate_claim_path(raw: &str) -> Result<String, VaultError> {
    if raw.is_empty() || raw.contains('\0') {
        return Err(VaultError::PathEscape(raw.to_string()));
    }
    let normalized = raw.replace('\\', "/");
    let p = Path::new(&normalized);
    if p.is_absolute()
        || (normalized.len() >= 2
            && normalized.as_bytes()[0].is_ascii_alphabetic()
            && normalized.as_bytes()[1] == b':')
    {
        return Err(VaultError::PathEscape(raw.to_string()));
    }
    let mut parts: Vec<String> = Vec::new();
    for comp in p.components() {
        match comp {
            Component::Normal(seg) => parts.push(seg.to_string_lossy().into_owned()),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(VaultError::PathEscape(raw.to_string()));
            }
        }
    }
    if parts.is_empty() {
        return Err(VaultError::PathEscape(raw.to_string()));
    }
    Ok(redact_secrets_and_paths(&parts.join("/")))
}

fn reject_symlink_or_parent_dir(path: &Path) -> Result<(), VaultError> {
    for comp in path.components() {
        if matches!(comp, Component::ParentDir) {
            return Err(VaultError::PathEscape(path.display().to_string()));
        }
    }
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if meta.file_type().is_symlink() {
                return Err(VaultError::PathEscape(format!(
                    "symlinked vault path rejected: {}",
                    path.display()
                )));
            }
        }
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(VaultError::Io(e)),
    }
    Ok(())
}

pub(crate) fn ensure_vault_root(vault_root: &Path) -> Result<WorkspaceJail, VaultError> {
    reject_symlink_or_parent_dir(vault_root)?;
    if let Ok(meta) = fs::symlink_metadata(vault_root) {
        if !meta.is_dir() {
            return Err(VaultError::PathEscape(format!(
                "vault root is not a directory: {}",
                vault_root.display()
            )));
        }
    }
    fs::create_dir_all(vault_root)?;
    reject_symlink_or_parent_dir(vault_root)?;
    Ok(WorkspaceJail::new(vault_root)?)
}

pub(crate) fn open_existing_vault_root(
    vault_root: &Path,
) -> Result<Option<WorkspaceJail>, VaultError> {
    reject_symlink_or_parent_dir(vault_root)?;
    match fs::symlink_metadata(vault_root) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(VaultError::Io(e)),
        Ok(meta) => {
            if meta.file_type().is_symlink() || !meta.is_dir() {
                return Err(VaultError::PathEscape(format!(
                    "invalid vault root: {}",
                    vault_root.display()
                )));
            }
            Ok(Some(WorkspaceJail::new(vault_root)?))
        }
    }
}

pub(crate) fn ensure_no_symlink_child(
    jail: &WorkspaceJail,
    rel: &Path,
) -> Result<PathBuf, VaultError> {
    let mut cur = jail.root().to_path_buf();
    for comp in rel.components() {
        match comp {
            Component::Normal(seg) => {
                cur.push(seg);
                match fs::symlink_metadata(&cur) {
                    Ok(meta) if meta.file_type().is_symlink() => {
                        return Err(VaultError::PathEscape(format!(
                            "symlinked path inside vault rejected: {}",
                            cur.display()
                        )));
                    }
                    Ok(meta) if pg_core::is_hardlinked_regular_file(&meta) => {
                        return Err(VaultError::PathEscape(format!(
                            "hardlinked file inside vault rejected: {}",
                            cur.display()
                        )));
                    }
                    Ok(_) => {}
                    Err(e) if e.kind() == ErrorKind::NotFound => {}
                    Err(e) => return Err(VaultError::Io(e)),
                }
            }
            Component::CurDir => {}
            _ => {
                return Err(VaultError::PathEscape(rel.display().to_string()));
            }
        }
    }
    Ok(jail.resolve(rel)?)
}

pub(crate) fn acquire_vault_lock(jail: &WorkspaceJail) -> Result<File, VaultError> {
    let lock_path = ensure_no_symlink_child(jail, Path::new(".vault.lock"))?;
    let mut opts = OpenOptions::new();
    opts.create(true).read(true).write(true).truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600)
            .custom_flags(pg_core::portable_io::unix_o_nofollow_flag());
    }
    let lock_file = opts.open(&lock_path)?;
    let lock_meta = lock_file.metadata()?;
    if !lock_meta.is_file() || is_hardlinked_regular_file(&lock_meta) {
        return Err(VaultError::PathEscape(format!(
            "refusing to lock non-regular or hardlinked file: {}",
            lock_path.display()
        )));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        lock_file.set_permissions(fs::Permissions::from_mode(0o600))?;
    }
    lock_file.lock()?;
    Ok(lock_file)
}

fn read_regular_nofollow_text(path: &Path) -> Result<String, VaultError> {
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(pg_core::portable_io::unix_o_nofollow_flag());
    }
    let mut file = opts.open(path)?;
    let fmeta = file.metadata()?;
    if !fmeta.is_file() || is_hardlinked_regular_file(&fmeta) {
        return Err(VaultError::PathEscape(format!(
            "refusing to read non-regular or hardlinked file: {}",
            path.display()
        )));
    }
    let mut text = String::new();
    file.read_to_string(&mut text)?;
    Ok(text)
}

pub(crate) fn atomic_write_bytes(target_path: &Path, bytes: &[u8]) -> Result<(), VaultError> {
    if let Ok(meta) = fs::symlink_metadata(target_path) {
        if meta.file_type().is_symlink() || pg_core::is_hardlinked_regular_file(&meta) {
            return Err(VaultError::PathEscape(format!(
                "refusing to overwrite symlink or hardlink: {}",
                target_path.display()
            )));
        }
    }
    let parent = target_path.parent().ok_or_else(|| {
        VaultError::PathEscape(format!("missing parent for {}", target_path.display()))
    })?;
    fs::create_dir_all(parent)?;

    let seq = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp_name = format!(".pg-vault-tmp-{}-{seq}", std::process::id());
    let tmp_path = parent.join(tmp_name);

    let write_res = (|| -> Result<(), VaultError> {
        let mut opts = OpenOptions::new();
        opts.create_new(true).write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600)
                .custom_flags(pg_core::portable_io::unix_o_nofollow_flag());
        }
        let mut f = opts.open(&tmp_path)?;
        f.write_all(bytes)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            f.set_permissions(fs::Permissions::from_mode(0o600))?;
        }
        f.sync_all()?;
        Ok(())
    })();

    if let Err(err) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(err);
    }

    if let Ok(meta) = fs::symlink_metadata(target_path) {
        if meta.file_type().is_symlink() || pg_core::is_hardlinked_regular_file(&meta) {
            let _ = fs::remove_file(&tmp_path);
            return Err(VaultError::PathEscape(format!(
                "refusing to overwrite symlink or hardlink: {}",
                target_path.display()
            )));
        }
    }

    if let Err(err) = fs::rename(&tmp_path, target_path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(VaultError::Io(err));
    }
    #[cfg(unix)]
    {
        if let Ok(dir) = File::open(parent) {
            let _ = dir.sync_all();
        }
    }
    Ok(())
}

/// Formats a `SessionCapsule` as canonical YAML-frontmatter + Markdown body after redaction.
pub fn format_session_capsule_md(capsule: &SessionCapsule) -> Result<String, VaultError> {
    let clean = capsule.to_redacted();
    let fm = SessionFrontmatter {
        schema_version: clean.schema_version,
        session_id: clean.session_id,
        harness_id: clean.harness_id,
        repo_id: clean.repo_id,
        git_sha: clean.git_sha,
        valid_from_sha: clean.valid_from_sha,
        superseded_by: clean.superseded_by,
        branch: clean.branch,
        worktree_id: clean.worktree_id,
        story_id: clean.story_id,
        tags: clean.tags,
        touched_files: clean.touched_files,
        touched_symbols: clean.touched_symbols,
        annotations: clean.annotations,
        code_refs: clean.code_refs,
        truncated: clean.truncated,
        untrusted_data: true,
        updated_at: clean.updated_at,
        summary: clean.summary,
    };
    let yaml = serde_saphyr::to_string(&fm)?;
    let yaml_body = yaml.strip_prefix("---\n").unwrap_or(&yaml);
    let yaml_trimmed = yaml_body.trim_end_matches('\n');
    Ok(format!("---\n{yaml_trimmed}\n---\n\n{}\n", clean.body.trim_end_matches('\n')))
}

/// Parses a Layer 1 Markdown session capsule with YAML frontmatter.
pub fn parse_session_capsule_md(content: &str) -> Result<SessionCapsule, VaultError> {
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

    let fm: SessionFrontmatter = serde_saphyr::from_str(yaml_str)?;
    let body = body_raw.strip_prefix('\n').unwrap_or(body_raw).trim_end_matches('\n');
    Ok(SessionCapsule {
        schema_version: fm.schema_version,
        session_id: fm.session_id,
        harness_id: fm.harness_id,
        repo_id: fm.repo_id,
        git_sha: fm.git_sha,
        valid_from_sha: fm.valid_from_sha,
        superseded_by: fm.superseded_by,
        branch: fm.branch,
        worktree_id: fm.worktree_id,
        story_id: fm.story_id,
        tags: fm.tags,
        touched_files: fm.touched_files,
        touched_symbols: fm.touched_symbols,
        annotations: fm.annotations,
        code_refs: fm.code_refs,
        truncated: fm.truncated,
        untrusted_data: true,
        updated_at: fm.updated_at,
        summary: fm.summary,
        body: body.to_string(),
    })
}

/// Publishes a secret-redacted `SessionCapsule` atomically to
/// `<vault_root>/sessions/<harness_id>/<session_id>.md` under exclusive `File::lock()`.
pub fn publish_session_capsule(
    vault_root: &Path,
    capsule: &SessionCapsule,
) -> Result<PathBuf, VaultError> {
    validate_safe_id("harness_id", &capsule.harness_id)?;
    validate_safe_id("session_id", &capsule.session_id)?;

    let jail = ensure_vault_root(vault_root)?;
    let _lock = acquire_vault_lock(&jail)?;

    let rel = PathBuf::from("sessions")
        .join(&capsule.harness_id)
        .join(format!("{}.md", capsule.session_id));
    let target_path = ensure_no_symlink_child(&jail, &rel)?;

    let markdown = format_session_capsule_md(capsule)?;
    atomic_write_bytes(&target_path, markdown.as_bytes())?;
    Ok(target_path)
}

/// Reads and wraps a Layer 1 session capsule in an IDPI `ProvenanceEnvelope`.
pub fn read_session_capsule(
    vault_root: &Path,
    harness_id: &str,
    session_id: &str,
) -> Result<ProvenanceEnvelope<SessionCapsule>, VaultError> {
    validate_safe_id("harness_id", harness_id)?;
    validate_safe_id("session_id", session_id)?;

    let jail = open_existing_vault_root(vault_root)?
        .ok_or_else(|| VaultError::NotFound(format!("vault_root {}", vault_root.display())))?;
    let rel = PathBuf::from("sessions")
        .join(harness_id)
        .join(format!("{session_id}.md"));
    let target = ensure_no_symlink_child(&jail, &rel)?;
    if !target.exists() {
        return Err(VaultError::NotFound(format!(
            "session {harness_id}/{session_id}"
        )));
    }
    let raw = read_regular_nofollow_text(&target)?;
    let mut capsule = parse_session_capsule_md(&raw)?;
    capsule.summary = scrub_and_cap_text(&capsule.summary, MAX_INLINE_TEXT_CHARS);
    capsule.body = scrub_and_cap_text(&capsule.body, MAX_INLINE_TEXT_CHARS);

    let provenance = format!("vault:session_capsule:sessions/{harness_id}/{session_id}.md");
    Ok(ProvenanceEnvelope::wrap(
        provenance,
        capsule.harness_id.clone(),
        capsule.session_id.clone(),
        capsule.worktree_id.clone(),
        capsule.updated_at.clone(),
        capsule,
    ))
}

fn read_sessions_state_locked(jail: &WorkspaceJail) -> Result<VaultSessionsState, VaultError> {
    let path = ensure_no_symlink_child(jail, Path::new("vault-sessions.json"))?;
    if !path.exists() {
        return Ok(VaultSessionsState::default());
    }
    let text = read_regular_nofollow_text(&path)?;
    if text.trim().is_empty() {
        return Ok(VaultSessionsState::default());
    }
    Ok(serde_json::from_str(&text)?)
}

/// Reads current active (non-expired) path/symbol claims from `vault-sessions.json`.
pub fn read_vault_sessions(vault_root: &Path) -> Result<VaultSessionsState, VaultError> {
    let Some(jail) = open_existing_vault_root(vault_root)? else {
        return Ok(VaultSessionsState::default());
    };
    let mut state = read_sessions_state_locked(&jail)?;
    let now = crate::events::now_epoch_secs();
    state.claims.retain(|c| !is_claim_expired(c, now));
    Ok(state)
}

/// Claims repo-relative paths and/or qualified symbols in `vault-sessions.json` under exclusive
/// `File::lock()`, lazily pruning expired ghost leases and rejecting exact overlaps with
/// `VaultError::Conflict`.
pub fn claim_paths(
    vault_root: &Path,
    claim: &PathClaim,
) -> Result<VaultSessionsState, VaultError> {
    let (state, _) = claim_paths_and_detect_overlaps(vault_root, claim, &[], "", "", "")?;
    Ok(state)
}

/// Atomically claims paths/symbols, computes 1-hop blast-radius overlap warnings against prior
/// active leases, persists `vault-sessions.json`, and emits `LeaseClaimed` + optional
/// `BlastRadiusHit` events all inside a single exclusive `.vault.lock`.
pub fn claim_paths_and_detect_overlaps(
    vault_root: &Path,
    claim: &PathClaim,
    neighbor_map: &[(String, String, String)],
    repo_id: &str,
    branch: &str,
    git_sha: &str,
) -> Result<(VaultSessionsState, Vec<BlastRadiusWarning>), VaultError> {
    validate_safe_id("harness_id", &claim.harness_id)?;
    validate_safe_id("session_id", &claim.session_id)?;

    let mut clean_paths = Vec::with_capacity(claim.paths.len());
    for p in &claim.paths {
        clean_paths.push(validate_claim_path(p)?);
    }
    let clean_symbols: Vec<String> = claim
        .symbols
        .iter()
        .map(|s| redact_secrets_and_paths(s.trim()))
        .filter(|s| !s.is_empty())
        .collect();
    if clean_paths.is_empty() && clean_symbols.is_empty() {
        return Err(VaultError::InvalidFormat(
            "claim requires at least one path or symbol".into(),
        ));
    }
    let eff_ttl = crate::events::clamp_lease_ttl(claim.ttl_secs);
    let now = crate::events::now_epoch_secs();
    let clean_claimed_at = if claim.claimed_at.trim().is_empty() {
        crate::events::format_epoch_secs_rfc3339(now)
    } else {
        redact_secrets_and_paths(&claim.claimed_at)
    };
    let eff_expires_at = resolve_claim_expires_at(now, eff_ttl, &claim.expires_at)?;

    let jail = ensure_vault_root(vault_root)?;
    let _lock = acquire_vault_lock(&jail)?;

    let mut state = read_sessions_state_locked(&jail)?;
    state.claims.retain(|c| !is_claim_expired(c, now));

    let requested_paths: HashSet<&str> = clean_paths.iter().map(String::as_str).collect();
    let requested_syms: HashSet<&str> = clean_symbols.iter().map(String::as_str).collect();

    for existing in &state.claims {
        let same_owner =
            existing.harness_id == claim.harness_id && existing.session_id == claim.session_id;
        if same_owner {
            continue;
        }
        for held in &existing.paths {
            if requested_paths.contains(held.as_str()) {
                return Err(VaultError::Conflict(format!(
                    "path {held} already claimed by {}/{}",
                    existing.harness_id, existing.session_id
                )));
            }
        }
        for held_sym in &existing.symbols {
            if requested_syms.contains(held_sym.as_str()) {
                return Err(VaultError::Conflict(format!(
                    "symbol {held_sym} already claimed by {}/{}",
                    existing.harness_id, existing.session_id
                )));
            }
        }
    }

    let warnings = if !clean_symbols.is_empty() && !neighbor_map.is_empty() {
        detect_lease_blast_radius_overlaps(
            &state.claims,
            &claim.harness_id,
            &claim.session_id,
            &clean_symbols,
            neighbor_map,
        )
    } else {
        Vec::new()
    };

    if let Some(entry) = state
        .claims
        .iter_mut()
        .find(|c| c.harness_id == claim.harness_id && c.session_id == claim.session_id)
    {
        for p in &clean_paths {
            if !entry.paths.contains(p) {
                entry.paths.push(p.clone());
            }
        }
        for sym in &clean_symbols {
            if !entry.symbols.contains(sym) {
                entry.symbols.push(sym.clone());
            }
        }
        entry.worktree_id = redact_secrets_and_paths(&claim.worktree_id);
        entry.ttl_secs = eff_ttl;
        entry.expires_at = eff_expires_at.clone();
        entry.owner_pid = claim.owner_pid.or(entry.owner_pid);
        entry.claimed_at = clean_claimed_at.clone();
    } else {
        state.claims.push(PathClaim {
            harness_id: claim.harness_id.clone(),
            session_id: claim.session_id.clone(),
            worktree_id: redact_secrets_and_paths(&claim.worktree_id),
            paths: clean_paths.clone(),
            symbols: clean_symbols.clone(),
            ttl_secs: eff_ttl,
            expires_at: eff_expires_at.clone(),
            owner_pid: claim.owner_pid,
            claimed_at: clean_claimed_at.clone(),
        });
    }

    let target = ensure_no_symlink_child(&jail, Path::new("vault-sessions.json"))?;
    let json = serde_json::to_string_pretty(&state)?;
    atomic_write_bytes(&target, format!("{json}\n").as_bytes())?;

    let _ = crate::events::append_coordination_event_locked(
        &jail,
        &crate::events::NewGraphEvent {
            kind: crate::events::GraphEventKind::LeaseClaimed,
            repo_id: repo_id.to_string(),
            harness_id: claim.harness_id.clone(),
            session_id: claim.session_id.clone(),
            worktree_id: claim.worktree_id.clone(),
            branch: branch.to_string(),
            git_sha: git_sha.to_string(),
            correlation_id: format!("lease:{}:{}", claim.harness_id, claim.session_id),
            hop_count: 0,
            idempotency_key: None,
            summary: format!(
                "claimed {} path(s), {} symbol(s) (ttl={}s, expires={})",
                clean_paths.len(),
                clean_symbols.len(),
                eff_ttl,
                eff_expires_at
            ),
            touched_files: clean_paths.clone(),
            touched_symbols: clean_symbols.clone(),
            impacted_sessions: Vec::new(),
            related_id: None,
            created_at: clean_claimed_at.clone(),
        },
    )?;

    if !warnings.is_empty() {
        let impacted: Vec<String> = warnings
            .iter()
            .map(|w| format!("{}/{}", w.other_harness, w.other_session))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let _ = crate::events::append_coordination_event_locked(
            &jail,
            &crate::events::NewGraphEvent {
                kind: crate::events::GraphEventKind::BlastRadiusHit,
                repo_id: repo_id.to_string(),
                harness_id: claim.harness_id.clone(),
                session_id: claim.session_id.clone(),
                worktree_id: claim.worktree_id.clone(),
                branch: branch.to_string(),
                git_sha: git_sha.to_string(),
                correlation_id: format!("lease:{}:{}", claim.harness_id, claim.session_id),
                hop_count: 1,
                idempotency_key: None,
                summary: warnings[0].summary.clone(),
                touched_files: clean_paths,
                touched_symbols: clean_symbols,
                impacted_sessions: impacted,
                related_id: None,
                created_at: clean_claimed_at,
            },
        )?;
    }

    Ok((state, warnings))
}

/// Releases either specific `paths` or all claims (`paths = None`) held by `(harness_id, session_id)`.
pub fn release_paths(
    vault_root: &Path,
    harness_id: &str,
    session_id: &str,
    paths: Option<&[String]>,
) -> Result<VaultSessionsState, VaultError> {
    release_lease(vault_root, harness_id, session_id, paths, None)
}

/// Releases specific `paths` and/or `symbols`, or all leases when both filters are `None`.
pub fn release_lease(
    vault_root: &Path,
    harness_id: &str,
    session_id: &str,
    paths: Option<&[String]>,
    symbols: Option<&[String]>,
) -> Result<VaultSessionsState, VaultError> {
    validate_safe_id("harness_id", harness_id)?;
    validate_safe_id("session_id", session_id)?;

    let jail = ensure_vault_root(vault_root)?;
    let _lock = acquire_vault_lock(&jail)?;

    let mut state = read_sessions_state_locked(&jail)?;
    let now = crate::events::now_epoch_secs();
    state.claims.retain(|c| !is_claim_expired(c, now));

    let mut released_paths = Vec::new();
    let mut released_symbols = Vec::new();
    let mut removed_any = false;
    if paths.is_none() && symbols.is_none() {
        let before = state.claims.len();
        state
            .claims
            .retain(|c| !(c.harness_id == harness_id && c.session_id == session_id));
        removed_any = state.claims.len() != before;
    } else {
        let mut normalized_paths = HashSet::new();
        if let Some(to_remove) = paths {
            for p in to_remove {
                let norm = validate_claim_path(p)?;
                released_paths.push(norm.clone());
                normalized_paths.insert(norm);
            }
        }
        let mut normalized_syms = HashSet::new();
        if let Some(to_remove_syms) = symbols {
            for s in to_remove_syms {
                let norm = redact_secrets_and_paths(s.trim());
                if !norm.is_empty() {
                    released_symbols.push(norm.clone());
                    normalized_syms.insert(norm);
                }
            }
        }
        for entry in &mut state.claims {
            if entry.harness_id == harness_id && entry.session_id == session_id {
                if !normalized_paths.is_empty() {
                    let b = entry.paths.len();
                    entry.paths.retain(|p| !normalized_paths.contains(p));
                    if entry.paths.len() != b {
                        removed_any = true;
                    }
                }
                if !normalized_syms.is_empty() {
                    let b = entry.symbols.len();
                    entry.symbols.retain(|s| !normalized_syms.contains(s));
                    if entry.symbols.len() != b {
                        removed_any = true;
                    }
                }
            }
        }
        state
            .claims
            .retain(|c| !c.paths.is_empty() || !c.symbols.is_empty());
    }

    if !removed_any {
        return Ok(state);
    }

    let target = ensure_no_symlink_child(&jail, Path::new("vault-sessions.json"))?;
    let json = serde_json::to_string_pretty(&state)?;
    atomic_write_bytes(&target, format!("{json}\n").as_bytes())?;

    let summary = if paths.is_none() && symbols.is_none() {
        format!("released all leases for {harness_id}/{session_id}")
    } else {
        format!(
            "released {} path(s), {} symbol(s)",
            released_paths.len(),
            released_symbols.len()
        )
    };
    let _ = crate::events::append_coordination_event_locked(
        &jail,
        &crate::events::NewGraphEvent {
            kind: crate::events::GraphEventKind::LeaseReleased,
            repo_id: String::new(),
            harness_id: harness_id.to_string(),
            session_id: session_id.to_string(),
            worktree_id: String::new(),
            branch: String::new(),
            git_sha: String::new(),
            correlation_id: format!("lease:{harness_id}:{session_id}"),
            hop_count: 0,
            idempotency_key: None,
            summary,
            touched_files: released_paths,
            touched_symbols: released_symbols,
            impacted_sessions: Vec::new(),
            related_id: None,
            created_at: crate::events::format_epoch_secs_rfc3339(now),
        },
    )?;

    Ok(state)
}

pub(crate) fn read_jsonl<T: for<'de> Deserialize<'de>>(
    jail: &WorkspaceJail,
    rel: &str,
) -> Result<Vec<T>, VaultError> {
    let path = ensure_no_symlink_child(jail, Path::new(rel))?;
    if !path.exists() {
        return Ok(Vec::new());
    }
    let content = read_regular_nofollow_text(&path)?;
    let mut items = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Ok(parsed) = serde_json::from_str::<T>(trimmed) {
            items.push(parsed);
        }
    }
    Ok(items)
}

pub(crate) fn write_jsonl<T: Serialize>(
    jail: &WorkspaceJail,
    rel: &str,
    items: &[T],
) -> Result<(), VaultError> {
    let path = ensure_no_symlink_child(jail, Path::new(rel))?;
    let mut buf = String::new();
    for item in items {
        buf.push_str(&serde_json::to_string(item)?);
        buf.push('\n');
    }
    atomic_write_bytes(&path, buf.as_bytes())
}

pub(crate) fn append_timeline_event_locked(
    jail: &WorkspaceJail,
    event: &TimelineEvent,
) -> Result<(), VaultError> {
    let mut events: Vec<TimelineEvent> = read_jsonl(jail, "timeline.jsonl")?;
    events.push(TimelineEvent {
        event_type: event.event_type.clone(),
        harness_id: event.harness_id.clone(),
        session_id: event.session_id.clone(),
        handoff_id: event.handoff_id.clone(),
        status: event.status,
        summary: redact_secrets_and_paths(&event.summary),
        timestamp: redact_secrets_and_paths(&event.timestamp),
    });
    write_jsonl(jail, "timeline.jsonl", &events)
}

/// Reads all handoff records from `handoff-queue.jsonl` (redacted & inline-capped).
pub fn read_handoff_queue(vault_root: &Path) -> Result<Vec<HandoffRecord>, VaultError> {
    let Some(jail) = open_existing_vault_root(vault_root)? else {
        return Ok(Vec::new());
    };
    let records: Vec<HandoffRecord> = read_jsonl(&jail, "handoff-queue.jsonl")?;
    Ok(records
        .into_iter()
        .map(|h| {
            let mut clean = h.to_redacted();
            clean.title = scrub_and_cap_text(&clean.title, MAX_INLINE_TEXT_CHARS);
            clean.summary = scrub_and_cap_text(&clean.summary, MAX_INLINE_TEXT_CHARS);
            clean
        })
        .collect())
}

/// Reads handoff records wrapped in `ProvenanceEnvelope` (`untrusted_data: true`, inline-capped).
pub fn read_handoff_queue_enveloped(
    vault_root: &Path,
) -> Result<Vec<ProvenanceEnvelope<HandoffRecord>>, VaultError> {
    let items = read_handoff_queue(vault_root)?;
    Ok(items
        .into_iter()
        .map(|h| {
            ProvenanceEnvelope::wrap(
                "vault_layer1_handoff",
                h.from_harness.clone(),
                h.from_session.clone(),
                h.worktree_id.clone(),
                h.updated_at.clone(),
                h,
            )
        })
        .collect())
}

/// Reads all audit events from `timeline.jsonl` (redacted & inline-capped).
pub fn read_timeline(vault_root: &Path) -> Result<Vec<TimelineEvent>, VaultError> {
    let Some(jail) = open_existing_vault_root(vault_root)? else {
        return Ok(Vec::new());
    };
    let events: Vec<TimelineEvent> = read_jsonl(&jail, "timeline.jsonl")?;
    Ok(events
        .into_iter()
        .map(|mut ev| {
            ev.summary = scrub_and_cap_text(&ev.summary, MAX_INLINE_TEXT_CHARS);
            ev.timestamp = redact_secrets_and_paths(&ev.timestamp);
            ev
        })
        .collect())
}

/// Reads timeline events wrapped in `ProvenanceEnvelope` (`untrusted_data: true`, inline-capped).
pub fn read_timeline_enveloped(
    vault_root: &Path,
) -> Result<Vec<ProvenanceEnvelope<TimelineEvent>>, VaultError> {
    let events = read_timeline(vault_root)?;
    Ok(events
        .into_iter()
        .map(|ev| {
            ProvenanceEnvelope::wrap(
                "vault_layer1_timeline",
                ev.harness_id.clone(),
                ev.session_id.clone(),
                String::new(),
                ev.timestamp.clone(),
                ev,
            )
        })
        .collect())
}

/// Reads `vault-sessions.json` wrapped in `ProvenanceEnvelope` (`untrusted_data: true`).
pub fn read_vault_sessions_enveloped(
    vault_root: &Path,
) -> Result<ProvenanceEnvelope<VaultSessionsState>, VaultError> {
    let state = read_vault_sessions(vault_root)?;
    let updated_at = state
        .claims
        .iter()
        .map(|c| c.claimed_at.as_str())
        .max()
        .unwrap_or("")
        .to_string();
    Ok(ProvenanceEnvelope::wrap(
        "vault_layer1_sessions",
        "federated",
        "shared",
        "",
        updated_at,
        state,
    ))
}

/// Enqueues a new `Open` handoff into `handoff-queue.jsonl` (enforcing `hop_count <= 2` and
/// optional `idempotency_key` deduplication), appends to `timeline.jsonl`, and emits a typed
/// `GraphEventKind::HandoffOpen` event into `events.jsonl` under exclusive `File::lock()`.
pub fn enqueue_handoff(
    vault_root: &Path,
    handoff: &HandoffRecord,
) -> Result<HandoffRecord, VaultError> {
    validate_safe_id("handoff_id", &handoff.handoff_id)?;
    validate_safe_id("from_harness", &handoff.from_harness)?;
    validate_safe_id("from_session", &handoff.from_session)?;
    if let Some(th) = handoff.to_harness.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        validate_safe_id("to_harness", th)?;
    }
    if let Some(ts) = handoff.to_session.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        validate_safe_id("to_session", ts)?;
    }
    crate::events::enforce_hop_limit(handoff.hop_count)?;
    if handoff.status != HandoffStatus::Open {
        return Err(VaultError::InvalidTransition {
            from: "none".to_string(),
            to: handoff.status.as_str().to_string(),
        });
    }

    let jail = ensure_vault_root(vault_root)?;
    let _lock = acquire_vault_lock(&jail)?;

    let mut queue: Vec<HandoffRecord> = read_jsonl(&jail, "handoff-queue.jsonl")?;
    let mut clean = handoff.to_redacted();

    if let Some(ref idem_key) = clean.idempotency_key {
        if let Some(existing) = queue.iter().find(|h| {
            h.from_harness == clean.from_harness
                && h.from_session == clean.from_session
                && h.idempotency_key.as_deref() == Some(idem_key.as_str())
        }) {
            return Ok(existing.clone());
        }
    }
    if let Some(ref corr) = clean.correlation_id {
        if let Some(max_prior_hop) = queue
            .iter()
            .filter(|h| h.correlation_id.as_deref() == Some(corr.as_str()))
            .map(|h| h.hop_count)
            .max()
        {
            let derived = max_prior_hop.saturating_add(1);
            clean.hop_count = clean.hop_count.max(derived);
            crate::events::enforce_hop_limit(clean.hop_count)?;
        }
    }
    if queue.iter().any(|h| h.handoff_id == handoff.handoff_id) {
        return Err(VaultError::Conflict(format!(
            "duplicate handoff_id: {}",
            handoff.handoff_id
        )));
    }

    queue.push(clean.clone());
    write_jsonl(&jail, "handoff-queue.jsonl", &queue)?;

    append_timeline_event_locked(
        &jail,
        &TimelineEvent {
            event_type: "handoff_enqueued".to_string(),
            harness_id: clean.from_harness.clone(),
            session_id: clean.from_session.clone(),
            handoff_id: Some(clean.handoff_id.clone()),
            status: Some(clean.status),
            summary: format!("{}: {}", clean.title, clean.summary),
            timestamp: clean.created_at.clone(),
        },
    )?;

    let _ = crate::events::append_coordination_event_locked(
        &jail,
        &crate::events::NewGraphEvent {
            kind: crate::events::GraphEventKind::HandoffOpen,
            repo_id: String::new(),
            harness_id: clean.from_harness.clone(),
            session_id: clean.from_session.clone(),
            worktree_id: clean.worktree_id.clone(),
            branch: clean.branch.clone(),
            git_sha: String::new(),
            correlation_id: clean
                .correlation_id
                .clone()
                .unwrap_or_else(|| format!("handoff:{}", clean.handoff_id)),
            hop_count: clean.hop_count,
            idempotency_key: clean
                .idempotency_key
                .as_ref()
                .map(|k| format!("handoff-open:{k}")),
            summary: format!("{}: {}", clean.title, clean.summary),
            touched_files: clean.touched_files.clone(),
            touched_symbols: clean.touched_symbols.clone(),
            impacted_sessions: clean
                .to_harness
                .as_deref()
                .map(|th| match clean.to_session.as_deref() {
                    Some(ts) => vec![format!("{th}/{ts}")],
                    None => vec![th.to_string()],
                })
                .unwrap_or_default(),
            related_id: Some(clean.handoff_id.clone()),
            created_at: clean.created_at.clone(),
        },
    )?;

    Ok(clean)
}

/// Transitions a handoff along `open -> accepted -> completed | archived` (or `completed -> archived`)
/// in `handoff-queue.jsonl` and appends redacted events to `timeline.jsonl` and `events.jsonl`.
pub fn transition_handoff(
    vault_root: &Path,
    handoff_id: &str,
    next_status: HandoffStatus,
    actor_harness: &str,
    actor_session: &str,
    updated_at: &str,
) -> Result<HandoffRecord, VaultError> {
    transition_handoff_with_result(
        vault_root,
        handoff_id,
        next_status,
        actor_harness,
        actor_session,
        updated_at,
        None,
    )
}

/// Same as `transition_handoff`, additionally linking an optional `result_capsule_id`.
pub fn transition_handoff_with_result(
    vault_root: &Path,
    handoff_id: &str,
    next_status: HandoffStatus,
    actor_harness: &str,
    actor_session: &str,
    updated_at: &str,
    result_capsule_id: Option<&str>,
) -> Result<HandoffRecord, VaultError> {
    validate_safe_id("handoff_id", handoff_id)?;
    validate_safe_id("actor_harness", actor_harness)?;
    validate_safe_id("actor_session", actor_session)?;

    let jail = ensure_vault_root(vault_root)?;
    let _lock = acquire_vault_lock(&jail)?;

    let mut queue: Vec<HandoffRecord> = read_jsonl(&jail, "handoff-queue.jsonl")?;
    let idx = queue
        .iter()
        .position(|h| h.handoff_id == handoff_id)
        .ok_or_else(|| VaultError::NotFound(format!("handoff {handoff_id}")))?;

    let current = queue[idx].status;
    if !current.can_transition_to(next_status) {
        return Err(VaultError::InvalidTransition {
            from: current.as_str().to_string(),
            to: next_status.as_str().to_string(),
        });
    }
    crate::events::enforce_hop_limit(queue[idx].hop_count)?;

    if queue[idx].to_harness.is_some() || queue[idx].to_session.is_some() {
        let is_sender = queue[idx].from_harness == actor_harness
            && queue[idx].from_session == actor_session;
        let matches_target_harness = queue[idx]
            .to_harness
            .as_deref()
            .is_none_or(|th| th == actor_harness);
        let matches_target_session = queue[idx]
            .to_session
            .as_deref()
            .is_none_or(|ts| ts == actor_session);
        let allowed = match next_status {
            HandoffStatus::Archived => is_sender || (matches_target_harness && matches_target_session),
            _ => matches_target_harness && matches_target_session,
        };
        if !allowed {
            return Err(VaultError::Conflict(format!(
                "handoff {handoff_id} is targeted to {}/{} and cannot be transitioned to {} by {actor_harness}/{actor_session}",
                queue[idx].to_harness.as_deref().unwrap_or("*"),
                queue[idx].to_session.as_deref().unwrap_or("*"),
                next_status.as_str()
            )));
        }
    }

    queue[idx].status = next_status;
    queue[idx].updated_at = redact_secrets_and_paths(updated_at);
    if let Some(rcid) = result_capsule_id.map(str::trim).filter(|s| !s.is_empty()) {
        queue[idx].result_capsule_id = Some(redact_secrets_and_paths(rcid));
    }
    let updated = queue[idx].clone();
    write_jsonl(&jail, "handoff-queue.jsonl", &queue)?;

    append_timeline_event_locked(
        &jail,
        &TimelineEvent {
            event_type: "handoff_transitioned".to_string(),
            harness_id: actor_harness.to_string(),
            session_id: actor_session.to_string(),
            handoff_id: Some(handoff_id.to_string()),
            status: Some(next_status),
            summary: format!(
                "{} -> {} ({})",
                current.as_str(),
                next_status.as_str(),
                updated.title
            ),
            timestamp: updated.updated_at.clone(),
        },
    )?;

    let ev_kind = match next_status {
        HandoffStatus::Open => crate::events::GraphEventKind::HandoffOpen,
        HandoffStatus::Accepted => crate::events::GraphEventKind::HandoffAccepted,
        HandoffStatus::Completed => crate::events::GraphEventKind::HandoffCompleted,
        HandoffStatus::Archived => crate::events::GraphEventKind::HandoffArchived,
    };
    let _ = crate::events::append_coordination_event_locked(
        &jail,
        &crate::events::NewGraphEvent {
            kind: ev_kind,
            repo_id: String::new(),
            harness_id: actor_harness.to_string(),
            session_id: actor_session.to_string(),
            worktree_id: updated.worktree_id.clone(),
            branch: updated.branch.clone(),
            git_sha: String::new(),
            correlation_id: updated
                .correlation_id
                .clone()
                .unwrap_or_else(|| format!("handoff:{}", updated.handoff_id)),
            hop_count: updated.hop_count,
            idempotency_key: Some(format!("handoff-trans:{}:{}", updated.handoff_id, next_status.as_str())),
            summary: format!(
                "{} -> {} ({})",
                current.as_str(),
                next_status.as_str(),
                updated.title
            ),
            touched_files: updated.touched_files.clone(),
            touched_symbols: updated.touched_symbols.clone(),
            impacted_sessions: vec![format!("{}/{}", updated.from_harness, updated.from_session)],
            related_id: updated
                .result_capsule_id
                .clone()
                .or_else(|| Some(updated.handoff_id.clone())),
            created_at: updated.updated_at.clone(),
        },
    )?;

    Ok(updated)
}

/// Reads and wraps a single handoff record in an IDPI `ProvenanceEnvelope`.
pub fn read_handoff(
    vault_root: &Path,
    handoff_id: &str,
) -> Result<ProvenanceEnvelope<HandoffRecord>, VaultError> {
    validate_safe_id("handoff_id", handoff_id)?;
    let queue = read_handoff_queue(vault_root)?;
    let mut rec = queue
        .into_iter()
        .find(|h| h.handoff_id == handoff_id)
        .ok_or_else(|| VaultError::NotFound(format!("handoff {handoff_id}")))?;
    rec.title = scrub_and_cap_text(&rec.title, MAX_INLINE_TEXT_CHARS);
    rec.summary = scrub_and_cap_text(&rec.summary, MAX_INLINE_TEXT_CHARS);

    Ok(ProvenanceEnvelope::wrap(
        format!("vault:handoff:handoff-queue.jsonl#{}", rec.handoff_id),
        rec.from_harness.clone(),
        rec.from_session.clone(),
        rec.worktree_id.clone(),
        rec.updated_at.clone(),
        rec,
    ))
}

/// Scans Layer 1 `sessions/**/*.md` and `handoff-queue.jsonl` into normalized indexable docs.
pub(crate) fn scan_layer1_docs(jail: &WorkspaceJail) -> Result<Vec<ScannedVaultDoc>, VaultError> {
    let mut docs = Vec::new();
    let sessions_root = ensure_no_symlink_child(jail, Path::new("sessions"))?;

    if sessions_root.is_dir() {
        let mut harness_dirs: Vec<PathBuf> = Vec::new();
        for entry in fs::read_dir(&sessions_root)? {
            let entry = entry?;
            let path = entry.path();
            if fs::symlink_metadata(&path)?.file_type().is_symlink() {
                return Err(VaultError::PathEscape(format!(
                    "symlinked harness dir rejected: {}",
                    path.display()
                )));
            }
            if path.is_dir() {
                harness_dirs.push(path);
            }
        }
        harness_dirs.sort();

        for hdir in harness_dirs {
            let mut md_files: Vec<PathBuf> = Vec::new();
            for entry in fs::read_dir(&hdir)? {
                let entry = entry?;
                let path = entry.path();
                let meta = fs::symlink_metadata(&path)?;
                if meta.file_type().is_symlink() || pg_core::is_hardlinked_regular_file(&meta) {
                    return Err(VaultError::PathEscape(format!(
                        "symlinked or hardlinked session file rejected: {}",
                        path.display()
                    )));
                }
                if meta.is_file() && path.extension().and_then(|s| s.to_str()) == Some("md") {
                    md_files.push(path);
                }
            }
            md_files.sort();

            for md_path in md_files {
                let raw_bytes = fs::read(&md_path)?;
                let raw_text = String::from_utf8_lossy(&raw_bytes);
                let Ok(capsule) = parse_session_capsule_md(&raw_text) else {
                    continue;
                };
                if validate_safe_id("harness_id", &capsule.harness_id).is_err()
                    || validate_safe_id("session_id", &capsule.session_id).is_err()
                {
                    continue;
                }
                let rel = pg_core::to_posix_rel(jail.root(), &md_path)?;
                let title = if capsule.summary.is_empty() {
                    format!("{}/{}", capsule.harness_id, capsule.session_id)
                } else {
                    redact_secrets_and_paths(&capsule.summary)
                };
                docs.push(ScannedVaultDoc {
                    doc_id: format!("session:{}:{}", capsule.harness_id, capsule.session_id),
                    kind: "session_capsule".to_string(),
                    harness_id: capsule.harness_id,
                    session_id: capsule.session_id,
                    branch: redact_secrets_and_paths(&capsule.branch),
                    worktree_id: redact_secrets_and_paths(&capsule.worktree_id),
                    story_id: redact_secrets_and_paths(&capsule.story_id),
                    file_path: rel,
                    sha256: sha256_hex(&raw_bytes),
                    updated_at: redact_secrets_and_paths(&capsule.updated_at),
                    title,
                    body_md: redact_secrets_and_paths(&raw_text),
                    touched_files: capsule
                        .touched_files
                        .into_iter()
                        .map(|s| redact_secrets_and_paths(&s))
                        .collect(),
                    touched_symbols: capsule
                        .touched_symbols
                        .into_iter()
                        .map(|s| redact_secrets_and_paths(&s))
                        .collect(),
                    annotations: capsule
                        .annotations
                        .into_iter()
                        .map(|s| redact_secrets_and_paths(&s))
                        .collect(),
                    tags: capsule
                        .tags
                        .into_iter()
                        .map(|s| redact_secrets_and_paths(&s))
                        .collect(),
                });
            }
        }
    }

    let handoffs: Vec<HandoffRecord> = read_jsonl(jail, "handoff-queue.jsonl")?;
    for h in handoffs {
        if validate_safe_id("handoff_id", &h.handoff_id).is_err()
            || validate_safe_id("from_harness", &h.from_harness).is_err()
            || validate_safe_id("from_session", &h.from_session).is_err()
        {
            continue;
        }
        let h = h.to_redacted();
        let canonical_json = serde_json::to_vec(&h)?;
        let sha256 = sha256_hex(&canonical_json);
        let title = redact_secrets_and_paths(&h.title);
        let body_md = redact_secrets_and_paths(&format!(
            "# {}\nstatus: {}\nstory: {}\n\n{}\nfiles: {}\nsymbols: {}\nannotations: {}",
            h.title,
            h.status.as_str(),
            h.story_id,
            h.summary,
            h.touched_files.join(", "),
            h.touched_symbols.join(", "),
            h.annotations.join(", "),
        ));
        docs.push(ScannedVaultDoc {
            doc_id: format!("handoff:{}", h.handoff_id),
            kind: "handoff".to_string(),
            harness_id: h.from_harness,
            session_id: h.from_session,
            branch: redact_secrets_and_paths(&h.branch),
            worktree_id: redact_secrets_and_paths(&h.worktree_id),
            story_id: redact_secrets_and_paths(&h.story_id),
            file_path: "handoff-queue.jsonl".to_string(),
            sha256,
            updated_at: redact_secrets_and_paths(&h.updated_at),
            title,
            body_md,
            touched_files: h.touched_files,
            touched_symbols: h.touched_symbols,
            annotations: h.annotations,
            tags: Vec::new(),
        });
    }

    docs.extend(crate::patterns::scan_pattern_docs(jail)?);
    docs.extend(crate::bridge::scan_bridge_docs(jail)?);

    Ok(docs)
}

/// Lists all valid Layer 1 `SessionCapsule` files under `sessions/<harness>/<session>.md`.
/// Strictly read-only: skips symlinks, hardlinks, and malformed legacy files safely.
pub(crate) fn list_session_capsules_in_jail(
    jail: &WorkspaceJail,
) -> Result<Vec<SessionCapsule>, VaultError> {
    let sessions_root = ensure_no_symlink_child(jail, Path::new("sessions"))?;
    if !sessions_root.is_dir() {
        return Ok(Vec::new());
    }
    let mut harness_dirs: Vec<PathBuf> = Vec::new();
    for entry in fs::read_dir(&sessions_root)? {
        let path = entry?.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            harness_dirs.push(path);
        }
    }
    harness_dirs.sort();

    let mut out = Vec::new();
    for hdir in harness_dirs {
        let mut md_files: Vec<PathBuf> = Vec::new();
        for entry in fs::read_dir(&hdir)? {
            let path = entry?.path();
            let Ok(meta) = fs::symlink_metadata(&path) else {
                continue;
            };
            if meta.file_type().is_symlink() || pg_core::is_hardlinked_regular_file(&meta) {
                continue;
            }
            if meta.is_file() && path.extension().and_then(|s| s.to_str()) == Some("md") {
                md_files.push(path);
            }
        }
        md_files.sort();
        for md_path in md_files {
            let Ok(raw_bytes) = fs::read(&md_path) else {
                continue;
            };
            let raw_text = String::from_utf8_lossy(&raw_bytes);
            let Ok(capsule) = parse_session_capsule_md(&raw_text) else {
                continue;
            };
            if validate_safe_id("harness_id", &capsule.harness_id).is_err()
                || validate_safe_id("session_id", &capsule.session_id).is_err()
            {
                continue;
            }
            out.push(capsule);
        }
    }
    out.sort_by(|a, b| {
        b.updated_at
            .cmp(&a.updated_at)
            .then_with(|| a.harness_id.cmp(&b.harness_id))
            .then_with(|| a.session_id.cmp(&b.session_id))
    });
    Ok(out)
}

/// Lists all Layer 1 `SessionCapsule`s strictly read-only, returning empty if `vault_root` does not exist.
pub fn list_session_capsules(vault_root: &Path) -> Result<Vec<SessionCapsule>, VaultError> {
    let Some(jail) = open_existing_vault_root(vault_root)? else {
        return Ok(Vec::new());
    };
    list_session_capsules_in_jail(&jail)
}
