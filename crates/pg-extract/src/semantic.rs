//! Optional P1 lazy semantic vector scorer (`PGVEC1` external pack, deterministic
//! tokenizer, TF-IDF, SHA-256 Random Indexing, MinHash LSH, and RotSQ 4-bit quantization).
//!
//! Pure safe Rust with zero embedded weights/tables and zero RAM/I/O overhead when disabled.

use crate::{ExtractError, ExtractedNode};
use pg_core::{CoreError, WorkspaceJail};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// Canonical magic header bytes for external lazy semantic vector packs (`PGVEC1\0\0`).
pub const PGVEC_MAGIC: &[u8; 8] = b"PGVEC1\0\0";

/// Default vector dimensionality matching `Random Indexing (768d)` in `AI_AND_AGENTS.md`.
pub const DEFAULT_VECTOR_DIMS: usize = 768;

/// Minimum allowed vector dimension in `RotSqVector` and `SemanticPack`.
pub const MIN_VECTOR_DIMS: usize = 16;

/// Maximum allowed vector dimension in `RotSqVector` and `SemanticPack`.
pub const MAX_VECTOR_DIMS: usize = 4096;

/// Maximum allowed entry count in a `PGVEC1` external vector pack.
pub const MAX_PACK_ENTRIES: usize = 2_000_000;

/// Canonical graph edge type emitted by semantic similarity scoring.
pub const SEMANTIC_EDGE_TYPE: &str = "SEMANTICALLY_RELATED";

const HEADER_BYTES: usize = 32;
const INDEX_ENTRY_BYTES: usize = 32;
const PAYLOAD_META_BYTES: usize = 8;
const RI_SPARSITY: usize = 24;
const MINHASH_NUM_HASHES: usize = 64;
const MINHASH_BAND_WIDTH: usize = 2;
const MINHASH_NUM_BANDS: usize = MINHASH_NUM_HASHES / MINHASH_BAND_WIDTH;
const SIMHASH_NUM_BANDS: usize = 24;
const SIMHASH_BAND_BITS: usize = 5;
const PACK_CACHE_CAP: usize = 8192;

/// Configuration controlling optional P1 semantic similarity edge discovery.
#[derive(Debug, Clone, PartialEq)]
pub struct SemanticIndexConfig {
    pub enabled: bool,
    pub min_similarity: f32,
    pub max_edges_per_node: usize,
}

impl Default for SemanticIndexConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            min_similarity: 0.35,
            max_edges_per_node: 8,
        }
    }
}

/// Lightweight document projection for a graph symbol/node scored by `score_semantically_related`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticDoc {
    pub qualified_name: String,
    pub name: String,
    pub label: String,
    pub signature: String,
    pub doc_text: String,
}

impl SemanticDoc {
    /// Constructs a new `SemanticDoc`.
    pub fn new(
        qualified_name: impl Into<String>,
        name: impl Into<String>,
        label: impl Into<String>,
        signature: impl Into<String>,
        doc_text: impl Into<String>,
    ) -> Self {
        Self {
            qualified_name: qualified_name.into(),
            name: name.into(),
            label: label.into(),
            signature: signature.into(),
            doc_text: doc_text.into(),
        }
    }

    /// Projects an [`ExtractedNode`] into a [`SemanticDoc`].
    pub fn from_extracted_node(node: &ExtractedNode) -> Self {
        Self {
            qualified_name: node.qualified_name.clone(),
            name: node.name.clone(),
            label: node.label.clone(),
            signature: node.signature.clone(),
            doc_text: node.doc_text.clone(),
        }
    }
}

/// Weighted semantic similarity candidate edge (`SEMANTICALLY_RELATED`).
#[derive(Debug, Clone, PartialEq)]
pub struct SemanticEdge {
    pub source_qn: String,
    pub target_qn: String,
    pub edge_type: &'static str,
    pub similarity: f32,
}

impl SemanticEdge {
    /// Serializes canonical edge metadata JSON for `pg_store` persistence.
    pub fn props_json(&self) -> String {
        let score = f64::from(self.similarity).clamp(0.30, 0.90);
        format!(
            r#"{{"method":"rotsq4","provenance":"rotsq4_semantic","confidence":"INFERRED","confidence_score":{:.2},"similarity":{:.4}}}"#,
            score, self.similarity
        )
    }
}

/// Splits camelCase, PascalCase, snake_case, kebab-case, and qualified identifiers into lowercase
/// normalized tokens, filtering single-char noise and pure syntax keywords.
pub fn tokenize_identifier(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut tokens = Vec::new();
    let mut current = String::new();

    for (idx, &ch) in chars.iter().enumerate() {
        if !ch.is_alphanumeric() {
            push_filtered_token(&mut current, &mut tokens);
            continue;
        }

        if !current.is_empty() {
            let prev = chars[idx - 1];
            let next_is_lower = chars.get(idx + 1).is_some_and(|c| c.is_lowercase());
            let split_camel = ch.is_uppercase()
                && (prev.is_lowercase() || prev.is_ascii_digit() || (prev.is_uppercase() && next_is_lower));
            if split_camel {
                push_filtered_token(&mut current, &mut tokens);
            }
        }

        for lc in ch.to_lowercase() {
            current.push(lc);
        }
    }
    push_filtered_token(&mut current, &mut tokens);
    tokens
}

fn push_filtered_token(buf: &mut String, out: &mut Vec<String>) {
    if buf.is_empty() {
        return;
    }
    let tok = std::mem::take(buf);
    if tok.chars().count() < 2 || is_syntax_stop_token(&tok) {
        return;
    }
    out.push(tok);
}

