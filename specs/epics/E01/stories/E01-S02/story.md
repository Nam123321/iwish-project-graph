---
id: E01-S02
epic: E01
title: "pg-store SQLite DDL, local_name_gen Dedup & WAL -> DELETE Seal"
status: completed
fr_refs: ["FR-04", "FR-05"]
wcs: 4
target_files:
  - crates/pg-store/Cargo.toml
  - crates/pg-store/src/lib.rs
  - crates/pg-store/src/schema.rs
  - crates/pg-store/src/writer.rs
---
# `E01-S02` — `pg-store` SQLite DDL, `local_name_gen` Dedup & WAL -> `DELETE` Seal

## Acceptance Criteria (`Given / When / Then`)
1. **Given** a module importing two named symbols from the same target module (`a` and `b`), **When** `GraphWriter::upsert_edges` inserts both `IMPORTS` edges, **Then** both persist as distinct rows via `local_name_gen` (`#768`), while exact duplicate `(source_id, target_id, type, local_name_gen)` deduplicates idempotently.
2. **Given** edges with mostly `NULL` `url_path` and HTTP edges with populated `url_path`, **When** `schema::init_schema` creates `idx_edges_url_path`, **Then** only non-null `url_path` rows enter the partial index.
3. **Given** a single-writer WAL transaction populating nodes, edges, FTS5 rows, and `store_meta`, **When** `GraphWriter::seal_to_delete_mode` commits and seals, **Then** `PRAGMA journal_mode` returns `"delete"`, `-wal`/`-shm` sidecars are removed, and `mutation_gen` advances atomically.
