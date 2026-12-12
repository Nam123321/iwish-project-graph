---
id: E02
title: "Polyglot Tiered AST Extractors & Two-Pass Graph Resolver"
status: completed
readme:
  status: USER_CONFIRMED
  role_summary: "Core ~15-language tree-sitter extraction, tiered Variable filtering, and two-pass cross-file resolution."
wave: 2
depends_on: ["E01"]
fr_refs: ["FR-02", "FR-03"]
wcs: 7
crates: ["pg-extract"]
---
# `[@epic:E02]` — Polyglot Tiered AST Extractors & Two-Pass Graph Resolver

## 0. Epic README
Extracts code definitions, HTTP routes/calls, SQL/Prisma tables, Markdown sections, universal ADRs, and config-driven annotations via offline static tree-sitter grammars.

## 1. Scope & Disjoint Ownership
- Compile core `~15` `tree-sitter` grammars statically (`Python`, `TS/TSX`, `JS`, `Rust`, `Go`, `Java`, `C/C++`, `SQL`, `Markdown`, `YAML`, `TOML`, `Shell`) plus Prisma/JSON parsers.
- Implement `AST -> Symbol/Route/Table/Section/ADR` extractors with tiered `Variable` filtering and `index_coverage` (`parse_partial`, `parse_unusable`, `skipped`).
- Build deterministic two-pass `unresolved_refs -> resolved_refs` engine emitting repo-relative QNs + `provenance`.

## 2. Candidate Stories (`4`)
1. `E02-S01`: Core `tree-sitter` parser registry & `index_coverage` fault tracker.
2. `E02-S02`: Code def + tiered `Variable` + Prisma/SQL `Table` + `Route`/`EnvVar` extractors.
3. `E02-S03`: Universal Markdown `Section`/`MENTIONS` + `ADR`/`SUPERSEDES` + config-driven `annotations`.
4. `E02-S04`: Two-pass `CALLS`/`IMPORTS`/`HTTP_CALLS`/`TESTS` cross-file resolver + incremental `surface_sha` planner.

<!-- BEGIN AUTO-UPSERT:EPIC-README-STORIES -->
### Synchronized Story Table (`iwish sync`)
| Story ID | Story Title | What This Story Solves for the Epic & Project | Status | Workbench Deep-Link |
| :--- | :--- | :--- | :--- | :--- |
| `E02-S01` | [Core Extractor Registry & index_coverage Fault Tracker](stories/E02-S01/story.md) | 1. **Given** a polyglot repository containing TypeScript/TSX/JS/JSX, Rust, Python, SQL, Prisma, Markdown, Go, Java, C/C++, YAML, TOML, JSON, and Shell files, **When** `ExtractorRegistry::new` dispatch | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E02-S01` |
| `E02-S02` | [Code Def, Tiered Variable, SQL/Prisma Table & Route/EnvVar Extractors](stories/E02-S02/story.md) | 1. **Given** TypeScript, Rust, and Python modules containing exported/module-level constants, environment lookups, route handlers, and block-local temporaries, **When** extraction runs with `include_l | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E02-S02` |
| `E02-S03` | [Universal Markdown Section/MENTIONS, ADR/SUPERSEDES & Config Annotations](stories/E02-S03/story.md) | 1. **Given** Markdown documentation containing headings, inline code spans, and relative file links, **When** `MarkdownExtractor` parses the file, **Then** `Section` nodes and `MENTIONS` references to | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E02-S03` |
| `E02-S04` | [Two-Pass Cross-File Resolver & Incremental lsp_surface Repair Planner](stories/E02-S04/story.md) | 1. **Given** a polyglot workspace indexed via `index_workspace` or `index_files`, **When** Pass 1 persists nodes and `lsp_surface` `v:2` payloads via `pg_store::encode_surface`, **Then** every indexed | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E02-S04` |
<!-- END AUTO-UPSERT:EPIC-README-STORIES -->