fn is_syntax_stop_token(tok: &str) -> bool {
    matches!(
        tok,
        "fn" | "pub"
            | "let"
            | "mut"
            | "const"
            | "var"
            | "def"
            | "return"
            | "self"
            | "this"
            | "impl"
            | "struct"
            | "class"
            | "enum"
            | "trait"
            | "export"
            | "import"
            | "from"
            | "use"
            | "mod"
            | "crate"
            | "void"
    )
}

/// Computes a deterministic sparse Random Indexing projection vector using `sha2::Sha256`.
///
/// The returned vector has length `dims` and unit L2 norm (when `dims > 0`).
pub fn random_index_vector(term: &str, dims: usize) -> Vec<f32> {
    if dims == 0 {
        return Vec::new();
    }
    let mut vec = vec![0.0f32; dims];
    let k = dims.min(RI_SPARSITY);
    let mut used = BTreeSet::new();
    let mut counter: u32 = 0;

    while used.len() < k {
        let mut hasher = Sha256::new();
        hasher.update(b"pg-ri-v1:");
        hasher.update(term.as_bytes());
        hasher.update(counter.to_le_bytes());
        let digest = hasher.finalize();

        for &chunk in digest.as_slice().as_chunks::<4>().0 {
            if used.len() >= k {
                break;
            }
            let raw = u32::from_le_bytes(chunk);
            let sign = if (raw & 0x8000_0000) == 0 { 1.0 } else { -1.0 };
            let idx = ((raw & 0x7FFF_FFFF) as usize) % dims;
            if used.insert(idx) {
                vec[idx] = sign;
            }
        }
        counter = counter.wrapping_add(1);
    }

    normalize_l2(&mut vec);
    vec
}

fn normalize_l2(vec: &mut [f32]) -> f32 {
    let norm_sq: f32 = vec.iter().map(|v| v * v).sum();
    let norm = norm_sq.sqrt();
    if norm > 0.0 {
        for v in vec.iter_mut() {
            *v /= norm;
        }
    }
    norm
}

/// 64-hash MinHash signature grouped into 32 LSH bands of width 2 for fast candidate pruning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MinHashSignature {
    hashes: [u64; MINHASH_NUM_HASHES],
}

#[inline]
fn u64_from_slice_le(bytes: &[u8]) -> Result<u64, ExtractError> {
    let arr: [u8; 8] = bytes.try_into().map_err(|_| {
        ExtractError::Config("PGVEC1 corrupt 8-byte integer slice".to_string())
    })?;
    Ok(u64::from_le_bytes(arr))
}

#[inline]
fn u32_from_slice_le(bytes: &[u8]) -> Result<u32, ExtractError> {
    let arr: [u8; 4] = bytes.try_into().map_err(|_| {
        ExtractError::Config("PGVEC1 corrupt 4-byte integer slice".to_string())
    })?;
    Ok(u32::from_le_bytes(arr))
}

#[inline]
fn f32_from_slice_le(bytes: &[u8]) -> Result<f32, ExtractError> {
    let arr: [u8; 4] = bytes.try_into().map_err(|_| {
        ExtractError::Config("PGVEC1 corrupt 4-byte float slice".to_string())
    })?;
    Ok(f32::from_le_bytes(arr))
}

