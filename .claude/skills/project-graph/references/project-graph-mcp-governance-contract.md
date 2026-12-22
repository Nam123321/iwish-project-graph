# Reference: `project-graph` 10-Tool Matrix, Console Embed Contract & SDLC Handoff (`MCP-WRAPPER-GOV-v1`)

## 1. Two-Tier Allowlist Matrix (`project-graph` MCP `v0.1.0`)

Pinned `server.json` catalog SHA-256: `b4b0c8a049e47fba4ad303a9f1664d5debcb5c3129b491f218cc03e85dfe6281` (`stdio` transport only, `httpListeners: 0`, `parentWatchdogIntervalMs: 500`, `maxInlinePayloadChars: 5000`, `readOnlyPepErrorCode: -32003`).

| Tool Name | Tier (`MCP Annotation`) | CLI Parity (`project-graph ...`) | Purpose | Hard Constraints |
| :--- | :---: | :--- | :--- | :--- |
| `pg_context` | Tier-1 (`readOnlyHint: true`) | `context <task>` | Task-scoped context bundle from graph + vault | Read-only; inline cap `<= 5,000` chars |
| `pg_search` | Tier-1 (`readOnlyHint: true`) | `query <symbol>` | Bounded symbol & FTS5 vault lookup | Never scans outside repo jail |
| `pg_callers` | Tier-1 (`readOnlyHint: true`) | `callers <symbol> --depth N` | Multi-hop caller/callee neighborhood | Depth capped safely |
| `pg_trace` | Tier-1 (`readOnlyHint: true`) | `trace <from> <to>` | Shortest call paths between symbols | Bounded BFS depth |
| `pg_impact` | Tier-1 (`readOnlyHint: true`) | `impact <symbol> --depth N` | Blast radius + affected files (`Canonical Graph IR`) | Consumed by `project_graph_bridge.py` |
| `pg_analyze` | Tier-1 (`readOnlyHint: true`) | `communities`, `god-nodes`, `compare`, `status --json` | Leiden clusters, high-centrality god nodes, `<30ms` KPI | Read-only query against `base.db` + delta |
| `pg_export` | Tier-1 (`readOnlyHint: true`) | `export --format html\|json\|mermaid\|dot\|markdown-vault` | Export IR JSON or `--embed` 3-tab HTML workbench | Output strictly jailed inside `.iwish/state/scratch/` |
| `pg_checkpoint` | Tier-2 (`readOnlyHint: false`) | `checkpoint --harness <id> ...` | Record bi-temporal checkpoint & supersede stale pointers | Rejected (`-32003`) in `--read-only` PEP sessions |
| `pg_index` | Tier-2 (`readOnlyHint: false`) | `index --base` | Build/refresh base index and worktree delta overlay | Rejected (`-32003`) by `auditor`/`scout` roles |
| `pg_ingest` | Tier-2 (`readOnlyHint: false`) | `ingest calls\|sarif\|annotations <file>` | Attach runtime calls, SARIF findings, or vault annotations | Untrusted file payload treated strictly as data |

## 2. Thin-Host Console Embed & Light/Dark Theme Sync (`Tab Vault`)

- **Authenticated Console Endpoints (`src/iwish/sync_engine/control_plane_server.py`):**
  - `GET /api/project-graph/embed`: Serves `.iwish/state/scratch/project-graph-ui.html` generated via `project-graph export --format html --embed` (requires valid Host check + Console Bearer/`?token=`/`iwish_wb_token` cookie; symlink-protected and confined to `.iwish/state/scratch/`).
  - `POST /api/project-graph/index`: Triggered explicitly by user action inside Console Tab Vault to execute `project-graph index --base` followed by `project-graph export --format html --embed`.
  - `POST /api/project-graph/refresh`: Regenerates `.iwish/state/scratch/project-graph-ui.html` and polls `project-graph status --json`.
- **Iframe & Live Theme Contract:**
  - Embedded `<iframe id="pg-embed-iframe">` opens with `?token=...&embed=1&theme=dark|light` and `sandbox="allow-scripts allow-same-origin"`.
  - Host theme switches broadcast `{ type: "iwish-theme", theme: "light" | "dark" }` via `postMessage` to keep the embedded 3-tab workbench synchronized in real time.

## 3. SDLC Attachment Matrix & Receipt Schema

### 3.1 Opt-In Attachment Across `Iwish-2.0` Workflows
- **`garden-repo` & `diagnose-system`:** Enriches god-node and caller centrality rankings via `pg_analyze` when indexed; skips cleanly when absent.
- **`blast-radius`, `how` & `system-atlas`:** Augments cross-file caller tracing and `Canonical Graph JSON IR v1` import; preserves native `diff_only` baseline otherwise.
- **`audit-360` (Wave 0.5 & Wave 1):** Enriches Wave 0.5 diff impact slicing (`rubric_compiler.py` -> `slice_diff_impact_context`) and surfaces `STALE_BY_CODE_CHANGE` artifact drift in read-only Tier-1 mode.

### 3.2 Receipt Contract (`.iwish/receipts/project-graph-latest.receipt.json`)
- Records `schema_version`, `wrapper_skill: "project-graph"`, `mcp_server: "project-graph"`, `upstream_repo: "https://github.com/Nam123321/iwish-project-graph"`, `catalog_sha256`, `tools_invoked` (from the 10 allowlisted `pg_*` tools), `stale_artifacts_count`, `redaction_applied: true`, and `degraded_inputs`.
