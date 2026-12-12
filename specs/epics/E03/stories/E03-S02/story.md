---
id: E03-S02
epic: E03
title: "Lock-Free Base + Delta + Tombstones UNION Query Engine"
status: completed
fr_refs: ["FR-06"]
wcs: 2
target_files:
  - crates/pg-worktree/src/lib.rs
  - crates/pg-worktree/src/overlay.rs
  - crates/pg-worktree/tests/worktree_invariants.rs
---
# `E03-S02` — Lock-Free `base.db + delta.db + tombstones` UNION Query Engine

## Acceptance Criteria (`Given / When / Then`)
1. **Given** a sealed `base.db` and an optional `wt-<id>.delta.db` containing `tombstones`, **When** `OverlayReader::open` initializes, **Then** both stores open read-only (`SQLITE_OPEN_READ_ONLY | immutable` for sealed files) without acquiring writer locks.
2. **Given** a base file that was modified or deleted in the worktree, **When** `search_nodes`, `get_node_by_qn`, `get_neighbors`, `list_annotations`, `list_all_nodes`, `list_all_edges`, and `stats` execute on `OverlayReader`, **Then** `delta` nodes/edges shadow `base` entries and tombstoned base files never leak into any query result.
3. **Given** a file modified on disk after indexing, **When** `check_staleness` inspects the worktree against indexed `file_hashes`, **Then** it accurately reports `changed_on_disk: true` and lists the stale repo-relative paths.
4. **Given** `16` concurrent reader threads querying `OverlayReader` over shared `base.db` and `wt-<id>.delta.db`, **When** parallel queries execute, **Then** `16/16` succeed with `0` `SQLITE_BUSY` errors and `< 15 ms` median read latency.