impl MinHashSignature {
    /// Builds a deterministic MinHash signature from an iterator of feature strings.
    pub fn from_features<'a>(features: impl IntoIterator<Item = &'a str>) -> Self {
        let mut hashes = [u64::MAX; MINHASH_NUM_HASHES];
        for feat in features {
            let digest = Sha256::digest(feat.as_bytes());
            let h1 = u64::from_le_bytes([
                digest[0], digest[1], digest[2], digest[3], digest[4], digest[5], digest[6],
                digest[7],
            ]);
            let h2 = u64::from_le_bytes([
                digest[8], digest[9], digest[10], digest[11], digest[12], digest[13], digest[14],
                digest[15],
            ]);
            for (k, slot) in hashes.iter_mut().enumerate() {
                let mixed = splitmix64(
                    h1.wrapping_add((k as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
                        ^ h2.rotate_left((k % 63) as u32),
                );
                if mixed < *slot {
                    *slot = mixed;
                }
            }
        }
        Self { hashes }
    }

    /// Returns `(band_index, band_hash)` keys for LSH bucket indexing.
    pub fn band_keys(&self) -> [(usize, u64); MINHASH_NUM_BANDS] {
        let mut keys = [(0usize, 0u64); MINHASH_NUM_BANDS];
        for (band_idx, slot) in keys.iter_mut().enumerate() {
            let base = band_idx * MINHASH_BAND_WIDTH;
            let a = self.hashes[base];
            let b = self.hashes[base + 1];
            let band_hash = splitmix64(a ^ b.rotate_left(17).wrapping_add(band_idx as u64));
            *slot = (band_idx, band_hash);
        }
        keys
    }

    /// Estimates Jaccard similarity between two MinHash signatures (`[0.0, 1.0]`).
    pub fn estimated_jaccard(&self, other: &Self) -> f32 {
        let matches = self
            .hashes
            .iter()
            .zip(other.hashes.iter())
            .filter(|(a, b)| a == b)
            .count();
        matches as f32 / MINHASH_NUM_HASHES as f32
    }
}

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

/// RotSQ 4-bit symmetrically quantized vector using a 2-stage orthogonal Block-Hadamard +
/// deterministic coordinate-permutation rotation.
#[derive(Debug, Clone, PartialEq)]
pub struct RotSqVector {
    dims: usize,
    scale: f32,
    q_norm: f32,
    packed: Vec<u8>,
}

impl RotSqVector {
    /// Quantizes an `f32` vector into a 4-bit symmetric `RotSqVector`.
    pub fn quantize(vector: &[f32]) -> Result<Self, ExtractError> {
        let dims = vector.len();
        validate_dims(dims)?;
        if vector.iter().any(|v| !v.is_finite()) {
            return Err(ExtractError::Config(
                "cannot quantize vector containing NaN or infinity".to_string(),
            ));
        }

        let packed_len = dims.div_ceil(2);
        let mut buf = vector.to_vec();
        let norm = normalize_l2(&mut buf);
        if norm == 0.0 {
            return Ok(Self {
                dims,
                scale: 0.0,
                q_norm: 0.0,
                packed: vec![0x77; packed_len],
            });
        }

        let plan = OrthogonalPlan::for_dims(dims);
        plan.forward(&mut buf);

        let max_abs = buf.iter().fold(0.0f32, |acc, &v| acc.max(v.abs()));
        if max_abs == 0.0 {
            return Ok(Self {
                dims,
                scale: 0.0,
                q_norm: 0.0,
                packed: vec![0x77; packed_len],
            });
        }

        let scale = max_abs / 7.0;
        let mut packed = vec![0x77u8; packed_len];
        let mut q_norm_sq: i64 = 0;

        for (idx, &val) in buf.iter().enumerate() {
            let q = (val / scale).round().clamp(-7.0, 7.0) as i8;
            q_norm_sq += i64::from(q) * i64::from(q);
            let nibble = (q + 7) as u8;
            let byte_idx = idx / 2;
            if idx.is_multiple_of(2) {
                packed[byte_idx] = (packed[byte_idx] & 0xF0) | (nibble & 0x0F);
            } else {
                packed[byte_idx] = (packed[byte_idx] & 0x0F) | ((nibble & 0x0F) << 4);
            }
        }

        Ok(Self {
            dims,
            scale,
            q_norm: (q_norm_sq as f32).sqrt(),
            packed,
        })
    }

    fn from_parts(dims: usize, scale: f32, q_norm: f32, packed: Vec<u8>) -> Result<Self, ExtractError> {
        validate_dims(dims)?;
        if !scale.is_finite() || scale < 0.0 || !q_norm.is_finite() || q_norm < 0.0 {
            return Err(ExtractError::Config(
                "corrupt RotSQ metadata (invalid scale or norm)".to_string(),
            ));
        }
        let expected_len = dims.div_ceil(2);
        if packed.len() != expected_len {
            return Err(ExtractError::Config(format!(
                "corrupt RotSQ payload length: expected {expected_len}, got {}",
                packed.len()
            )));
        }
        for idx in 0..dims {
            let nib = unpack_nibble(&packed, idx);
            if nib > 14 {
                return Err(ExtractError::Config(format!(
                    "corrupt RotSQ nibble value {nib} (> 14) at index {idx}"
                )));
            }
        }
        Ok(Self {
            dims,
            scale,
            q_norm,
            packed,
        })
    }

    /// Reconstructs the approximate `f32` vector in original unrotated coordinates.
    pub fn dequantize(&self) -> Vec<f32> {
        if self.scale == 0.0 || self.q_norm == 0.0 {
            return vec![0.0; self.dims];
        }
        let mut buf = Vec::with_capacity(self.dims);
        for idx in 0..self.dims {
            let q = unpack_nibble(&self.packed, idx) as i8 - 7;
            buf.push(f32::from(q) * self.scale);
        }
        let plan = OrthogonalPlan::for_dims(self.dims);
        plan.inverse(&mut buf);
        buf
    }

    /// Computes quantized cosine similarity (`[-1.0, 1.0]`) directly over packed 4-bit nibbles.
    pub fn cosine_similarity(&self, other: &Self) -> f32 {
        if self.dims != other.dims || self.q_norm == 0.0 || other.q_norm == 0.0 {
            return 0.0;
        }
        let mut dot: i32 = 0;
        for idx in 0..self.dims {
            let qa = unpack_nibble(&self.packed, idx) as i32 - 7;
            let qb = unpack_nibble(&other.packed, idx) as i32 - 7;
            dot += qa * qb;
        }
        let denom = self.q_norm * other.q_norm;
        if denom == 0.0 {
            0.0
        } else {
            (dot as f32 / denom).clamp(-1.0, 1.0)
        }
    }

    /// Returns the vector dimensionality.
    pub fn dims(&self) -> usize {
        self.dims
    }

    /// Returns the packed 4-bit nibble slice.
    pub fn packed_bytes(&self) -> &[u8] {
        &self.packed
    }

    /// Returns total serialized payload footprint in bytes (`8 + packed.len()`).
    pub fn storage_bytes(&self) -> usize {
        PAYLOAD_META_BYTES + self.packed.len()
    }

    /// Returns rotated SimHash LSH band keys derived from quantized coordinate signs.
    fn simhash_band_keys(&self) -> [(usize, u64); SIMHASH_NUM_BANDS] {
        let mut keys = [(0usize, 0u64); SIMHASH_NUM_BANDS];
        for (band_idx, slot) in keys.iter_mut().enumerate() {
            let mut bits: u64 = 0;
            for bit_offset in 0..SIMHASH_BAND_BITS {
                let dim_idx = (band_idx * SIMHASH_BAND_BITS + bit_offset) % self.dims;
                let nib = unpack_nibble(&self.packed, dim_idx);
                if nib >= 7 {
                    bits |= 1u64 << bit_offset;
                }
            }
            *slot = (band_idx, bits);
        }
        keys
    }
}

#[inline]
fn unpack_nibble(packed: &[u8], idx: usize) -> u8 {
    let b = packed[idx / 2];
    if idx.is_multiple_of(2) {
        b & 0x0F
    } else {
        (b >> 4) & 0x0F
    }
}

fn validate_dims(dims: usize) -> Result<(), ExtractError> {
    if !(MIN_VECTOR_DIMS..=MAX_VECTOR_DIMS).contains(&dims) {
        return Err(ExtractError::Config(format!(
            "semantic vector dims {dims} outside bounds [{MIN_VECTOR_DIMS}, {MAX_VECTOR_DIMS}]"
        )));
    }
    Ok(())
}

/// Deterministic 2-stage orthogonal transform (Rademacher sign flip -> power-of-2 Block-FWHT ->
/// Fisher-Yates permutation -> Rademacher sign flip -> power-of-2 Block-FWHT).
struct OrthogonalPlan {
    signs_1: Vec<f32>,
    signs_2: Vec<f32>,
    perm: Vec<usize>,
    block_sizes: Vec<usize>,
}

impl OrthogonalPlan {
    fn for_dims(dims: usize) -> Self {
        let signs_1 = deterministic_signs(dims, b"pg-rotsq-s1");
        let signs_2 = deterministic_signs(dims, b"pg-rotsq-s2");
        let perm = deterministic_permutation(dims, b"pg-rotsq-perm");
        let block_sizes = decompose_power_of_two_blocks(dims);
        Self {
            signs_1,
            signs_2,
            perm,
            block_sizes,
        }
    }

    fn forward(&self, buf: &mut [f32]) {
        apply_signs(buf, &self.signs_1);
        apply_block_fwht(buf, &self.block_sizes);
        apply_perm(buf, &self.perm);
        apply_signs(buf, &self.signs_2);
        apply_block_fwht(buf, &self.block_sizes);
    }

    fn inverse(&self, buf: &mut [f32]) {
        apply_block_fwht(buf, &self.block_sizes);
        apply_signs(buf, &self.signs_2);
        apply_inv_perm(buf, &self.perm);
        apply_block_fwht(buf, &self.block_sizes);
        apply_signs(buf, &self.signs_1);
    }
}

fn decompose_power_of_two_blocks(mut rem: usize) -> Vec<usize> {
    let mut blocks = Vec::new();
    while rem > 0 {
        let pow2 = 1usize << (usize::BITS - 1 - rem.leading_zeros());
        blocks.push(pow2);
        rem -= pow2;
    }
    blocks
}

fn deterministic_signs(dims: usize, domain: &[u8]) -> Vec<f32> {
    let mut signs = Vec::with_capacity(dims);
    let mut counter: u32 = 0;
    while signs.len() < dims {
        let mut hasher = Sha256::new();
        hasher.update(domain);
        hasher.update((dims as u32).to_le_bytes());
        hasher.update(counter.to_le_bytes());
        let digest = hasher.finalize();
        for &byte in digest.iter() {
            for bit in 0..8 {
                if signs.len() >= dims {
                    break;
                }
                let s = if ((byte >> bit) & 1) == 0 { 1.0 } else { -1.0 };
                signs.push(s);
            }
        }
        counter = counter.wrapping_add(1);
    }
    signs
}

fn deterministic_permutation(dims: usize, domain: &[u8]) -> Vec<usize> {
    let mut perm: Vec<usize> = (0..dims).collect();
    for i in (1..dims).rev() {
        let mut hasher = Sha256::new();
        hasher.update(domain);
        hasher.update((dims as u32).to_le_bytes());
        hasher.update((i as u32).to_le_bytes());
        let digest = hasher.finalize();
        let raw = u64::from_le_bytes([
            digest[0], digest[1], digest[2], digest[3], digest[4], digest[5], digest[6], digest[7],
        ]);
        let j = (raw as usize) % (i + 1);
        perm.swap(i, j);
    }
    perm
}

fn apply_signs(buf: &mut [f32], signs: &[f32]) {
    for (v, &s) in buf.iter_mut().zip(signs.iter()) {
        *v *= s;
    }
}

fn apply_perm(buf: &mut [f32], perm: &[usize]) {
    let copy = buf.to_vec();
    for (dst, &src_idx) in buf.iter_mut().zip(perm.iter()) {
        *dst = copy[src_idx];
    }
}

fn apply_inv_perm(buf: &mut [f32], perm: &[usize]) {
    let copy = buf.to_vec();
    for (&src_val, &dst_idx) in copy.iter().zip(perm.iter()) {
        buf[dst_idx] = src_val;
    }
}

fn apply_block_fwht(buf: &mut [f32], block_sizes: &[usize]) {
    let mut offset = 0;
    for &bsize in block_sizes {
        fwht_normalized(&mut buf[offset..offset + bsize]);
        offset += bsize;
    }
}

fn fwht_normalized(slice: &mut [f32]) {
    let n = slice.len();
    if n <= 1 {
        return;
    }
    let mut len = 1;
    while len < n {
        let step = len * 2;
        for start in (0..n).step_by(step) {
            for i in 0..len {
                let a = slice[start + i];
                let b = slice[start + i + len];
                slice[start + i] = a + b;
                slice[start + i + len] = a - b;
            }
        }
        len = step;
    }
    let inv_sqrt = 1.0 / (n as f32).sqrt();
    for v in slice.iter_mut() {
        *v *= inv_sqrt;
    }
}

#[inline]
fn term_hash_128(term: &str) -> [u8; 16] {
    let digest = Sha256::digest(term.as_bytes());
    let mut out = [0u8; 16];
    out.copy_from_slice(&digest[0..16]);
    out
}

enum PackBacking {
    InMemory {
        entries: BTreeMap<[u8; 16], RotSqVector>,
    },
    LazyFile {
        file: Mutex<File>,
        entry_count: usize,
        index_offset: u64,
        data_offset: u64,
        file_len: u64,
        cache: Mutex<HashMap<[u8; 16], Option<RotSqVector>>>,
    },
}

/// Optional external lazy vector pack (`PGVEC1\0\0`) supporting zero-upfront-payload-load
/// lookups and `WorkspaceJail`-validated persistence.
pub struct SemanticPack {
    dims: usize,
    backing: PackBacking,
    lookups: AtomicUsize,
}

impl std::fmt::Debug for SemanticPack {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SemanticPack")
            .field("dims", &self.dims)
            .field("len", &self.len())
            .field("lookups", &self.lookup_count())
            .finish()
    }
}

