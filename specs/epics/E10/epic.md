---
id: E10
title: Read-Equivalent Verbatim Evidence, locate, Corpus census, Segment FTS5 & Plugin
  Parity
status: completed
readme:
  status: USER_CONFIRMED
  role_summary: Eliminate redundant windowed read_file turns and text-grep bloat by
    adding read-equivalent verbatim line-numbered source slicing (gated by SHA-256
    ranges_trustworthy), sub-5ms reverse file:line locate, pre-index corpus census,
    identifier-segment FTS5 v3, adaptive inline budgets, actionable MCP instructions,
    .antigravity-plugin/plugin.json parity, and optional SCIP overlay ingest.
wave: 6
depends_on:
- E09
fr_refs:
- FR-16
- FR-17
- FR-18
wcs: 14
crates:
- pg-core
- pg-store
- pg-extract
- pg-worktree
- pg-mcp
- pg-cli
task_status: completed
---
# `[@epic:E10]` — Read-Equivalent Verbatim Evidence, `locate`, Corpus `census`, Segment FTS5 & Plugin Parity

## 0. Epic README
Addresses the core agent retrieval bottleneck identified in cross-session diagnostics (`c3638a64`) and clean-room analysis of `[@lib:dna-spannercg]`: coding agents default to `rg`/`grep` and follow up with oversized `read_file` windows that accumulate across turns because graph tools return metadata without verbatim line-numbered code, lack reverse `file:line` enclosing-symbol lookup, tokenize `camelCase` symbols as single opaque tokens, and lack pre-index fixture/generated corpus scoping.

**Non-Goals (Clean-Room Guardrails per `[@adr:ADR-09]`):**
- Zero Cloud Spanner, external cloud billing, IAM/WIF credential requirements, or remote data egress.
- Zero Docker daemon / Spanner Omni (`16 GB` RAM) runtime requirements.
- Zero Node.js runtime or multi-MB bundled WASM grammars; all features stay inside the single offline Rust binary (`< 30 MiB` budget).

## 1. Scope & Disjoint Ownership
- `pg-core`: corpus `census` role classifier (`code | test | fixture | generated`), generated-file suffix matcher, jail-safe verbatim line-range slice reader with SHA-256 freshness verification (`fresh | drifted | missing`).
- `pg-store`: `nodes_fts` `segments` column (`schema_version = 3` with safe v2 read-only fallback) and reverse `file:line` enclosing symbol query over `idx_nodes_file`.
- `pg-extract`: deterministic `camelCase` / `PascalCase` / acronym / `snake_case` / NFD identifier-segment splitter fed into `nodes_fts`.
- `pg-worktree`: overlay-aware `locate` (tombstone-respecting), `SourceSlice` assembly, generated-file down-ranking, and multi-term corroboration guard.
- `pg-mcp`: `pg_context` optional `include_source` + adaptive tiered inline budget (`13K / 18K / 24K`), new read-only `pg_locate` (`11` tools total), actionable `initialize.instructions`, optional `pg_ingest` `kind: "scip"`, and synced `toolCatalogSha256`.
- `pg-cli`: `locate` and `census` subcommands, `context-pack --include-source`, `ingest scip`, and `.antigravity-plugin/plugin.json` manifest parity.

## 2. Candidate Stories (`4`)
1. `E10-S01`: Read-Equivalent Verbatim Line-Numbered Source Provider & Adaptive Inline Budget (`pg_context` / `context-pack`).
2. `E10-S02`: Sub-`5ms` Reverse `file:line` Enclosing Symbol Locator (`project-graph locate` & `pg_locate`).
3. `E10-S03`: Pre-Index Corpus `census`, Identifier-Segment FTS5 & Generated-File Down-Ranking.
4. `E10-S04`: Actionable MCP `initialize.instructions`, `.antigravity-plugin/plugin.json` Parity & Optional SCIP Edge Overlay.

<!-- BEGIN AUTO-UPSERT:EPIC-README-STORIES -->
### Synchronized Story Table (`iwish sync`)
| Story ID | Story Title | What This Story Solves for the Epic & Project | Status | Workbench Deep-Link |
| :--- | :--- | :--- | :--- | :--- |
| `E10-S01` | [Read-Equivalent Verbatim Line-Numbered Source Provider & Adaptive Inline Budget](stories/E10-S01/story.md) | Implements `[@entity:SourceSlice]` and `[@adr:ADR-09]` so `pg_context` (`include_source: true`) and `context-pack --include-source` return `end_line` plus redacted, verbatim line-numbered slices (`<n> | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E10-S01` |
| `E10-S02` | [Sub-5ms Reverse file:line Enclosing Symbol Locator (locate & pg_locate)](stories/E10-S02/story.md) | Implements `[@entity:EnclosingSymbolHit]` exposing a single canonical reverse lookup (`file:line -> innermost enclosing symbol + bounds`) across `pg-store`, `pg-worktree`, `pg-cli` (`project-graph loc | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E10-S02` |
| `E10-S03` | [Pre-Index Corpus census, Identifier-Segment FTS5 & Generated Down-Ranking](stories/E10-S03/story.md) | Implements `[@entity:CorpusCensusReport]` (`project-graph census [--json]`), upgrades `nodes_fts` to `schema_version = 3` with a materialized `segments` column for subword/cross-lingual search, down-r | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E10-S03` |
| `E10-S04` | [Actionable MCP Instructions, Antigravity Plugin Parity & Optional SCIP Overlay](stories/E10-S04/story.md) | Completes zero-friction agent adoption and optional compiler-verified accuracy without adding runtime dependencies: upgrades MCP `initialize.instructions`, aligns multi-harness plugin packaging with ` | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E10-S04` |
<!-- END AUTO-UPSERT:EPIC-README-STORIES -->
