---
id: E01
title: "Core Foundation, Store & Zstd lsp_surface Engine"
status: completed
readme:
  status: USER_CONFIRMED
  role_summary: "Foundational repo identity, Zstd lsp_surface store, WAL->DELETE sealing, and immutable <15ms read engine."
wave: 1
depends_on: []
fr_refs: ["FR-01", "FR-04", "FR-05"]
wcs: 8
crates: ["pg-core", "pg-store"]
---
# `[@epic:E01]` — Core Foundation, Store & Zstd `lsp_surface` Engine

## 0. Epic README
Owns canonical repository keying (`git_common_dir`), path-jailed traversal, single-writer SQLite persistence, Zstd `lsp_surface` closure repair, and lock-free `SQLITE_OPEN_READONLY` reads.

## 1. Scope & Disjoint Ownership
- Initialize Rust workspace (`Cargo.toml`, `crates/pg-core`, `crates/pg-store`).
- Implement `pg-core`: `git_common_dir` resolution, `sha256[:12]` cache keying under `PG_CACHE_DIR`, `.gitignore`/`.pgignore` + passive catalog (`> 128 KiB` JSON) exclusion, secret/home-path redactor, `cap-std` path jail.
- Implement `pg-store`: SQLite schema (`nodes`, `edges` with `local_name_gen` + partial `url_path`, `lsp_surface` Zstd BLOB + `surface_sha` + explicit empty rows, `nodes_fts`), single-writer WAL -> `DELETE` seal, and lock-free `SQLITE_OPEN_READONLY | immutable` reader (`< 15 ms`).

## 2. Candidate Stories (`3`)
1. `E01-S01`: Workspace bootstrap + `pg-core` repo discovery, path jail & redactor.
2. `E01-S02`: `pg-store` SQLite DDL, `local_name_gen` edge dedup & WAL -> `DELETE` seal.
3. `E01-S03`: `Zstd` `lsp_surface` v:2 codec & immutable read-only query path (`< 15 ms`).

<!-- BEGIN AUTO-UPSERT:EPIC-README-STORIES -->
### Synchronized Story Table (`iwish sync`)
| Story ID | Story Title | What This Story Solves for the Epic & Project | Status | Workbench Deep-Link |
| :--- | :--- | :--- | :--- | :--- |
| `E01-S01` | [Workspace Bootstrap, pg-core Repo Discovery, Path Jail & Redactor](stories/E01-S01/story.md) | 1. **Given** two linked git worktrees of the same repository, **When** `resolve_repo_identity` inspects each worktree, **Then** both yield the exact same `repo_id` (`sha256(abs_git_common_dir)[:12]`) | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E01-S01` |
| `E01-S02` | [pg-store SQLite DDL, local_name_gen Dedup & WAL -> DELETE Seal](stories/E01-S02/story.md) | 1. **Given** a module importing two named symbols from the same target module (`a` and `b`), **When** `GraphWriter::upsert_edges` inserts both `IMPORTS` edges, **Then** both persist as distinct rows v | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E01-S02` |
| `E01-S03` | [Zstd lsp_surface v2 Codec & <15ms Immutable Read-Only Reader](stories/E01-S03/story.md) | 1. **Given** an exported `LspSurfacePayload` (`v: 2`) or an empty-export file surface, **When** `encode_surface` & `GraphWriter::upsert_lsp_surface` persist it, **Then** `surface_sha` is computed on c | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E01-S03` |
<!-- END AUTO-UPSERT:EPIC-README-STORIES -->
