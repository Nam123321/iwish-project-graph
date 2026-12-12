use crate::StoreError;
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use flate2::Compression;
use pg_core::sha256_hex;
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};

/// Wire version of the canonical `lsp_surface` codec.
pub const SURFACE_CODEC_VERSION: u32 = 2;

/// Single exported symbol or registry entry inside a file's LSP closure surface.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct SurfaceDef {
    pub name: String,
    pub qualified_name: String,
    pub label: String,
    pub signature: String,
}

/// Versioned canonical surface object hashed BEFORE compression so byte-equality
/// of exported surfaces implies unchanged dependents during incremental sync.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LspSurfacePayload {
    pub v: u32,
    pub lang: String,
    pub lsp: Vec<SurfaceDef>,
    pub reg: Vec<SurfaceDef>,
    pub py: Option<Vec<String>>,
}

impl LspSurfacePayload {
    /// Builds a canonically sorted surface payload (`v: 2`) for deterministic hashing.
    pub fn canonical(
        lang: impl Into<String>,
        mut lsp: Vec<SurfaceDef>,
        mut reg: Vec<SurfaceDef>,
        mut py: Option<Vec<String>>,
    ) -> Self {
        lsp.sort();
        reg.sort();
        if let Some(ref mut items) = py {
            items.sort();
        }
        Self {
            v: SURFACE_CODEC_VERSION,
            lang: lang.into(),
            lsp,
            reg,
            py,
        }
    }
}

/// Encoded DB row ready for `lsp_surface` persistence (`defs_zstd` carries compressed bytes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodedSurface {
    pub surface_sha: String,
    pub codec_version: u32,
    pub defs_zstd: Vec<u8>,
}

/// Incremental planning decision derived by comparing stored `surface_sha` with current extraction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceDiff {
    MissingRow,
    UnchangedBodyOnly,
    SurfaceChanged,
}

pub(crate) fn compress_blob(raw: &[u8]) -> Result<Vec<u8>, StoreError> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
    encoder
        .write_all(raw)
        .map_err(|e| StoreError::Compression(e.to_string()))?;
    encoder
        .finish()
        .map_err(|e| StoreError::Compression(e.to_string()))
}

pub(crate) fn decompress_blob(blob: &[u8]) -> Result<Vec<u8>, StoreError> {
    let mut decoder = ZlibDecoder::new(blob);
    let mut out = Vec::new();
    decoder
        .read_to_end(&mut out)
        .map_err(|e| StoreError::Compression(e.to_string()))?;
    Ok(out)
}

/// Serializes `payload` deterministically, hashes raw canonical JSON bytes to `surface_sha`,
/// and compresses deterministically. Empty-export files still encode valid empty JSON rows.
pub fn encode_surface(payload: &LspSurfacePayload) -> Result<EncodedSurface, StoreError> {
    if payload.v != SURFACE_CODEC_VERSION {
        return Err(StoreError::SurfaceVersionMismatch(format!(
            "expected v={}, got v={}",
            SURFACE_CODEC_VERSION, payload.v
        )));
    }
    let raw = serde_json::to_vec(payload)?;
    let surface_sha = sha256_hex(&raw);
    let defs_zstd = compress_blob(&raw)?;
    Ok(EncodedSurface {
        surface_sha,
        codec_version: SURFACE_CODEC_VERSION,
        defs_zstd,
    })
}

/// Decompresses and validates a persisted `lsp_surface` row, failing closed on codec drift.
pub fn decode_surface(
    codec_version: u32,
    defs_zstd: &[u8],
) -> Result<LspSurfacePayload, StoreError> {
    if codec_version != SURFACE_CODEC_VERSION {
        return Err(StoreError::SurfaceVersionMismatch(format!(
            "stored codec_version={codec_version}, expected {SURFACE_CODEC_VERSION}"
        )));
    }
    let raw = decompress_blob(defs_zstd)?;
    let payload: LspSurfacePayload = serde_json::from_slice(&raw)?;
    if payload.v != SURFACE_CODEC_VERSION {
        return Err(StoreError::SurfaceVersionMismatch(format!(
            "payload v={}, expected {}",
            payload.v, SURFACE_CODEC_VERSION
        )));
    }
    Ok(payload)
}

/// Classifies whether an edit altered a file's exported surface or only its implementation body.
pub fn diff_surface(stored_sha: Option<&str>, candidate: &EncodedSurface) -> SurfaceDiff {
    match stored_sha {
        None => SurfaceDiff::MissingRow,
        Some(prev) if prev == candidate.surface_sha => SurfaceDiff::UnchangedBodyOnly,
        Some(_) => SurfaceDiff::SurfaceChanged,
    }
}