impl SemanticPack {
    /// Builds an in-memory `SemanticPack` from `(term, vector)` pairs quantized with RotSQ 4-bit.
    pub fn from_vectors(
        dims: usize,
        entries: impl IntoIterator<Item = (String, Vec<f32>)>,
    ) -> Result<Self, ExtractError> {
        validate_dims(dims)?;
        let mut map = BTreeMap::new();
        for (term, vec) in entries {
            if vec.len() != dims {
                return Err(ExtractError::Config(format!(
                    "vector for term '{term}' has dims {}, expected {dims}",
                    vec.len()
                )));
            }
            let key = term_hash_128(&term);
            let qv = RotSqVector::quantize(&vec)?;
            map.insert(key, qv);
        }
        if map.len() > MAX_PACK_ENTRIES {
            return Err(ExtractError::Config(format!(
                "pack entry count {} exceeds max {MAX_PACK_ENTRIES}",
                map.len()
            )));
        }
        Ok(Self {
            dims,
            backing: PackBacking::InMemory { entries: map },
            lookups: AtomicUsize::new(0),
        })
    }

    /// Builds an in-memory `SemanticPack` from pre-quantized `(term, RotSqVector)` pairs.
    pub fn from_quantized_vectors(
        dims: usize,
        entries: impl IntoIterator<Item = (String, RotSqVector)>,
    ) -> Result<Self, ExtractError> {
        validate_dims(dims)?;
        let mut map = BTreeMap::new();
        for (term, qv) in entries {
            if qv.dims() != dims {
                return Err(ExtractError::Config(format!(
                    "quantized vector for term '{term}' has dims {}, expected {dims}",
                    qv.dims()
                )));
            }
            map.insert(term_hash_128(&term), qv);
        }
        if map.len() > MAX_PACK_ENTRIES {
            return Err(ExtractError::Config(format!(
                "pack entry count {} exceeds max {MAX_PACK_ENTRIES}",
                map.len()
            )));
        }
        Ok(Self {
            dims,
            backing: PackBacking::InMemory { entries: map },
            lookups: AtomicUsize::new(0),
        })
    }

