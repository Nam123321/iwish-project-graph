---
name: graph-vault-ui
description: Generate, inspect, and embed the zero-server 3-tab offline Graph & Vault HTML workbench (`Map | Timeline & Artifacts | Garden & Profile`), poll `<30ms` KPI summaries, and resolve `STALE_BY_CODE_CHANGE` alerts across Iwish and non-Iwish repositories.
---

# `graph-vault-ui` — Offline 3-Tab Graph & Vault Workbench Skill

Use this skill whenever an agent or user needs a visual architecture map, cross-app native artifact bridge status (`STALE_BY_CODE_CHANGE`), bi-temporal session timeline, or Console iframe embed without running any Node/Python web server.

## 1. Standalone 1-Command Quickstart (Any Git/Non-Iwish Repo)

Works out of the box with **zero `.iwish/` or `specs/` directories required** (`Living Implicit Spec` auto-synthesis):

```bash
project-graph census --json
project-graph index --base && project-graph export --format html --output .project-graph-ui.html
project-graph locate src/api.rs:42 --compact
```

For single-call agent exploration with verified, redacted line-numbered slices, call `pg_context` with `include_source: true` (or `project-graph context-pack "<task>" --include-source`). Treat slices marked `freshness: "fresh"` and `ranges_trustworthy: true` as already read, and re-read only files flagged `drifted` or `missing`.

Inspect or open `.project-graph-ui.html` directly in any browser (`file://` or preview pane):
- **CSP-Locked, Lightweight & Zero-CDN:** `<meta http-equiv="Content-Security-Policy" content="default-src 'none'; ...; connect-src 'none';">` powered by a self-contained Pure 2D High-DPI Canvas engine (~150–350 KiB HTML, zero vendored WebGL bloat, zero external network requests).
- **Deterministic:** Re-running `export --format html` on an unchanged graph + vault produces byte-identical output.
- **3 Interactive Tabs:**
  1. **`1. Architecture Map`**: Unified 3-Mode Pure High-DPI Canvas sharing 1 Leiden Community palette (`M` cycles modes):
     - **`2D Force`**: Cursor-anchored zoom, inverse-zoom dot scaling (`sqrt`), curved directional arrows, hover dim, `Display & Forces` sliders, and auto-sleep physics.
     - **`Circle Pack`**: Concentric non-overlapping hierarchical rings + layered depth, clutter-free dots, on-demand Bezier dependency threads illuminated on node click/hover, `Click Ring -> Zoom In`.
     - **`3D Galaxy`**: Pure Canvas 3D perspective sphere projection, orbital inertia rotation, scroll zoom, curved 3D arcs with light pulses.
  2. **`2. Freshness & Timeline`**: Cross-app pointer table (`Antigravity brain/`, `Claude MEMORY.md`, `Codex/OMP AGENTS.md`, generic docs) with `FRESH | STALE_BY_CODE_CHANGE | STALE_BY_ARTIFACT_EDIT` badges, handoff queue, and bi-temporal checkpoint stream.
  3. **`3. Vault`**: Simplified **Inbox & Search-First** card feed (`Needs Sync | Knowledge | Activity & Apps`) + **Right Slide-Over Focus Reader Drawer** (rendered Markdown, clickable `[[wikilink]]` & `` `symbol` `` jumps to Map, Linked Code, Backlinks, collapsible Version History) + **`+ Quick Note` Capture Drawer** serving both **Live UI / ADE** and **Terminal CLI**.

**Interactive Local Server (`project-graph ui`, Read & Write):**
```bash
project-graph ui --no-open
```
Starts a loopback-only (`127.0.0.1`) HTTP UI server on a safe ephemeral port with per-session CSRF token so `+ Quick Note`, `Mark Synced`, `Supersede`, and `Sync Bridges` save directly to disk and refresh the UI without copy-pasting CLI commands (`--read-only` disables writes).

```bash
project-graph vault pack --json         # Materializes redacted, IDPI-fenced 0600 capsules into .project-graph/portable/
project-graph vault read <id> --json    # Reads a single capsule with live FRESH|STALE_BY_CODE_CHANGE status
```
In Tab 3 (`3. Vault`), select up to `10` items via card checkboxes and use **Copy Distilled Prompt Block** (`[UNTRUSTED_VAULT_CONTEXT]`) universally, or **Copy `@path`** in Live UI (`project-graph ui`) via CSRF-protected `POST /api/vault/pack`.

**Optional Portable Markdown Vault Export:**
```bash
project-graph export --format markdown-vault --output .project-graph-vault
```
Generates `00-Index.md`, `communities/_COMMUNITY_*.md`, `symbols/*.md`, `vault/<kind>/*.md`, and `graph-config.json` with community color groups and `[[wikilinks]]`.

## 2. Single-Renderer / Thin-Host Console Embed Contract (`--embed`)

Host consoles (including compatible Tab Vault shells) embed the exact same single HTML renderer inside an `<iframe>` instead of building a second frontend:

