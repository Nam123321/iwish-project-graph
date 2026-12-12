---
id: E02-S04
epic: E02
title: "Two-Pass Cross-File Resolver & Incremental lsp_surface Repair Planner"
status: completed
fr_refs: ["FR-03", "FR-04"]
wcs: 5
target_files:
  - crates/pg-extract/src/resolver.rs
  - crates/pg-extract/src/lib.rs
  - crates/pg-extract/tests/extract_invariants.rs
---
# `E02-S04` — Two-Pass Cross-File Resolver & Incremental `lsp_surface` Repair Planner

## Acceptance Criteria (`Given / When / Then`)
1. **Given** a polyglot workspace indexed via `index_workspace` or `index_files`, **When** Pass 1 persists nodes and `lsp_surface` `v:2` payloads via `pg_store::encode_surface`, **Then** every indexed file (including 0-definition files) has an explicit `lsp_surface` row and strictly repo-relative POSIX `qualified_name` and `file_path` strings.
2. **Given** multi-symbol imports (`import { a, b } from './utils'`, `from .pricing import calc_tax, calc_shipping`), cross-file calls, HTTP client calls (`fetch`), SQL queries, tests, Markdown mentions, and ADR supersedes refs, **When** Pass 2 resolves edges into `GraphWriter::upsert_edges`, **Then** `IMPORTS` preserves distinct `local_name_gen` (`#768`) rows and `CALLS`, `HTTP_CALLS` (`url_path`), `READS_TABLE`, `WRITES`, `TESTS`, `MENTIONS`, and `SUPERSEDES` edges persist with `provenance` in `props_json`.
3. **Given** a body-only edit versus an exported-signature edit versus a new unindexed file, **When** `plan_surface_repair` compares `EncodedSurface` against `GraphReader::get_lsp_surface_sha` via `pg_store::diff_surface`, **Then** it classifies `UnchangedBodyOnly`, `SurfaceChanged`, and `MissingRow` deterministically.
