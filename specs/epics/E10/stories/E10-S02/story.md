---
id: E10-S02
epic: E10
title: "Sub-5ms Reverse file:line Enclosing Symbol Locator (locate & pg_locate)"
status: completed
fr_refs: ["FR-17"]
wcs: 3
target_files:
  - crates/pg-store/src/reader.rs
  - crates/pg-worktree/src/overlay.rs
  - crates/pg-mcp/src/catalog.rs
  - crates/pg-mcp/src/tools.rs
  - crates/pg-cli/src/router.rs
  - crates/pg-cli/tests/cli_invariants.rs
  - crates/pg-mcp/tests/mcp_invariants.rs
  - server.json
  - .claude-plugin/plugin.json
---
# `E10-S02` — Sub-`5ms` Reverse `file:line` Enclosing Symbol Locator (`locate` & `pg_locate`)

## 1. Context & Contract Delta
Implements `[@entity:EnclosingSymbolHit]` exposing a single canonical reverse lookup (`file:line -> innermost enclosing symbol + bounds`) across `pg-store`, `pg-worktree`, `pg-cli` (`project-graph locate`), and read-only MCP tool `pg_locate` (`11` tools total: `8` RO + `3` RW).

## 2. Acceptance Criteria (`Given / When / Then`)
1. **Given** nested symbols in a file (e.g., `Class` lines `10..100` containing `Method` lines `25..60`), **When** `locate src/foo.rs:42` or `pg_locate({ targets: ["src/foo.rs:42"] })` runs, **Then** it resolves deterministically to the innermost enclosing symbol (`Method`, `25..60`), emitting `compact_ref` formatted as `src/foo.rs:25-60 Method <- 42`.
2. **Given** multiple hit lines inside the same enclosing symbol (`src/foo.rs:30,42` or duplicate targets), **When** `locate` runs, **Then** hits are grouped into one `EnclosingSymbolHit` (`hit_lines: [30, 42]`, `compact_ref: "src/foo.rs:25-60 Method <- 30,42"`).
3. **Given** a file modified/deleted in `wt-<id>.delta.db` (tombstoned in `base.db`) or drifted on disk, **When** `locate` resolves targets, **Then** overlay delta definitions take precedence over tombstoned base symbols and `ranges_trustworthy: false` is surfaced on drifted files.
4. **Given** an indexed repo with `>= 1,000` symbols, **When** `locate` runs warm over immutable SQLite (`idx_nodes_file`), **Then** query latency stays `< 5ms` (`p95`) with zero AST re-parsing.
5. **Given** `--read-only` mode on CLI or MCP, **When** `locate` / `pg_locate` executes, **Then** it succeeds (`readOnlyHint: true`) while `tools/list` exposes `11` tools (`8` RO under `--read-only`) and `server.json` / `.claude-plugin/plugin.json` `toolCatalogSha256` match the compiled catalog digest.