    /// Returns the vector dimensionality of this pack.
    pub fn dims(&self) -> usize {
        self.dims
    }

    /// Returns the number of term vectors stored in this pack.
    pub fn len(&self) -> usize {
        match &self.backing {
            PackBacking::InMemory { entries } => entries.len(),
            PackBacking::LazyFile { entry_count, .. } => *entry_count,
        }
    }

    /// Returns `true` when the pack contains zero term entries.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Returns the number of term lookups performed on this pack instance.
    pub fn lookup_count(&self) -> usize {
        self.lookups.load(Ordering::Relaxed)
    }

    /// Saves the pack to `path` using `PGVEC1\0\0` encoding and `WorkspaceJail`-safe path checks.
    pub fn save_to_path(&self, path: impl AsRef<Path>) -> Result<(), ExtractError> {
        let resolved = resolve_safe_standalone_path(path.as_ref())?;
        self.write_to_resolved_path(&resolved)
    }

    /// Saves the pack to `path` strictly contained inside an explicit [`WorkspaceJail`].
    pub fn save_to_path_jailed(
        &self,
        jail: &WorkspaceJail,
        path: impl AsRef<Path>,
    ) -> Result<(), ExtractError> {
        let resolved = jail.resolve(path.as_ref())?;
        self.write_to_resolved_path(&resolved)
    }

    /// Opens an existing `PGVEC1\0\0` pack lazily via `WorkspaceJail`-safe path validation.
    /// Reads and validates only the 32-byte header upfront (`0` payloads loaded).
    pub fn open_lazy(path: impl AsRef<Path>) -> Result<Self, ExtractError> {
        let resolved = resolve_safe_standalone_path(path.as_ref())?;
        Self::open_validated_path(&resolved)
    }

    /// Opens an existing `PGVEC1\0\0` pack lazily inside an explicit [`WorkspaceJail`].
    pub fn open_lazy_jailed(
        jail: &WorkspaceJail,
        path: impl AsRef<Path>,
    ) -> Result<Self, ExtractError> {
        let resolved = jail.resolve(path.as_ref())?;
        Self::open_validated_path(&resolved)
    }

