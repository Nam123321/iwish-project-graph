//! Monotonic, IDPI-fenced, loop-breaker-safe Graph Coordination Event Feed (`events.jsonl`).
//!
//! Pure Layer-1 passive storage (`0` daemons, `0` network ports, `0600` atomic `O_NOFOLLOW` writes)
//! serving `pg_context`, `pg_checkpoint`, `SEP-3415` `events/list` + `events/poll`, and CLI
//! `vault events` / bounded `vault watch` NDJSON streams.

use std::fs::OpenOptions;
use std::io::Read;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use pg_core::{is_hardlinked_regular_file, redact_secrets_and_paths, sha256_hex};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::layer1::{
    acquire_vault_lock, atomic_write_bytes, ensure_no_symlink_child, ensure_vault_root,
    open_existing_vault_root, validate_safe_id,
};
use crate::provenance::scrub_and_cap_text;
use crate::VaultError;

/// Default TTL applied to newly acquired symbol/path leases (30 minutes).
pub const DEFAULT_LEASE_TTL_SECS: u64 = 1_800;
/// Minimum permitted lease TTL (1 minute).
pub const MIN_LEASE_TTL_SECS: u64 = 60;
/// Maximum permitted lease TTL (24 hours).
pub const MAX_LEASE_TTL_SECS: u64 = 86_400;
/// Hard loop-breaker ceiling on causal coordination hops (`ADR-11`).
pub const MAX_COORDINATION_HOPS: u8 = 2;
/// Bounded ring retention ceiling for `events.jsonl` (monotonic `seq` preserved across compaction).
pub const MAX_EVENT_LOG_ENTRIES: usize = 5_000;
/// Bounded summary length ensuring a single event fits well inside `MAX_MCP_PAYLOAD_CHARS` (`5_000`).
pub const MAX_EVENT_SUMMARY_CHARS: usize = 1_000;
/// Maximum items retained in `touched_files`, `touched_symbols`, and `impacted_sessions`.
pub const MAX_EVENT_LIST_ITEMS: usize = 25;
/// Maximum characters retained per event list item.
pub const MAX_EVENT_ITEM_CHARS: usize = 200;
/// Relative filename of the event feed inside the vault root.
pub const EVENTS_LOG_FILENAME: &str = "events.jsonl";

/// Canonical typed graph coordination event kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GraphEventKind {
    SymbolMutated,
    BlastRadiusHit,
    HandoffOpen,
    HandoffAccepted,
    HandoffCompleted,
    HandoffArchived,
    CapsuleStale,
    LeaseClaimed,
    LeaseReleased,
}

