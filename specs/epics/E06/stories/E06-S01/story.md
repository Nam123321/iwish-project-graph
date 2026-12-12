---
id: E06-S01
epic: E06
title: "P1 Optional Lazy Semantic Vectors (PGVEC1, MinHash, Random Indexing, RotSQ 4-Bit)"
status: completed
fr_refs: ["FR-12"]
wcs: 3
target_files:
  - crates/pg-extract/src/semantic.rs
  - crates/pg-extract/src/lib.rs
  - crates/pg-extract/tests/semantic_invariants.rs
---
# `E06-S01` — P1 Optional Lazy Semantic Vectors

## Acceptance Criteria (`Given / When / Then`)
1. **Given** `SemanticIndexConfig { enabled: false, .. }`, **When** `score_semantically_related` is called even with an external pack path or candidate documents, **Then** it acts as a zero-cost no-op emitting `0` edges and performing `0` pack I/O, while keeping `0` embedded weights/tables in the `pg-extract` binary.
2. **Given** symbols and docstrings with `camelCase` and `snake_case` identifiers, **When** tokenized, TF-IDF weighted, projected via deterministic `sha2::Sha256` Random Indexing, pruned with MinHash + rotated LSH bands, and quantized via RotSQ 4-bit symmetric quantization (`RotSqVector`), **Then** quantized cosine similarity preserves ranking between related vs unrelated symbols deterministically across repeated runs and input permutations.
3. **Given** an external vector pack saved via `SemanticPack::save_to_path` and opened lazily via `SemanticPack::open_lazy`, **When** validated through `WorkspaceJail`-safe path checks, **Then** the `PGVEC1\0\0` magic header and bounded dimensions/payloads are enforced fail-closed, corrupt or escaping paths are rejected, and domain-similar identifiers (`auth_verify_jwt` <-> `validate_token_signature`) surface `SEMANTICALLY_RELATED` edges deterministically.
4. **Given** `SemanticIndexConfig { enabled: true, min_similarity, max_edges_per_node }`, **When** `score_semantically_related` runs, **Then** emitted `SemanticEdge` records carry `edge_type == "SEMANTICALLY_RELATED"`, respect `similarity >= min_similarity` and per-node degree bounds `<= max_edges_per_node`, and sort deterministically in pure safe Rust with zero new Cargo dependencies.