    fn open_validated_path(resolved: &Path) -> Result<Self, ExtractError> {
        let mut file = File::open(resolved)?;
        let file_len = file.metadata()?.len();
        if file_len < HEADER_BYTES as u64 {
            return Err(ExtractError::Config(format!(
                "PGVEC1 file too small ({file_len} bytes < {HEADER_BYTES})"
            )));
        }

        let mut header = [0u8; HEADER_BYTES];
        file.read_exact(&mut header)?;

        if &header[0..8] != PGVEC_MAGIC {
            return Err(ExtractError::Config(
                "invalid PGVEC1 magic header".to_string(),
            ));
        }

        let dims = u32_from_slice_le(&header[8..12])? as usize;
        validate_dims(dims)?;

        let entry_count = u32_from_slice_le(&header[12..16])? as usize;
        if entry_count > MAX_PACK_ENTRIES {
            return Err(ExtractError::Config(format!(
                "PGVEC1 entry_count {entry_count} exceeds max {MAX_PACK_ENTRIES}"
            )));
        }

        let index_offset = u64_from_slice_le(&header[16..24])?;
        let data_offset = u64_from_slice_le(&header[24..32])?;

        let index_bytes = (entry_count as u64)
            .checked_mul(INDEX_ENTRY_BYTES as u64)
            .ok_or_else(|| ExtractError::Config("PGVEC1 index size overflow".to_string()))?;
        let index_end = index_offset
            .checked_add(index_bytes)
            .ok_or_else(|| ExtractError::Config("PGVEC1 index offset overflow".to_string()))?;

        if index_offset < HEADER_BYTES as u64 || index_end > data_offset || data_offset > file_len {
            return Err(ExtractError::Config(
                "corrupt PGVEC1 section offsets exceed file bounds".to_string(),
            ));
        }

        let payload_len = (PAYLOAD_META_BYTES + dims.div_ceil(2)) as u64;
        let min_data_bytes = (entry_count as u64)
            .checked_mul(payload_len)
            .ok_or_else(|| ExtractError::Config("PGVEC1 payload size overflow".to_string()))?;
        let min_file_end = data_offset
            .checked_add(min_data_bytes)
            .ok_or_else(|| ExtractError::Config("PGVEC1 data size overflow".to_string()))?;
        if min_file_end > file_len {
            return Err(ExtractError::Config(
                "truncated PGVEC1 payload section".to_string(),
            ));
        }

        Ok(Self {
            dims,
            backing: PackBacking::LazyFile {
                file: Mutex::new(file),
                entry_count,
                index_offset,
                data_offset,
                file_len,
                cache: Mutex::new(HashMap::new()),
            },
            lookups: AtomicUsize::new(0),
        })
    }

    fn write_to_resolved_path(&self, resolved: &Path) -> Result<(), ExtractError> {
        let entries_owned: BTreeMap<[u8; 16], RotSqVector> = match &self.backing {
            PackBacking::InMemory { entries } => entries.clone(),
            PackBacking::LazyFile {
                file,
                entry_count,
                index_offset,
                data_offset,
                file_len,
                ..
            } => {
                let mut guard = file
                    .lock()
                    .map_err(|_| ExtractError::Config("pack file lock poisoned".to_string()))?;
                read_all_lazy_entries(
                    &mut guard,
                    self.dims,
                    *entry_count,
                    *index_offset,
                    *data_offset,
                    *file_len,
                )?
            }
        };

        let entry_count = entries_owned.len();
        let index_offset = HEADER_BYTES as u64;
        let data_offset = index_offset + (entry_count as u64) * (INDEX_ENTRY_BYTES as u64);
        let payload_len = (PAYLOAD_META_BYTES + self.dims.div_ceil(2)) as u32;

        if let Some(parent) = resolved.parent() {
            fs::create_dir_all(parent)?;
        }

        let mut out = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(resolved)?;

        let mut header = [0u8; HEADER_BYTES];
        header[0..8].copy_from_slice(PGVEC_MAGIC);
        header[8..12].copy_from_slice(&(self.dims as u32).to_le_bytes());
        header[12..16].copy_from_slice(&(entry_count as u32).to_le_bytes());
        header[16..24].copy_from_slice(&index_offset.to_le_bytes());
        header[24..32].copy_from_slice(&data_offset.to_le_bytes());
        out.write_all(&header)?;

        let mut cursor = data_offset;
        for hash in entries_owned.keys() {
            let mut idx_rec = [0u8; INDEX_ENTRY_BYTES];
            idx_rec[0..16].copy_from_slice(hash);
            idx_rec[16..24].copy_from_slice(&cursor.to_le_bytes());
            idx_rec[24..28].copy_from_slice(&payload_len.to_le_bytes());
            idx_rec[28..32].copy_from_slice(&0u32.to_le_bytes());
            out.write_all(&idx_rec)?;
            cursor = cursor
                .checked_add(u64::from(payload_len))
                .ok_or_else(|| ExtractError::Config("PGVEC1 write offset overflow".to_string()))?;
        }

        for qv in entries_owned.values() {
            out.write_all(&qv.scale.to_le_bytes())?;
            out.write_all(&qv.q_norm.to_le_bytes())?;
            out.write_all(&qv.packed)?;
        }
        out.flush()?;
        Ok(())
    }

    /// Lazily looks up the 4-bit quantized vector for `term`.
    pub fn lookup_quantized(&self, term: &str) -> Result<Option<RotSqVector>, ExtractError> {
        self.lookups.fetch_add(1, Ordering::Relaxed);
        let key = term_hash_128(term);
        match &self.backing {
            PackBacking::InMemory { entries } => Ok(entries.get(&key).cloned()),
            PackBacking::LazyFile {
                file,
                entry_count,
                index_offset,
                data_offset,
                file_len,
                cache,
            } => {
                if let Ok(guard) = cache.lock() {
                    if let Some(hit) = guard.get(&key) {
                        return Ok(hit.clone());
                    }
                }
                let result = {
                    let mut guard = file
                        .lock()
                        .map_err(|_| ExtractError::Config("pack file lock poisoned".to_string()))?;
                    binary_search_lazy_entry(
                        &mut guard,
                        &key,
                        self.dims,
                        *entry_count,
                        *index_offset,
                        *data_offset,
                        *file_len,
                    )?
                };
                if let Ok(mut guard) = cache.lock() {
                    if guard.len() >= PACK_CACHE_CAP {
                        guard.clear();
                    }
                    guard.insert(key, result.clone());
                }
                Ok(result)
            }
        }
    }

