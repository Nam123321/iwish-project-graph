---
id: E03
title: "Multi-Worktree Base + Git-Delta Overlay & Accurate Diff Engine"
status: completed
readme:
  status: USER_CONFIRMED
  role_summary: "Multi-worktree Base Snapshot + Git-Delta Overlay merger and accurate repo-relative cross-worktree diffs."
wave: 2
depends_on: ["E01"]
fr_refs: ["FR-06", "FR-11"]
wcs: 7
crates: ["pg-worktree"]
---
# `[@epic:E03]` — Multi-Worktree `Base + Git-Delta Overlay` & Accurate Diff Engine

## 0. Epic README
Shares one immutable sealed `base.db` at `git_common_dir` across all worktrees while isolating per-worktree edits into `< 2 MiB` delta overlays + tombstones.

## 1. Scope & Disjoint Ownership
- Implement `<git_common_dir>/project-graph/` (overrideable via `PG_CACHE_DIR`) base snapshot manager + per-worktree `wt-<id>.delta.db` (`< 2 MiB`) materializer over `git diff <base>..HEAD` + dirty working tree files.
- Implement `UNION` read-only query merger respecting `tombstones` (`16`-agent lock-free concurrency).
- Implement repo-relative cross-worktree `pg compare` and external CLI swarm `doctor` / `env` descriptors.

## 2. Candidate Stories (`3`)
1. `E03-S01`: Base commit resolution, sealed base manifest & worktree delta materializer.
2. `E03-S02`: Lock-free `base.db + delta.db + tombstones` UNION query engine.
3. `E03-S03`: Repo-relative cross-worktree `compare` & external CLI swarm `env` descriptors.

<!-- BEGIN AUTO-UPSERT:EPIC-README-STORIES -->
### Synchronized Story Table (`iwish sync`)
| Story ID | Story Title | What This Story Solves for the Epic & Project | Status | Workbench Deep-Link |
| :--- | :--- | :--- | :--- | :--- |
| `E03-S01` | [Base Commit Resolution, Sealed Base Manifest & Worktree Delta Materializer](stories/E03-S01/story.md) | 1. **Given** a git repository with branches or a detached/single-branch `HEAD`, **When** `resolve_base_commit` runs via argv `git`, **Then** it resolves `merge-base HEAD origin/main`, `main`, `master` | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E03-S01` |
| `E03-S02` | [Lock-Free Base + Delta + Tombstones UNION Query Engine](stories/E03-S02/story.md) | 1. **Given** a sealed `base.db` and an optional `wt-<id>.delta.db` containing `tombstones`, **When** `OverlayReader::open` initializes, **Then** both stores open read-only (`SQLITE_OPEN_READ_ONLY | im | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E03-S02` |
| `E03-S03` | [Repo-Relative Cross-Worktree Compare & External CLI Swarm Env Descriptors](stories/E03-S03/story.md) | 1. **Given** two linked git worktrees located at distinct checkout paths with identical repository contents, **When** `compare_overlays(&reader_a, &reader_b)` runs, **Then** it reports `0` added/remov | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E03-S03` |
<!-- END AUTO-UPSERT:EPIC-README-STORIES -->
