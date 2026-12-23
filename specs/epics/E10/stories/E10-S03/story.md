---
id: E10-S03
epic: E10
title: "Pre-Index Corpus census, Identifier-Segment FTS5 & Generated Down-Ranking"
status: completed
fr_refs: ["FR-18"]
wcs: 4
target_files:
  - crates/pg-core/src/walker.rs
  - crates/pg-core/src/lib.rs
  - crates/pg-extract/src/lib.rs
  - crates/pg-store/src/schema.rs
  - crates/pg-store/src/writer.rs
  - crates/pg-store/src/reader.rs
  - crates/pg-worktree/src/overlay.rs
  - crates/pg-cli/src/router.rs
  - crates/pg-core/tests/core_invariants.rs
  - crates/pg-store/tests/store_invariants.rs
---
# `E10-S03` — Pre-Index Corpus `census`, Identifier-Segment FTS5 & Generated Down-Ranking

## 1. Context & Contract Delta
Implements `[@entity:CorpusCensusReport]` (`project-graph census [--json]`), upgrades `nodes_fts` to `schema_version = 3` with a materialized `segments` column for subword/cross-lingual search, down-ranks generated/fixture files during disambiguation, and adds a multi-term corroboration guard preventing dense clusters from burying matching entry/backend files.

## 2. Acceptance Criteria (`Given / When / Then`)
1. **Given** a workspace containing production code, unit tests (`*.test.ts`, `*.spec.rs`), fixtures (`testData/`, `__fixtures__/`, `__snapshots__/`, `__mocks__/`, `fixtures/`), and codegen files (`*.pb.go`, `*.generated.ts`, `*.g.dart`, `*.min.js`), **When** `project-graph census --json` runs, **Then** it classifies every file into `code | test | fixture | generated` strictly read-only (`0` files written), returns `recommended_pgignore` patterns, and sets `bloat_warning: true` when fixture/generated volume risks bloating the index.
2. **Given** symbols named `OrderStateMachine`, `HTMLParser`, and `compute_retry_delay`, **When** indexed into `nodes_fts` (`schema_version = 3`), **Then** the `segments` column indexes `order state machine`, `html parser`, and `compute retry delay`, enabling prefix/NFD-normalized queries (e.g., `"state machine"`, `"parser"`, `"retry"`) to hit those symbols in top results.
3. **Given** an existing `schema_version = 2` `base.db` opened strictly read-only, **When** `search_nodes` executes, **Then** it falls back cleanly without error or write attempts; running `index --base` upgrades the snapshot to `schema_version = 3`.
4. **Given** identical symbol names across a generated stub (`api.pb.go` / `schema.generated.ts`) and a hand-written implementation (`api.go` / `schema.ts`), **When** `pg_search` / `query` ranks hits, **Then** generated/fixture hits are retained in the graph but ranked strictly below real implementations.
5. **Given** a dense cluster matching 1 query term and a smaller backend/entry file matching `>= 2` distinct query terms, **When** `pg_context` selects top `graph_hits`, **Then** the multi-term corroborated entry/backend file is promoted into the returned hits.