impl GraphEventKind {
    pub const ALL: [Self; 9] = [
        Self::SymbolMutated,
        Self::BlastRadiusHit,
        Self::HandoffOpen,
        Self::HandoffAccepted,
        Self::HandoffCompleted,
        Self::HandoffArchived,
        Self::CapsuleStale,
        Self::LeaseClaimed,
        Self::LeaseReleased,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::SymbolMutated => "symbol_mutated",
            Self::BlastRadiusHit => "blast_radius_hit",
            Self::HandoffOpen => "handoff_open",
            Self::HandoffAccepted => "handoff_accepted",
            Self::HandoffCompleted => "handoff_completed",
            Self::HandoffArchived => "handoff_archived",
            Self::CapsuleStale => "capsule_stale",
            Self::LeaseClaimed => "lease_claimed",
            Self::LeaseReleased => "lease_released",
        }
    }

    pub fn sep3415_name(self) -> &'static str {
        match self {
            Self::SymbolMutated => "graph.symbol_mutated",
            Self::BlastRadiusHit => "graph.blast_radius_hit",
            Self::HandoffOpen => "vault.handoff_ready",
            Self::HandoffAccepted => "vault.handoff_accepted",
            Self::HandoffCompleted => "vault.handoff_completed",
            Self::HandoffArchived => "vault.handoff_archived",
            Self::CapsuleStale => "vault.capsule_stale",
            Self::LeaseClaimed => "vault.lease_claimed",
            Self::LeaseReleased => "vault.lease_released",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::SymbolMutated => "A checkpoint or session capsule reported touched code symbols.",
            Self::BlastRadiusHit => "A lease claim or symbol mutation overlapped another active session's symbol or 1-hop neighbor.",
            Self::HandoffOpen => "A new cross-session handoff item was enqueued.",
            Self::HandoffAccepted => "A handoff item was accepted by a receiving session.",
            Self::HandoffCompleted => "A handoff item was completed (optionally linked to a result capsule).",
            Self::HandoffArchived => "A handoff item was archived.",
            Self::CapsuleStale => "A vault capsule or bridge pointer became stale due to code changes.",
            Self::LeaseClaimed => "A session acquired or renewed a path/symbol TTL lease.",
            Self::LeaseReleased => "A session released a path/symbol TTL lease.",
        }
    }

    /// Parses either `snake_case` (`handoff_open`) or dotted SEP-3415 name (`vault.handoff_ready`).
    pub fn from_filter_str(raw: &str) -> Option<Self> {
        let norm = raw.trim().to_ascii_lowercase();
        match norm.as_str() {
            "symbol_mutated" | "graph.symbol_mutated" => Some(Self::SymbolMutated),
            "blast_radius_hit" | "graph.blast_radius_hit" => Some(Self::BlastRadiusHit),
            "handoff_open" | "handoff_ready" | "vault.handoff_ready" | "vault.handoff_open" => {
                Some(Self::HandoffOpen)
            }
            "handoff_accepted" | "vault.handoff_accepted" => Some(Self::HandoffAccepted),
            "handoff_completed" | "vault.handoff_completed" => Some(Self::HandoffCompleted),
            "handoff_archived" | "vault.handoff_archived" => Some(Self::HandoffArchived),
            "capsule_stale" | "vault.capsule_stale" => Some(Self::CapsuleStale),
            "lease_claimed" | "vault.lease_claimed" => Some(Self::LeaseClaimed),
            "lease_released" | "vault.lease_released" => Some(Self::LeaseReleased),
            _ => None,
        }
    }
}

/// Persisted event entry in `events.jsonl` (always `untrusted_data: true`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphCoordinationEvent {
    pub seq: u64,
    pub event_id: String,
    pub kind: GraphEventKind,
    #[serde(default)]
    pub repo_id: String,
    pub harness_id: String,
    pub session_id: String,
    #[serde(default)]
    pub worktree_id: String,
    #[serde(default)]
    pub branch: String,
    #[serde(default)]
    pub git_sha: String,
    #[serde(default)]
    pub correlation_id: String,
    #[serde(default)]
    pub hop_count: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    pub summary: String,
    #[serde(default)]
    pub touched_files: Vec<String>,
    #[serde(default)]
    pub touched_symbols: Vec<String>,
    #[serde(default)]
    pub impacted_sessions: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub related_id: Option<String>,
    pub created_at: String,
    #[serde(default = "always_true")]
    pub untrusted_data: bool,
}

fn always_true() -> bool {
    true
}

/// Caller-supplied event payload prior to sequence assignment and redaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewGraphEvent {
    pub kind: GraphEventKind,
    pub repo_id: String,
    pub harness_id: String,
    pub session_id: String,
    pub worktree_id: String,
    pub branch: String,
    pub git_sha: String,
    pub correlation_id: String,
    pub hop_count: u8,
    pub idempotency_key: Option<String>,
    pub summary: String,
    pub touched_files: Vec<String>,
    pub touched_symbols: Vec<String>,
    pub impacted_sessions: Vec<String>,
    pub related_id: Option<String>,
    pub created_at: String,
}

/// Paginated cursor-based event poll result (`SEP-3415` `events/poll` backing type).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventPollResult {
    pub occurrences: Vec<GraphCoordinationEvent>,
    pub next_seq: u64,
    pub has_more: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oldest_seq: Option<u64>,
    #[serde(default)]
    pub gap_detected: bool,
}

