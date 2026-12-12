---
id: E05-S01
epic: E05
title: "pg-cli Chromeless Command Router & Canonical Graph IR / Mermaid / DOT Exporters"
status: completed
fr_refs: ["FR-05", "FR-08", "FR-09", "FR-11"]
wcs: 3
target_files:
  - crates/pg-cli/Cargo.toml
  - crates/pg-cli/src/lib.rs
  - crates/pg-cli/src/main.rs
  - crates/pg-cli/src/router.rs
  - crates/pg-cli/src/export.rs
  - crates/pg-cli/src/context_pack.rs
  - crates/pg-cli/tests/cli_invariants.rs
---
# `E05-S01` — `pg-cli` Chromeless Command Router & Canonical Graph IR / Mermaid / DOT Exporters

## Acceptance Criteria (`Given / When / Then`)
1. **Given** a git or non-git workspace, **When** `project-graph index [--base] [--worktree <id>]` runs, **Then** `--base` (or first run) hydrates and seals `base.db` to `DELETE` mode via `index_workspace`, and subsequent/worktree runs materialize `wt-<id>.delta.db` via `detect_git_delta`, `WorkspaceJail`, `materialize_delta_overlay_with`, and `index_files_with_reader` without mutating `base.db` in place.
2. **Given** an indexed base+delta graph, **When** `query`, `callers`, `trace`, `impact`, `compare`, `context-pack`, `doctor`, or `export --format json|mermaid|dot [--limit <n>] [--entry <symbol>]` executes, **Then** traversal is cycle-safe (visited-set BFS/reverse-BFS), `export` emits `Canonical Graph JSON IR v1` (`<= 150` default node slice), Mermaid `flowchart LR`, or DOT `digraph project_graph` with byte-identical determinism across repeated runs, and `context-pack` scrubs secrets/home paths and respects `--max-chars`.
3. **Given** `--read-only` mode, **When** any mutating CLI command (`index`, `ingest`, `vault publish|sync|claim|release|handoff-enqueue|handoff-transition`) is invoked, **Then** it fails closed with `CliError::ReadOnlyForbidden` (exit code `3`) before opening any writer or mutating disk, while read-only queries, `export`, `doctor`, `context-pack`, `vault search|timeline|links`, and `mcp --read-only` succeed.
4. **Given** `ingest <calls|sarif|annotations> <file>` with repo-relative or escaping paths, **When** ingested through `WorkspaceJail` and `GraphWriter`, **Then** paths escaping the workspace fail closed with exit code `4` (`CoreError::PathEscape`), valid inputs persist idempotently into sealed SQLite storage, and `vault` subcommands roundtrip Layer 1 + Layer 2 Vault operations cleanly.