    /// Lazily looks up and dequantizes the `f32` vector for `term`.
    pub fn lookup_vector(&self, term: &str) -> Result<Option<Vec<f32>>, ExtractError> {
        Ok(self.lookup_quantized(term)?.map(|qv| qv.dequantize()))
    }
}

fn read_all_lazy_entries(
    file: &mut File,
    dims: usize,
    entry_count: usize,
    index_offset: u64,
    data_offset: u64,
    file_len: u64,
) -> Result<BTreeMap<[u8; 16], RotSqVector>, ExtractError> {
    let mut map = BTreeMap::new();
    for i in 0..entry_count {
        let mut idx_rec = [0u8; INDEX_ENTRY_BYTES];
        file.seek(SeekFrom::Start(
            index_offset + (i as u64) * (INDEX_ENTRY_BYTES as u64),
        ))?;
        file.read_exact(&mut idx_rec)?;
        let mut key = [0u8; 16];
        key.copy_from_slice(&idx_rec[0..16]);
        let payload_offset = u64_from_slice_le(&idx_rec[16..24])?;
        let payload_len = u32_from_slice_le(&idx_rec[24..28])?;
        let qv = read_payload_record(file, dims, payload_offset, payload_len, data_offset, file_len)?;
        map.insert(key, qv);
    }
    Ok(map)
}

fn binary_search_lazy_entry(
    file: &mut File,
    target_key: &[u8; 16],
    dims: usize,
    entry_count: usize,
    index_offset: u64,
    data_offset: u64,
    file_len: u64,
) -> Result<Option<RotSqVector>, ExtractError> {
    let mut low = 0usize;
    let mut high = entry_count;
    let mut idx_rec = [0u8; INDEX_ENTRY_BYTES];

    while low < high {
        let mid = low + (high - low) / 2;
        file.seek(SeekFrom::Start(
            index_offset + (mid as u64) * (INDEX_ENTRY_BYTES as u64),
        ))?;
        file.read_exact(&mut idx_rec)?;
        let mid_key: &[u8] = &idx_rec[0..16];
        match mid_key.cmp(target_key.as_slice()) {
            std::cmp::Ordering::Less => low = mid + 1,
            std::cmp::Ordering::Greater => high = mid,
            std::cmp::Ordering::Equal => {
                let payload_offset = u64_from_slice_le(&idx_rec[16..24])?;
                let payload_len = u32_from_slice_le(&idx_rec[24..28])?;
                let qv = read_payload_record(
                    file,
                    dims,
                    payload_offset,
                    payload_len,
                    data_offset,
                    file_len,
                )?;
                return Ok(Some(qv));
            }
        }
    }
    Ok(None)
}

fn read_payload_record(
    file: &mut File,
    dims: usize,
    payload_offset: u64,
    payload_len: u32,
    data_offset: u64,
    file_len: u64,
) -> Result<RotSqVector, ExtractError> {
    let expected_len = (PAYLOAD_META_BYTES + dims.div_ceil(2)) as u32;
    if payload_len != expected_len {
        return Err(ExtractError::Config(format!(
            "corrupt PGVEC1 payload length {payload_len} != expected {expected_len}"
        )));
    }
    let payload_end = payload_offset
        .checked_add(u64::from(payload_len))
        .ok_or_else(|| ExtractError::Config("PGVEC1 payload offset overflow".to_string()))?;
    if payload_offset < data_offset || payload_end > file_len {
        return Err(ExtractError::Config(
            "PGVEC1 payload offset escapes file bounds".to_string(),
        ));
    }

    file.seek(SeekFrom::Start(payload_offset))?;
    let mut buf = vec![0u8; payload_len as usize];
    file.read_exact(&mut buf)?;

    let scale = f32_from_slice_le(&buf[0..4])?;
    let q_norm = f32_from_slice_le(&buf[4..8])?;
    let packed = buf[8..].to_vec();
    RotSqVector::from_parts(dims, scale, q_norm, packed)
}

fn resolve_safe_standalone_path(path: &Path) -> Result<PathBuf, ExtractError> {
    if path.as_os_str().is_empty() {
        return Err(ExtractError::Core(CoreError::PathEscape(
            "empty path".to_string(),
        )));
    }
    for comp in path.components() {
        if matches!(comp, Component::ParentDir) {
            return Err(ExtractError::Core(CoreError::PathEscape(
                path.display().to_string(),
            )));
        }
    }
    let parent = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    let file_name = path
        .file_name()
        .ok_or_else(|| ExtractError::Core(CoreError::PathEscape(path.display().to_string())))?;
    let jail = WorkspaceJail::new(parent)?;
    Ok(jail.resolve(Path::new(file_name))?)
}

struct PreparedDoc {
    qualified_name: String,
    quantized: RotSqVector,
    minhash: MinHashSignature,
}