/// Returns current UNIX epoch seconds (0 if clock precedes epoch).
pub fn now_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Converts UNIX epoch seconds into an RFC3339 UTC timestamp (`YYYY-MM-DDTHH:MM:SSZ`)
/// using Howard Hinnant's civil-from-days algorithm (zero external deps).
pub fn format_epoch_secs_rfc3339(epoch_secs: u64) -> String {
    let days = (epoch_secs / 86_400) as i64;
    let rem = epoch_secs % 86_400;
    let hour = rem / 3_600;
    let min = (rem % 3_600) / 60;
    let sec = rem % 60;

    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    format!("{year:04}-{m:02}-{d:02}T{hour:02}:{min:02}:{sec:02}Z")
}

/// Parses an RFC3339 UTC (`...Z` or `...+00:00` / `±HH:MM`) timestamp into UNIX epoch seconds.
pub fn parse_rfc3339_epoch_secs(raw: &str) -> Option<u64> {
    let s = raw.trim();
    if s.len() < 20 {
        return None;
    }
    let bytes = s.as_bytes();
    if bytes.get(4) != Some(&b'-')
        || bytes.get(7) != Some(&b'-')
        || !matches!(bytes.get(10), Some(b'T' | b't' | b' '))
        || bytes.get(13) != Some(&b':')
        || bytes.get(16) != Some(&b':')
    {
        return None;
    }
    let year: i64 = s.get(0..4)?.parse().ok()?;
    let month: u32 = s.get(5..7)?.parse().ok()?;
    let day: u32 = s.get(8..10)?.parse().ok()?;
    let hour: u64 = s.get(11..13)?.parse().ok()?;
    let min: u64 = s.get(14..16)?.parse().ok()?;
    let sec: u64 = s.get(17..19)?.parse().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || min > 59 || sec >= 60 {
        return None;
    }
    let is_leap = (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0);
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap => 29,
        2 => 28,
        _ => return None,
    };
    if day > max_day {
        return None;
    }
    let rest = s.get(19..)?;
    let tz_str = if let Some(stripped) = rest.strip_prefix('.') {
        let frac_end = stripped
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(stripped.len());
        if frac_end == 0 {
            return None;
        }
        stripped.get(frac_end..)?
    } else {
        rest
    };

    let offset_secs: i64 = if tz_str.eq_ignore_ascii_case("Z") {
        0
    } else if tz_str.len() == 6
        && (tz_str.starts_with('+') || tz_str.starts_with('-'))
        && tz_str.as_bytes().get(3) == Some(&b':')
    {
        let sign: i64 = if tz_str.starts_with('+') { 1 } else { -1 };
        let oh: i64 = tz_str.get(1..3)?.parse().ok()?;
        let om: i64 = tz_str.get(4..6)?.parse().ok()?;
        if oh > 23 || om > 59 {
            return None;
        }
        sign * (oh * 3_600 + om * 60)
    } else {
        return None;
    };

    // Hinnant days-from-civil.
    let y = year - i64::from(month <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let m = month as u64;
    let d = day as u64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe as i64 - 719_468;
    let secs_i64 = days
        .checked_mul(86_400)?
        .checked_add((hour * 3_600 + min * 60 + sec) as i64)?
        .checked_sub(offset_secs)?;
    u64::try_from(secs_i64).ok()
}

/// Validates and clamps a caller-supplied lease TTL into `[MIN_LEASE_TTL_SECS, MAX_LEASE_TTL_SECS]`.
pub fn clamp_lease_ttl(ttl_secs: u64) -> u64 {
    if ttl_secs == 0 {
        DEFAULT_LEASE_TTL_SECS
    } else {
        ttl_secs.clamp(MIN_LEASE_TTL_SECS, MAX_LEASE_TTL_SECS)
    }
}

/// Enforces `hop_count <= MAX_COORDINATION_HOPS` (`ADR-11` loop-storm breaker).
pub fn enforce_hop_limit(hop_count: u8) -> Result<(), VaultError> {
    if hop_count > MAX_COORDINATION_HOPS {
        return Err(VaultError::LoopBreakerExceeded(format!(
            "hop_count {hop_count} exceeds MAX_COORDINATION_HOPS ({MAX_COORDINATION_HOPS})"
        )));
    }
    Ok(())
}

fn cap_event_items(items: &[String]) -> Vec<String> {
    items
        .iter()
        .take(MAX_EVENT_LIST_ITEMS)
        .map(|s| scrub_and_cap_text(s, MAX_EVENT_ITEM_CHARS))
        .collect()
}

