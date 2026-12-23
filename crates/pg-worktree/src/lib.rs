//! Multi-worktree `Base Snapshot + Git-Delta Overlay` manager, lock-free UNION reader,
//! and repo-relative cross-worktree diff engine.

pub mod analytics;
pub mod compare;
pub mod delta;
pub mod manifest;
pub mod overlay;
pub mod swarm;

pub use analytics::{
    analyze_graph, analyze_graph_with_churn, analyze_overlay, analyze_overlay_with_repo,
    classify_layer_hint, compute_git_file_churn, is_harness_meta_path, is_trivial_god_symbol,
    CommunitySummary, GodNodeSummary, GraphAnalyticsReport, LeidenConfig,
};

pub use compare::{compare_overlays, GraphDiff, ModifiedNode};
pub use delta::{
    compute_nongit_delta, detect_git_delta, materialize_delta_overlay_with, open_coordinator_lock,
    with_coordinator_lock, DeltaMaterializeReport, GitDelta, DELTA_BUDGET_BYTES,
};
pub use manifest::{
    manifest_path, read_manifest, resolve_base_commit, write_manifest, WorktreeManifest,
    WorktreeOverlayEntry,
};
pub use overlay::{
    EnclosingSymbolHit, OverlayAnnotation, OverlayEdge, OverlayNode, OverlayReader, OverlayStats,
    StalenessReport,
};
pub use swarm::{build_swarm_env_descriptor, doctor_overlay, OverlayDoctorReport, SwarmEnvDescriptor};

/// Canonical error type for `pg-worktree` operations.
#[derive(Debug, thiserror::Error)]
pub enum WorktreeError {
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

    #[error("git command failed: {0}")]
    GitFailed(String),
}
