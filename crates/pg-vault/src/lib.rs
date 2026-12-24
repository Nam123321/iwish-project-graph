//! Dual-Layer Federated Vault combining plain Markdown/JSONL session & handoff files
//! (`PG_VAULT_DIR`) with SQLite FTS5 indexing, `vault_links`, and IDPI provenance tagging.

pub mod bridge;
pub mod events;
pub mod index;
pub mod layer1;
pub mod links;
pub mod patterns;
pub mod portable;
pub mod provenance;

pub use bridge::{
    bridge_native_artifacts, bridge_native_artifacts_with_axis, create_checkpoint,
    create_checkpoint_with_options, evaluate_freshness, read_artifact_bridge,
    refresh_bridge_pointer, register_native_artifact_pointer, scan_native_artifacts,
    ArtifactBridgeRecord, BridgeRefreshInput, BridgeSyncReport, CheckpointInput, CheckpointOutcome,
    FreshnessItem, FreshnessReport, FreshnessStatus, NativeArtifactPointer,
};
pub use events::{
    append_coordination_event, clamp_lease_ttl, enforce_hop_limit, format_epoch_secs_rfc3339,
    now_epoch_secs, parse_rfc3339_epoch_secs, read_events_since, read_recent_events,
    sep3415_event_catalog, EventPollResult, GraphCoordinationEvent, GraphEventKind, NewGraphEvent,
    DEFAULT_LEASE_TTL_SECS, EVENTS_LOG_FILENAME, MAX_COORDINATION_HOPS, MAX_EVENT_ITEM_CHARS,
    MAX_EVENT_LIST_ITEMS, MAX_EVENT_LOG_ENTRIES, MAX_EVENT_SUMMARY_CHARS, MAX_LEASE_TTL_SECS,
    MIN_LEASE_TTL_SECS,
};
pub use index::{search_vault, sync_vault_index, VaultSearchFilters, VaultSearchHit, VaultSyncStats};
pub use layer1::{
    claim_paths, claim_paths_and_detect_overlaps, detect_lease_blast_radius_overlaps,
    enqueue_handoff, format_session_capsule_md, list_session_capsules, parse_session_capsule_md,
    publish_session_capsule, read_handoff, read_handoff_queue, read_handoff_queue_enveloped,
    read_session_capsule, read_timeline, read_timeline_enveloped, read_vault_sessions,
    read_vault_sessions_enveloped, release_lease, release_paths, transition_handoff,
    transition_handoff_with_result, validate_safe_id, BlastRadiusWarning, HandoffRecord,
    HandoffStatus, PathClaim, SessionCapsule, TimelineEvent, VaultSessionsState,
};
pub use links::{
    link_vault_to_graph, query_vault_links, query_vault_links_filtered, VaultLinkHit,
    VaultLinkStats,
};
pub use patterns::{
    format_pattern_entry_md, list_pattern_entries, parse_pattern_entry_md, publish_pattern_entry,
    read_pattern_entry, snapshot_code_refs, supersede_pattern_entry, CodeRefSnapshot,
    VaultPatternEntry, VaultPatternKind,
};
pub use portable::{
    cap_write_time_text, ensure_idpi_fence, pack_portable_capsules, read_portable_capsule,
    read_vault_routing_index, rebuild_vault_routing_index, sanitize_portable_filename,
    PortablePackItem, PortablePackReport, PortableReadResult, VaultRoutingEntry, VaultRoutingIndex,
    DEFAULT_PORTABLE_DIR_REL, DEFAULT_ROUTING_INDEX_MAX_BYTES, IDPI_FENCE_HEADER,
    WRITE_TIME_CAPSULE_MAX_CHARS,
};
pub use provenance::{
    scrub_and_cap_text, truncate_chars, ProvenanceEnvelope, MAX_INLINE_TEXT_CHARS,
};

/// Canonical error type for `pg-vault` operations.
#[derive(Debug, thiserror::Error)]
pub enum VaultError {
    #[error("core error: {0}")]
    Core(#[from] pg_core::CoreError),

    #[error("store error: {0}")]
    Store(#[from] pg_store::StoreError),

    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("yaml error: {0}")]
    Yaml(String),

    #[error("vault path escape or symlink rejected: {0}")]
    PathEscape(String),

    #[error("invalid vault identifier: {0}")]
    InvalidId(String),

    #[error("invalid vault document format: {0}")]
    InvalidFormat(String),

    #[error("invalid handoff state transition: {from} -> {to}")]
    InvalidTransition { from: String, to: String },

    #[error("vault record not found: {0}")]
    NotFound(String),

    #[error("vault conflict: {0}")]
    Conflict(String),

    #[error("coordination loop breaker exceeded: {0}")]
    LoopBreakerExceeded(String),
}

impl From<serde_saphyr::Error> for VaultError {
    fn from(err: serde_saphyr::Error) -> Self {
        Self::Yaml(err.to_string())
    }
}

impl From<serde_saphyr::SerializeError> for VaultError {
    fn from(err: serde_saphyr::SerializeError) -> Self {
        Self::Yaml(err.to_string())
    }
}
