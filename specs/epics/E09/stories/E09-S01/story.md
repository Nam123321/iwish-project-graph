---
id: E09-S01
epic: E09
title: "3-Tab Standalone Offline HTML Exporter (Map | Timeline & Artifacts | Garden & Profile)"
status: completed
fr_refs: ["FR-15"]
wcs: 4
target_files:
  - crates/pg-cli/src/html_export.rs
  - crates/pg-cli/src/export.rs
  - crates/pg-cli/src/router.rs
  - crates/pg-cli/src/lib.rs
  - crates/pg-cli/tests/html_export_invariants.rs
---
# `E09-S01` — 3-Tab Standalone Offline HTML Exporter

## Acceptance Criteria (`Given / When / Then`)
1. **Given** an indexed repo with Leiden communities, God Nodes, `EXTRACTED`/`INFERRED` edges, timeline/handoffs, native bridge artifacts (`STALE_BY_CODE_CHANGE`), and 6 Vault Patterns, **When** `project-graph export --format html [--embed] [--output <path>]` runs, **Then** it emits a deterministic byte-identical HTML5 file containing strict offline CSP (`default-src 'none'`), zero external `<script src>`/`<link href>` URLs, interactive `Map`, `Timeline & Artifacts`, and `Garden & Profile` tabs, iframe chrome suppression under `--embed`, and `?theme=dark|light` / `postMessage` theme sync.
2. **Given** `project-graph status --json` or `project-graph export --format json --summary`, **When** executed on an indexed repo, **Then** it returns lightweight KPI JSON (`nodes_count`, `edges_count`, `god_nodes_count`, `stale_artifacts_count`, `clusters_count`, `recent_checkpoints`, `elapsed_ms`) within `< 30ms` target (warm/cached) while keeping `project-graph --json impact <sym> --depth N` and `project-graph export --format json` 100% backward compatible with `project_graph_bridge.py`.
3. **Given** malicious payloads (`</script><script>alert(1)</script>`) inside symbol docstrings or vault entries, **When** `render_standalone_html` renders the bundle, **Then** `<`, `>`, `&`, `\u2028`, `\u2029` are escaped in the embedded JSON script block and DOM construction uses `.textContent` only (no raw `innerHTML` data sinks).
4. **Given** `--read-only` PEP mode with `--output <path>`, **When** `export --format html --output` executes, **Then** file write is rejected fail-closed (`ReadOnlyForbidden`, exit code 3), while stdout export without `--output` remains permitted.
