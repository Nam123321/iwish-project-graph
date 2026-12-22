//! Polyglot tiered AST extractors, two-pass cross-file symbol/call resolver,
//! and incremental `lsp_surface` repair planner.

pub mod annotations;
pub mod lang_markdown;
pub mod lang_polyglot;
pub mod lang_python;
pub mod lang_rust;
pub mod lang_schema;
pub mod lang_ts;
pub mod model;
pub mod registry;
pub mod resolver;
pub mod semantic;

pub use model::{
    module_qn_from_rel_path, CoverageFault, ExtractContext, ExtractedNode, FileExtraction,
    ImportSpec, LanguageExtractor, RefKind, UnresolvedRef,
};
pub use pg_core::segments::{build_node_segments, fold_latin_diacritics, split_identifier_segments};
pub use pg_store::{EncodedSurface, SurfaceDiff};
pub use registry::ExtractorRegistry;
pub use resolver::{index_files, index_files_with_reader, index_workspace, plan_surface_repair};
pub use semantic::{
    score_semantically_related, RotSqVector, SemanticDoc, SemanticEdge, SemanticIndexConfig,
    SemanticPack,
};

/// Summary metrics emitted after a two-pass workspace or incremental file index run.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IndexReport {
    pub indexed_files: usize,
    pub nodes_upserted: usize,
    pub edges_upserted: usize,
    pub annotations_upserted: usize,
    pub parse_partial: usize,
    pub parse_unusable: usize,
    pub skipped_files: usize,
}

/// Incremental `lsp_surface` `v:2` comparison result for a single modified/candidate file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SurfaceRepairPlan {
    pub rel_path: String,
    pub diff: SurfaceDiff,
    pub encoded_surface: EncodedSurface,
    pub previous_sha: Option<String>,
}

impl SurfaceRepairPlan {
    /// Returns `true` when dependents must be re-resolved (`MissingRow` or `SurfaceChanged`).
    pub fn requires_closure_repair(&self) -> bool {
        matches!(
            self.diff,
            SurfaceDiff::MissingRow | SurfaceDiff::SurfaceChanged
        )
    }
}

/// Canonical error type for `pg-extract` operations.
#[derive(Debug, thiserror::Error)]
pub enum ExtractError {
    #[error("core error: {0}")]
    Core(#[from] pg_core::CoreError),

    #[error("store error: {0}")]
    Store(#[from] pg_store::StoreError),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("config error: {0}")]
    Config(String),
}
