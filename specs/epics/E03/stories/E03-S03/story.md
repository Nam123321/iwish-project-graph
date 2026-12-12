---
id: E03-S03
epic: E03
title: "Repo-Relative Cross-Worktree Compare & External CLI Swarm Env Descriptors"
status: completed
fr_refs: ["FR-06", "FR-11"]
wcs: 2
target_files:
  - crates/pg-worktree/src/lib.rs
  - crates/pg-worktree/src/compare.rs
  - crates/pg-worktree/src/swarm.rs
  - crates/pg-worktree/tests/worktree_invariants.rs
---
# `E03-S03` — Repo-Relative Cross-Worktree `compare` & External CLI Swarm `env` Descriptors

## Acceptance Criteria (`Given / When / Then`)
1. **Given** two linked git worktrees located at distinct checkout paths with identical repository contents, **When** `compare_overlays(&reader_a, &reader_b)` runs, **Then** it reports `0` added/removed/modified nodes and `0` added/removed edges (zero checkout-path false positives).
2. **Given** a second worktree that adds a symbol, modifies a function signature, deletes a file, or updates an edge, **When** `compare_overlays` compares `main` vs `wtb`, **Then** `GraphDiff` reports exact `added_nodes`, `removed_nodes`, `modified_nodes`, `added_edges`, and `removed_edges` keyed by strictly repo-relative `qualified_name`.
3. **Given** a `RepoIdentity` and `StoragePaths`, **When** `build_swarm_env_descriptor(identity, paths, read_only)` runs, **Then** it emits a portable environment descriptor (`PG_CACHE_DIR`, `PG_VAULT_DIR`, `PG_REPO_ID`, `PG_WORKTREE_ID`, `PG_BASE_SHA`, `PG_READ_ONLY`) isolated from `$HOME`.
4. **Given** an initialized `base.db` and optional `wt-<id>.delta.db`, **When** `doctor_overlay` runs, **Then** it verifies `DELETE` journal sealing, delta `< 2 MiB` budget compliance, manifest coherence, and staleness status in a structured health report.
