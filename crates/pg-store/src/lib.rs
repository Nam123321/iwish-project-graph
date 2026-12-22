//! SQLite persistence, Zstd `lsp_surface` closure-repair codec, `local_name_gen` edge
//! deduplication, single-writer WAL -> `DELETE` sealing, and `< 15 ms` immutable direct reads.

pub mod confidence;
pub mod lsp_surface;
pub mod reader;
pub mod schema;
pub mod writer;

pub use confidence::{
    classify_edge_confidence, classify_edge_props, extract_provenance_from_props, EdgeConfidence,
};

pub use lsp_surface::{
    decode_surface, diff_surface, encode_surface, EncodedSurface, LspSurfacePayload, SurfaceDef,
    SurfaceDiff, SURFACE_CODEC_VERSION,
};
pub use reader::{EnclosingSymbolRow, GraphReader, NeighborHit, NodeSearchHit, StoreStats};
pub use writer::{
    AnnotationInput, CoverageInput, EdgeInput, FileHashInput, GraphWriter, NodeInput,
    ObservedCallInput, ScipEdgeInput,
};

/// Canonical error type for `pg-store`.
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("compression codec error: {0}")]
    Compression(String),

    #[error("lsp_surface codec version mismatch: {0}")]
    SurfaceVersionMismatch(String),

    #[error("seal failed: expected DELETE journal_mode, got {0}")]
    SealFailed(String),
}
