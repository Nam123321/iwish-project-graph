---
id: E05
title: "2026 Headless STDIO MCP Server, PEP, CLI & IR Export"
status: completed
readme:
  status: USER_CONFIRMED
  role_summary: "Chromeless CLI, 10-tool 2026 STDIO MCP server with --read-only PEP, parent watchdog, and IR exporters."
wave: 3
depends_on: ["E02", "E03", "E04"]
fr_refs: ["FR-08", "FR-09", "FR-10"]
wcs: 8
crates: ["pg-mcp", "pg-cli"]
---
# `[@epic:E05]` — 2026 Headless STDIO MCP Server, PEP, CLI & IR Export

## 0. Epic README
Delivers the external CLI and 10-tool STDIO MCP surface (`server.json` + `.claude-plugin/plugin.json`) with byte-identical Canonical Graph JSON IR v1, Mermaid, and DOT exports.

## 1. Scope & Disjoint Ownership
- Implement `pg-cli`: subcommands `index`, `query`, `callers`, `trace`, `impact`, `compare`, `export`, `vault`, `ingest`, `doctor`, `mcp`, `context-pack`.
- Implement `pg-mcp`: 2026 STDIO JSON-RPC 2.0 server with the `10`-tool catalog, `readOnlyHint`/`destructiveHint` annotations, `--read-only` PEP mode (`-32003` reject on mutating tools), `5,000`-char caps, and `500 ms` parent-exit watchdog.
- Implement byte-identical `Canonical Graph JSON IR v1`, `Mermaid`, and `DOT` exporters + `ingest` handlers (`observed_calls`, SARIF diagnostics, external links).

## 2. Candidate Stories (`3`)
1. `E05-S01`: `pg-cli` chromeless command router + `Canonical Graph JSON IR v1` / `Mermaid` / `DOT` exporter.
2. `E05-S02`: `pg-mcp` 10-tool 2026 STDIO server + `--read-only` PEP + parent-exit watchdog.
3. `E05-S03`: Idempotent `pg ingest` (`observed_calls`, SARIF, external annotations) + `server.json` & dual plugin manifests.

<!-- BEGIN AUTO-UPSERT:EPIC-README-STORIES -->
### Synchronized Story Table (`iwish sync`)
| Story ID | Story Title | What This Story Solves for the Epic & Project | Status | Workbench Deep-Link |
| :--- | :--- | :--- | :--- | :--- |
| `E05-S01` | [pg-cli Chromeless Command Router & Canonical Graph IR / Mermaid / DOT Exporters](stories/E05-S01/story.md) | 1. **Given** a git or non-git workspace, **When** `project-graph index [--base] [--worktree <id>]` runs, **Then** `--base` (or first run) hydrates and seals `base.db` to `DELETE` mode via `index_works | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E05-S01` |
| `E05-S02` | [pg-mcp 10-Tool 2026 STDIO Server, --read-only PEP & Parent-Exit Watchdog](stories/E05-S02/story.md) | 1. **Given** an MCP client over STDIO (newline-delimited JSON-RPC 2.0 or `Content-Length` framing), **When** `initialize`, `notifications/initialized`, `ping`, and `tools/list` execute, **Then** the s | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E05-S02` |
| `E05-S03` | [Idempotent pg_ingest (observed_calls, SARIF, annotations) & Standalone Registry Manifests](stories/E05-S03/story.md) | 1. **Given** runtime `observed_calls`, SARIF 2.1.0 `diagnostics`, or external `annotations`/`links` keyed by repo-relative QNs and paths, **When** `pg_ingest` executes one or more times with the same | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E05-S03` |
<!-- END AUTO-UPSERT:EPIC-README-STORIES -->