fn hash_idempotency_key(raw: &str) -> String {
    format!("sha256:{}", sha256_hex(raw.trim().as_bytes()))
}

fn is_sha256_prefixed_digest(raw: &str) -> bool {
    raw.strip_prefix("sha256:")
        .is_some_and(|hex| hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
}

fn redact_event_on_read(mut ev: GraphCoordinationEvent) -> GraphCoordinationEvent {
    ev.repo_id = scrub_and_cap_text(&ev.repo_id, MAX_EVENT_ITEM_CHARS);
    ev.worktree_id = scrub_and_cap_text(&ev.worktree_id, MAX_EVENT_ITEM_CHARS);
    ev.branch = scrub_and_cap_text(&ev.branch, MAX_EVENT_ITEM_CHARS);
    ev.git_sha = scrub_and_cap_text(&ev.git_sha, MAX_EVENT_ITEM_CHARS);
    ev.correlation_id = scrub_and_cap_text(&ev.correlation_id, MAX_EVENT_ITEM_CHARS);
    ev.idempotency_key = ev.idempotency_key.as_deref().map(|k| {
        if is_sha256_prefixed_digest(k) {
            k.to_string()
        } else {
            redact_secrets_and_paths(k)
        }
    });
    ev.summary = scrub_and_cap_text(&ev.summary, MAX_EVENT_SUMMARY_CHARS);
    ev.touched_files = cap_event_items(&ev.touched_files);
    ev.touched_symbols = cap_event_items(&ev.touched_symbols);
    ev.impacted_sessions = cap_event_items(&ev.impacted_sessions);
    ev.related_id = ev
        .related_id
        .as_deref()
        .map(|s| scrub_and_cap_text(s, MAX_EVENT_ITEM_CHARS));
    ev.created_at = redact_secrets_and_paths(&ev.created_at);
    ev.untrusted_data = true;
    ev
}

fn read_events_file_with_highwater(
    jail: &pg_core::WorkspaceJail,
) -> Result<(Vec<GraphCoordinationEvent>, u64), VaultError> {
    let path = ensure_no_symlink_child(jail, Path::new(EVENTS_LOG_FILENAME))?;
    if !path.exists() {
        return Ok((Vec::new(), 0));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(pg_core::portable_io::unix_o_nofollow_flag());
    }
    let mut file = opts.open(&path)?;
    let fmeta = file.metadata()?;
    if !fmeta.is_file() || is_hardlinked_regular_file(&fmeta) {
        return Err(VaultError::PathEscape(format!(
            "refusing to read non-regular or hardlinked event log: {}",
            path.display()
        )));
    }
    let mut text = String::new();
    file.read_to_string(&mut text)?;
    let mut out = Vec::new();
    let mut highwater: u64 = 0;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        match serde_json::from_str::<GraphCoordinationEvent>(trimmed) {
            Ok(ev) => {
                if ev.seq < u64::MAX {
                    highwater = highwater.max(ev.seq);
                }
                out.push(redact_event_on_read(ev));
            }
            Err(_) => {
                if let Some(recovered_seq) = serde_json::from_str::<Value>(trimmed)
                    .ok()
                    .and_then(|v| v.get("seq").and_then(|s| s.as_u64()))
                    .filter(|&seq| seq < u64::MAX)
                {
                    highwater = highwater.max(recovered_seq);
                } else {
                    highwater = highwater.saturating_add(1);
                }
            }
        }
    }
    Ok((out, highwater))
}

fn write_events_file_locked(
    jail: &pg_core::WorkspaceJail,
    events: &[GraphCoordinationEvent],
) -> Result<(), VaultError> {
    let mut buf = String::new();
    for ev in events {
        buf.push_str(&serde_json::to_string(ev)?);
        buf.push('\n');
    }
    let target = ensure_no_symlink_child(jail, Path::new(EVENTS_LOG_FILENAME))?;
    atomic_write_bytes(&target, buf.as_bytes())?;
    Ok(())
}

