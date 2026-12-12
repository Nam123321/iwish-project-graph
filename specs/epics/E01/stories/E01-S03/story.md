---
id: E01-S03
epic: E01
title: "Zstd lsp_surface v2 Codec & <15ms Immutable Read-Only Reader"
status: completed
fr_refs: ["FR-04", "FR-05"]
wcs: 4
target_files:
  - crates/pg-store/src/lsp_surface.rs
  - crates/pg-store/src/reader.rs
---
# `E01-S03` — Zstd `lsp_surface` v:2 Codec & `< 15 ms` Immutable Read-Only Reader

## Acceptance Criteria (`Given / When / Then`)
1. **Given** an exported `LspSurfacePayload` (`v: 2`) or an empty-export file surface, **When** `encode_surface` & `GraphWriter::upsert_lsp_surface` persist it, **Then** `surface_sha` is computed on canonical uncompressed bytes before Zstd compression, explicit empty-surface rows remain distinct from absent files, and `codec_version != 2` fails decoding closed (`Err(StoreError::SurfaceVersionMismatch)`).
2. **Given** a sealed `DELETE`-mode SQLite DB, **When** `GraphReader::open_immutable_readonly` executes FTS5 node queries and neighbor lookups without spawning any daemon, **Then** a single read completes in `< 15 ms` AND `16` concurrent reader threads complete `16/16` with `0` `SQLITE_BUSY` errors.
