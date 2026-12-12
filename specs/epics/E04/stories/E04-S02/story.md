---
id: E04-S02
epic: E04
title: "Layer 2 vault-index.sqlite FTS5 Indexer & Layer 1 Fallback"
status: completed
fr_refs: ["FR-07"]
wcs: 3
target_files:
  - crates/pg-vault/src/index.rs
  - crates/pg-vault/tests/vault_invariants.rs
---
# `E04-S02` — Layer 2 `vault-index.sqlite` FTS5 Indexer & Layer 1 Fallback

## Acceptance Criteria (`Given / When / Then`)
1. **Given** Layer 1 `sessions/**/*.md` capsules and `handoff-queue.jsonl` entries, **When** `sync_vault_index` creates or opens `vault-index.sqlite` (`PRAGMA busy_timeout = 5000; PRAGMA journal_mode = WAL;`), **Then** `vault_docs`, `vault_links`, and `vault_fts` (`unicode61 remove_diacritics 2`) match `specs/DATA_AND_API.md` §2.2 DDL.
2. **Given** subsequent `sync_vault_index` runs after unchanged, modified, or deleted Layer 1 files, **When** content SHA-256 hashes are compared via `pg_core::sha256_hex`, **Then** unchanged rows are skipped, modified/new docs are upserted, and deleted Layer 1 docs are pruned from `vault_docs`, `vault_fts`, and `vault_links`.
3. **Given** `search_vault` queries with optional metadata filters (`harness_id`, `kind`, `branch`, `worktree_id`), **When** `vault-index.sqlite` is populated it ranks via FTS5 BM25 (`sqlite_fts5`), and **When** `vault-index.sqlite` is absent or empty it falls back gracefully to lexical scanning over Layer 1 plain files (`layer1_fallback`).
