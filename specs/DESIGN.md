---
id: "HUB-DESIGN"
type: "core-hub"
status: "ACTIVE"
summary: "Chromeless CLI, 10-Tool MCP, Single-File 3-Tab HTML Export & Thin-Host Console Embed Contract"
applies_when: "Designing CLI subcommands, JSON envelopes, staleness signals, or headless export formats"
tags: ["design", "cli", "chromeless", "ux", "export", "mermaid", "ir"]
---
# DESIGN.md — Chromeless CLI & Structured Output Ergonomics

> **Index Shard:** `specs/_index/design.yaml` | **Updated:** `2026-12-08`

---

## 1. Headless Surface Philosophy (`portal_mode: chromeless`)

Per `[@adr:ADR-01]` and `[@adr:ADR-08]`, `iwish-project-graph` runs **zero Node/React SPAs**, defaulting to clean stdout/JSON (`pg` / `project-graph`), 10 STDIO MCP tools, a portable Markdown Vault exporter (`export --format markdown-vault --output <dir>`), a CSP-locked static offline HTML UI (`export --format html`), and an optional loopback-only single-binary live UI server (`project-graph ui [--port <n>] [--no-open]` bound strictly to `127.0.0.1` with prohibited-port isolation & per-session CSRF token). The unified Canvas renderer provides 3 synchronized visualization modes sharing one Community palette: `2D Force` (High-DPI force layout & cursor zoom), `Circle Pack` (concentric hierarchical rings + layered depth + on-demand Bezier dependency threads), and `3D Galaxy` (pure lightweight 3D perspective sphere projection), paired with an **Inbox & Search-First Vault (`Needs Sync | Knowledge | Activity & Apps`)** featuring a Right Slide-Over Focus Reader & Quick Note Capture Drawer supporting Live UI, ADE/Console embed (`postMessage`), and Terminal CLI workflows.
- **Deterministic Exit Codes:** `0` = OK, `1` = runtime/storage/I/O error, `2` = invalid arguments/flag, `3` = read-only PEP rejection (`ReadOnlyForbidden`), `4` = path-jail / sandbox violation (`PathEscape`).
- **Explicit Staleness & Coverage Transparency:** Every query response includes `staleness: { changed_on_disk, stale_files_count }` and `coverage_summary: { parse_partial, skipped }` (`never silent fabrication`), while `pg_context` / `vault bridge --check-stale` surface `STALE_BY_CODE_CHANGE` alerts explicitly.
- **Visual Handoff Formats (`pg export`):** Emits compact, valid `Canonical Graph JSON IR v1` (`<= 150` nodes per default slice, enriched with Leiden communities, God Nodes, and `EXTRACTED | INFERRED` confidence), `Mermaid`, `Graphviz DOT`, portable **Markdown Vault (`--format markdown-vault --output <dir>`)** with YAML frontmatter, `[[wikilinks]]`, and `graph-config.json`, and CSP-locked 3-tab standalone `HTML` (`1. Architecture Map | 2. Freshness & Timeline | 3. Vault Workspace`).
- **Single-Renderer / Thin-Host Console Embed Contract (`[@fr:FR-15]`):**
  - `--embed` renders the exact same 3-tab HTML workbench with top-level host chrome/header hidden (`data-embed="true"`) so `Iwish-2.0` Console embeds it directly as a sandboxed `<iframe>` inside the Vault tab (`Zero Split-Brain`).
  - Query parameter `?theme=dark|light` and `postMessage({ type: "iwish-theme", theme })` synchronize light/dark CSS tokens with the host Console.
  - Lightweight KPI summary endpoints (`project-graph status --json` and `project-graph export --format json --summary`, target `< 30ms` warm/cached) return `{ repo_id, git_sha, worktree_id, indexed, elapsed_ms, nodes_count, edges_count, god_nodes_count, stale_artifacts_count, clusters_count, recent_checkpoints }` so the Console KPI strip renders without parsing full graph IR.
  - **100% Backward Compatibility (`project_graph_bridge.py`):** Preserves `project-graph --json impact <sym> --depth N` (`affected_files`, `impacted_nodes`/`callers`) and `project-graph export --format json` (`Canonical Graph JSON IR v1` `nodes`/`edges`).
- **Additional CLI Subcommands (`E07–E09`):** `status`, `communities`, `god-nodes`, `context`, `checkpoint`, `vault pattern`, `vault bridge`.
