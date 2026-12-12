---
id: E03-S01
epic: E03
title: "Base Commit Resolution, Sealed Base Manifest & Worktree Delta Materializer"
status: completed
fr_refs: ["FR-06"]
wcs: 3
target_files:
  - crates/pg-worktree/Cargo.toml
  - crates/pg-worktree/src/lib.rs
  - crates/pg-worktree/src/manifest.rs
  - crates/pg-worktree/src/delta.rs
  - crates/pg-worktree/tests/worktree_invariants.rs
---
# `E03-S01` — Base Commit Resolution, Sealed Base Manifest & Worktree Delta Materializer

## Acceptance Criteria (`Given / When / Then`)
1. **Given** a git repository with branches or a detached/single-branch `HEAD`, **When** `resolve_base_commit` runs via argv `git`, **Then** it resolves `merge-base HEAD origin/main`, `main`, `master`, or falls back cleanly to `HEAD` when no remote/main branch exists.
2. **Given** a `WorktreeManifest` struct, **When** `write_manifest` and `read_manifest` execute under `<cache_root>/base/manifest.json`, **Then** persistence is atomic via same-directory temp file + `rename` with deterministic JSON round-trip.
3. **Given** a linked worktree containing committed changes (`base_sha..HEAD`) plus dirty staged, unstaged, untracked, renamed, or deleted files, **When** `detect_git_delta` inspects the worktree, **Then** all paths are returned as normalized, sorted repo-relative POSIX paths separated into `added_or_modified` and `deleted`.
4. **Given** a `GitDelta` and an indexing callback `F: FnMut(&Path, &[String], &mut GraphWriter) -> Result<usize, WorktreeError>`, **When** `materialize_delta_overlay_with` runs, **Then** it records `tombstones` for both deleted and modified base paths, indexes changed paths into `wt-<id>.delta.db`, seals the overlay to SQLite `DELETE` mode (`0` `-wal`/`-shm` sidecars), and keeps small deltas `< 2 MiB`.
