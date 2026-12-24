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

static SQLITE_MEMSTATUS_RC: std::sync::OnceLock<i32> = std::sync::OnceLock::new();

/// Configures `SQLITE_CONFIG_MEMSTATUS = 0` once before `sqlite3_initialize` to disable
/// SQLite's global `mem0.mutex` allocation-statistics lock. Per-connection threading mode
/// is configured separately via `SQLITE_OPEN_NO_MUTEX` in `GraphReader::open_immutable_readonly`.
/// Returns `Ok(true)` if configured, `Ok(false)` if SQLite was already initialized (`SQLITE_MISUSE`),
/// or `Err(StoreError::SqliteConfig(code))` on any other return code.
pub fn disable_sqlite_memstatus() -> Result<bool, StoreError> {
    let rc = *SQLITE_MEMSTATUS_RC.get_or_init(|| {
        // SAFETY: `sqlite3_config(SQLITE_CONFIG_MEMSTATUS, 0)` accepts a single `c_int` boolean flag before `sqlite3_initialize`; post-init calls return `SQLITE_MISUSE`.
        unsafe {
            rusqlite::ffi::sqlite3_config(
                rusqlite::ffi::SQLITE_CONFIG_MEMSTATUS,
                0 as core::ffi::c_int,
            )
        }
    });
    match rc {
        rusqlite::ffi::SQLITE_OK => Ok(true),
        rusqlite::ffi::SQLITE_MISUSE => Ok(false),
        other => Err(StoreError::SqliteConfig(other)),
    }
}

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

    #[error("sqlite configuration error: code {0}")]
    SqliteConfig(i32),
}

#[cfg(test)]
mod tests {
    use super::disable_sqlite_memstatus;

    #[test]
    fn disable_sqlite_memstatus_is_idempotent_and_validated() {
        let first = disable_sqlite_memstatus().expect("expected SQLITE_OK or SQLITE_MISUSE");
        let second = disable_sqlite_memstatus().expect("cached call must succeed");
        assert_eq!(first, second);
    }
}