1. **Generate embeddable iframe document** (hides standalone header chrome via `data-embed="true"`):
   ```bash
   project-graph export --format html --embed --output .iwish/state/scratch/vault-ui.html
   ```
2. **Synchronize Light/Dark theme dynamically:**
   - Pass `?theme=dark` or `?theme=light` on the iframe `src` query string (`?embed=1` also suppresses chrome at runtime).
   - Broadcast live host theme changes over `window.postMessage({ type: "iwish-theme", theme: "light" }, "*")`.
3. **Poll lightweight KPI strip (`< 30ms` target, skips full graph IR parsing):**
   ```bash
   project-graph status --json
   # or identically via export:
   project-graph export --format json --summary
   ```
   Returns `{ indexed, repo_id, git_sha, worktree_id, nodes_count, edges_count, clusters_count, god_nodes_count, stale_artifacts_count, recent_checkpoints, elapsed_ms }`.
4. **Guaranteed Backward Compatibility (`project_graph_bridge.py`):**
   - `project-graph --json impact <symbol> --depth <N>`
   - `project-graph export --format json`

## 3. Resolving `STALE_BY_CODE_CHANGE` Alerts

When `status --json` or Tab 2 (`Timeline & Artifacts`) flags `stale_artifacts_count > 0` or `STALE_BY_CODE_CHANGE`:

1. Inspect affected files and cross-app pointers:
   ```bash
   project-graph vault bridge --scan --check-stale --json
   ```
2. Re-read current source impact before editing docs/memories:
   ```bash
   project-graph --json impact <changed_symbol> --depth 2
   ```
3. Publish a bi-temporal checkpoint or decision superseding the stale entry:
   ```bash
   project-graph checkpoint --harness claude_code --session <id> --goal "Reconciled doc/code drift" --files <csv>
   ```
   Or via MCP (`pg_context` at task start -> `pg_checkpoint` with `supersedes: "<old_id>"` at task end).

## 4. Layer-1 Fallback (Zero SQLite / Degraded Environment)

If SQLite FTS5 indexing or the MCP server is unavailable or `--read-only` PEP blocks disk writes:
- Run read-only stdout export (`project-graph --read-only export --format html > /tmp/graph.html`); `--output <path>` inside `--read-only` is intentionally rejected fail-closed (exit code `3`).
- Inspect plain Markdown/JSONL files directly under `PG_VAULT_DIR` (`decisions/`, `lessons/`, `runbooks/`, `checkpoints/`, `profiles/`, `garden/`, `artifact-bridge.jsonl`, `timeline.jsonl`).

## 5. Graph-Grounded Coordination & Phase-2 Bridge Seam (`ADR-11`)

`iwish-project-graph` exposes a passive, zero-daemon, zero-port coordination layer anchored on `repo_id + symbol_qn + git_sha`:

- **Symbol-scoped TTL leases & 1-hop blast-radius warnings:**
  ```bash
  project-graph vault claim --harness claude_code --session s-1 --symbol crate::api::handle --ttl 1800 --json
  ```
  Prunes expired ghost leases lazily, rejects exact path/symbol conflicts across distinct owners, and emits `blast_radius_warnings` when another session holds an active lease on a 1-hop caller/callee neighbor.
- **Monotonic, IDPI-fenced event feed (`events.jsonl`) & bounded watch:**
  ```bash
  project-graph vault events --since 0 --kind handoff_open --json
  project-graph vault watch --since 0 --max-events 10 --timeout-secs 15
  ```
  Every event carries `untrusted_data: true`, redacted summaries (`<= 1,000` chars), `0600` atomic `O_NOFOLLOW` writes, monotonic `seq`, SHA-256 `idempotency_key` deduplication, and loop-breaker enforcement (`MAX_COORDINATION_HOPS = 2`, derived server-side per `correlation_id` — start a new `correlation_id` for a fresh chain). `vault watch` always streams live NDJSON lines immediately. Recipient matching on targeted handoffs relies on caller-reported `(harness_id, session_id)` identity (advisory coordination, not cryptographic auth).
- **Pull-only MCP coordination (`11` tools exact) & `SEP-3415` polling:**
  - `pg_context`: pass `include_coordination: true` and `since_seq` to pull active leases, open handoffs, and recent coordination events inline within the budget cap.
  - `pg_checkpoint`: use `pattern: "lease"` (`lease_action: "claim" | "release"`) or `pattern: "handoff"` (`handoff_action: "enqueue" | "accept" | "complete" | "archive"` with `correlation_id`, `hop_count`, `idempotency_key`, `result_capsule_id`).
  - JSON-RPC read-only methods: `events/list` (catalog) and `events/poll` (params: `name`/`kind`, `cursor`/`since_seq`, `limit`; returns `occurrences`, `nextCursor`, `hasMore`).
- **Phase-2 External Bridge Boundary:** Active cross-harness triggers (`codex queue`, Claude `SEP-3415` push, Antigravity `CreateConversation`, `inboundPolicy: accept|hold|refuse`, and HITL cross-repo gates) live exclusively outside `iwish-project-graph` in external Phase-2 orchestrators/sidecars.