/// Scores and emits deterministic `SEMANTICALLY_RELATED` candidate edges over `items`.
///
/// When `cfg.enabled == false`, returns immediately with `0` allocations and `0` pack I/O.
pub fn score_semantically_related(
    items: &[SemanticDoc],
    pack: Option<&SemanticPack>,
    cfg: &SemanticIndexConfig,
) -> Vec<SemanticEdge> {
    if !cfg.enabled || items.len() < 2 || cfg.max_edges_per_node == 0 {
        return Vec::new();
    }

    let dims = pack.map(SemanticPack::dims).unwrap_or(DEFAULT_VECTOR_DIMS);
    let mut doc_tf: Vec<BTreeMap<String, f32>> = Vec::with_capacity(items.len());
    let mut df: BTreeMap<String, usize> = BTreeMap::new();

    for item in items {
        let mut tf: BTreeMap<String, f32> = BTreeMap::new();
        accumulate_weighted_tokens(&item.name, 3.0, &mut tf);
        accumulate_weighted_tokens(&item.qualified_name, 1.5, &mut tf);
        accumulate_weighted_tokens(&item.signature, 1.5, &mut tf);
        accumulate_weighted_tokens(&item.doc_text, 1.0, &mut tf);

        for term in tf.keys() {
            *df.entry(term.clone()).or_insert(0) += 1;
        }
        doc_tf.push(tf);
    }

    let doc_count = items.len() as f32;
    let mut prepared: Vec<PreparedDoc> = Vec::with_capacity(items.len());

    for (item, tf) in items.iter().zip(doc_tf.iter()) {
        if item.qualified_name.is_empty() || tf.is_empty() {
            continue;
        }
        let mut dense = vec![0.0f32; dims];
        let mut minhash_feats: Vec<String> = Vec::with_capacity(tf.len());

        for (term, &raw_tf) in tf {
            let term_df = df.get(term).copied().unwrap_or(1) as f32;
            let idf = ((doc_count + 1.0) / (term_df + 1.0)).ln() + 1.0;
            let weight = (1.0 + raw_tf.ln()) * idf;

            let basis = match pack {
                Some(p) => match p.lookup_vector(term) {
                    Ok(Some(ext_vec)) if ext_vec.len() == dims => ext_vec,
                    _ => random_index_vector(term, dims),
                },
                None => random_index_vector(term, dims),
            };

            for (acc, &b) in dense.iter_mut().zip(basis.iter()) {
                *acc += weight * b;
            }
            minhash_feats.push(format!("tok:{term}"));
        }

        let Ok(quantized) = RotSqVector::quantize(&dense) else {
            continue;
        };
        let feat_refs: Vec<&str> = minhash_feats.iter().map(String::as_str).collect();
        let minhash = MinHashSignature::from_features(feat_refs);

        prepared.push(PreparedDoc {
            qualified_name: item.qualified_name.clone(),
            quantized,
            minhash,
        });
    }

    if prepared.len() < 2 {
        return Vec::new();
    }

    // Build LSH candidate buckets from both MinHash lexical bands and RotSQ rotated SimHash bands.
    let mut minhash_buckets: BTreeMap<(usize, u64), Vec<usize>> = BTreeMap::new();
    let mut simhash_buckets: BTreeMap<(usize, u64), Vec<usize>> = BTreeMap::new();

    for (idx, doc) in prepared.iter().enumerate() {
        for key in doc.minhash.band_keys() {
            minhash_buckets.entry(key).or_default().push(idx);
        }
        for key in doc.quantized.simhash_band_keys() {
            simhash_buckets.entry(key).or_default().push(idx);
        }
    }

    let mut candidate_pairs: BTreeSet<(usize, usize)> = BTreeSet::new();
    collect_bucket_pairs(&minhash_buckets, &mut candidate_pairs);
    collect_bucket_pairs(&simhash_buckets, &mut candidate_pairs);

    let min_sim = cfg.min_similarity;
    let mut scored: Vec<SemanticEdge> = Vec::new();
    let mut seen_qn_pairs: BTreeSet<(String, String)> = BTreeSet::new();

    for (i, j) in candidate_pairs {
        let a = &prepared[i];
        let b = &prepared[j];
        if a.qualified_name == b.qualified_name {
            continue;
        }
        let similarity = a.quantized.cosine_similarity(&b.quantized);
        if !similarity.is_finite() || similarity < min_sim {
            continue;
        }
        let (src, tgt) = if a.qualified_name <= b.qualified_name {
            (a.qualified_name.clone(), b.qualified_name.clone())
        } else {
            (b.qualified_name.clone(), a.qualified_name.clone())
        };
        if !seen_qn_pairs.insert((src.clone(), tgt.clone())) {
            continue;
        }
        scored.push(SemanticEdge {
            source_qn: src,
            target_qn: tgt,
            edge_type: SEMANTIC_EDGE_TYPE,
            similarity,
        });
    }

    scored.sort_by(|a, b| {
        b.similarity
            .total_cmp(&a.similarity)
            .then_with(|| a.source_qn.cmp(&b.source_qn))
            .then_with(|| a.target_qn.cmp(&b.target_qn))
    });

    let mut degree: BTreeMap<String, usize> = BTreeMap::new();
    let mut bounded = Vec::with_capacity(scored.len());
    for edge in scored {
        let d_src = degree.get(&edge.source_qn).copied().unwrap_or(0);
        let d_tgt = degree.get(&edge.target_qn).copied().unwrap_or(0);
        if d_src >= cfg.max_edges_per_node || d_tgt >= cfg.max_edges_per_node {
            continue;
        }
        *degree.entry(edge.source_qn.clone()).or_insert(0) += 1;
        *degree.entry(edge.target_qn.clone()).or_insert(0) += 1;
        bounded.push(edge);
    }

    bounded
}

fn accumulate_weighted_tokens(text: &str, weight: f32, tf: &mut BTreeMap<String, f32>) {
    for tok in tokenize_identifier(text) {
        *tf.entry(tok).or_insert(0.0) += weight;
    }
}

fn collect_bucket_pairs(
    buckets: &BTreeMap<(usize, u64), Vec<usize>>,
    out: &mut BTreeSet<(usize, usize)>,
) {
    for members in buckets.values() {
        if members.len() < 2 {
            continue;
        }
        for pos_a in 0..members.len() {
            for pos_b in (pos_a + 1)..members.len() {
                let i = members[pos_a];
                let j = members[pos_b];
                if i < j {
                    out.insert((i, j));
                } else if j < i {
                    out.insert((j, i));
                }
            }
        }
    }
}