pub(crate) fn append_coordination_event_locked(
    jail: &pg_core::WorkspaceJail,
    input: &NewGraphEvent,
) -> Result<GraphCoordinationEvent, VaultError> {
    validate_safe_id("harness_id", &input.harness_id)?;
    validate_safe_id("session_id", &input.session_id)?;
    enforce_hop_limit(input.hop_count)?;

    let (mut events, highwater) = read_events_file_with_highwater(jail)?;
    let clean_idem = input
        .idempotency_key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(hash_idempotency_key);

    if let Some(ref key) = clean_idem {
        if let Some(existing) = events.iter().find(|ev| {
            ev.kind == input.kind
                && ev.harness_id == input.harness_id
                && ev.session_id == input.session_id
                && ev.idempotency_key.as_deref() == Some(key.as_str())
        }) {
            return Ok(existing.clone());
        }
    }

    let next_seq = highwater.saturating_add(1);
    let created_at = if input.created_at.trim().is_empty()
        || parse_rfc3339_epoch_secs(&input.created_at).is_none()
    {
        format_epoch_secs_rfc3339(now_epoch_secs())
    } else {
        input.created_at.trim().to_string()
    };
    let clean_event = GraphCoordinationEvent {
        seq: next_seq,
        event_id: format!("evt-{next_seq:08}"),
        kind: input.kind,
        repo_id: scrub_and_cap_text(&input.repo_id, MAX_EVENT_ITEM_CHARS),
        harness_id: input.harness_id.clone(),
        session_id: input.session_id.clone(),
        worktree_id: scrub_and_cap_text(&input.worktree_id, MAX_EVENT_ITEM_CHARS),
        branch: scrub_and_cap_text(&input.branch, MAX_EVENT_ITEM_CHARS),
        git_sha: scrub_and_cap_text(&input.git_sha, MAX_EVENT_ITEM_CHARS),
        correlation_id: scrub_and_cap_text(&input.correlation_id, MAX_EVENT_ITEM_CHARS),
        hop_count: input.hop_count,
        idempotency_key: clean_idem,
        summary: scrub_and_cap_text(&input.summary, MAX_EVENT_SUMMARY_CHARS),
        touched_files: cap_event_items(&input.touched_files),
        touched_symbols: cap_event_items(&input.touched_symbols),
        impacted_sessions: cap_event_items(&input.impacted_sessions),
        related_id: input
            .related_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| scrub_and_cap_text(s, MAX_EVENT_ITEM_CHARS)),
        created_at,
        untrusted_data: true,
    };

    events.push(clean_event.clone());
    if events.len() > MAX_EVENT_LOG_ENTRIES {
        let excess = events.len() - MAX_EVENT_LOG_ENTRIES;
        events.drain(0..excess);
    }
    write_events_file_locked(jail, &events)?;
    Ok(clean_event)
}

/// Appends a redacted, monotonic, loop-breaker-checked event to `events.jsonl` under `.vault.lock`.
pub fn append_coordination_event(
    vault_root: &Path,
    input: &NewGraphEvent,
) -> Result<GraphCoordinationEvent, VaultError> {
    let jail = ensure_vault_root(vault_root)?;
    let _lock = acquire_vault_lock(&jail)?;
    append_coordination_event_locked(&jail, input)
}

/// Read-only cursor-based poll over `events.jsonl` (`seq > since_seq`), returning at most `limit`
/// events (`1..=200`). Never creates files or acquires write locks.
pub fn read_events_since(
    vault_root: &Path,
    since_seq: u64,
    kind_filter: Option<GraphEventKind>,
    limit: usize,
) -> Result<EventPollResult, VaultError> {
    let capped_limit = limit.clamp(1, 200);
    let Some(jail) = open_existing_vault_root(vault_root)? else {
        return Ok(EventPollResult {
            occurrences: Vec::new(),
            next_seq: since_seq,
            has_more: false,
            oldest_seq: None,
            gap_detected: false,
        });
    };
    let (events, _) = read_events_file_with_highwater(&jail)?;
    let oldest_seq = events.iter().map(|ev| ev.seq).min();
    let gap_detected = since_seq > 0 && oldest_seq.is_some_and(|old| since_seq.saturating_add(1) < old);
    let mut matched: Vec<GraphCoordinationEvent> = events
        .into_iter()
        .filter(|ev| ev.seq > since_seq && kind_filter.is_none_or(|k| ev.kind == k))
        .collect();
    matched.sort_by_key(|ev| ev.seq);

    let has_more = matched.len() > capped_limit;
    matched.truncate(capped_limit);
    let next_seq = matched.last().map(|ev| ev.seq).unwrap_or(since_seq);
    Ok(EventPollResult {
        occurrences: matched,
        next_seq,
        has_more,
        oldest_seq,
        gap_detected,
    })
}

/// Read-only fetch returning the newest `limit` events (`1..=100`) in ascending `seq` order.
pub fn read_recent_events(
    vault_root: &Path,
    limit: usize,
) -> Result<EventPollResult, VaultError> {
    let capped_limit = limit.clamp(1, 100);
    let Some(jail) = open_existing_vault_root(vault_root)? else {
        return Ok(EventPollResult {
            occurrences: Vec::new(),
            next_seq: 0,
            has_more: false,
            oldest_seq: None,
            gap_detected: false,
        });
    };
    let (mut events, _) = read_events_file_with_highwater(&jail)?;
    events.sort_by_key(|ev| ev.seq);
    let oldest_seq = events.first().map(|ev| ev.seq);
    let has_more = events.len() > capped_limit;
    if events.len() > capped_limit {
        let start = events.len() - capped_limit;
        events.drain(0..start);
    }
    let next_seq = events.last().map(|ev| ev.seq).unwrap_or(0);
    Ok(EventPollResult {
        occurrences: events,
        next_seq,
        has_more,
        oldest_seq,
        gap_detected: false,
    })
}

/// Canonical `SEP-3415` `events/list` metadata for all graph coordination event types.
pub fn sep3415_event_catalog() -> Vec<Value> {
    GraphEventKind::ALL
        .iter()
        .map(|kind| {
            json!({
                "name": kind.sep3415_name(),
                "kind": kind.as_str(),
                "description": kind.description(),
                "deliveryModes": ["poll"],
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "cursor": { "type": "string", "description": "Last seen monotonic seq cursor (decimal u64)." },
                        "limit": { "type": "integer", "minimum": 1, "maximum": 100, "default": 20 }
                    },
                    "additionalProperties": false
                },
                "payloadSchema": {
                    "type": "object",
                    "properties": {
                        "seq": { "type": "integer" },
                        "event_id": { "type": "string" },
                        "kind": { "type": "string" },
                        "harness_id": { "type": "string" },
                        "session_id": { "type": "string" },
                        "correlation_id": { "type": "string" },
                        "hop_count": { "type": "integer", "maximum": MAX_COORDINATION_HOPS },
                        "summary": { "type": "string" },
                        "touched_files": { "type": "array", "items": { "type": "string" } },
                        "touched_symbols": { "type": "array", "items": { "type": "string" } },
                        "impacted_sessions": { "type": "array", "items": { "type": "string" } },
                        "untrusted_data": { "type": "boolean", "const": true }
                    },
                    "required": ["seq", "event_id", "kind", "untrusted_data"]
                }
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc3339_roundtrip_and_offsets() {
        let ts = format_epoch_secs_rfc3339(1_766_500_000);
        assert_eq!(parse_rfc3339_epoch_secs(&ts), Some(1_766_500_000));
        let plus_one = "2025-12-23T15:26:40+01:00";
        let utc_eq = "2025-12-23T14:26:40Z";
        assert_eq!(
            parse_rfc3339_epoch_secs(plus_one),
            parse_rfc3339_epoch_secs(utc_eq)
        );
        assert_eq!(parse_rfc3339_epoch_secs("invalid"), None);
    }

    #[test]
    fn event_kind_filter_accepts_snake_and_dotted_names() {
        for kind in GraphEventKind::ALL {
            assert_eq!(GraphEventKind::from_filter_str(kind.as_str()), Some(kind));
            assert_eq!(
                GraphEventKind::from_filter_str(kind.sep3415_name()),
                Some(kind)
            );
        }
        assert_eq!(GraphEventKind::from_filter_str("unknown"), None);
    }
}
