---
id: "HUB-ARCHITECTURE"
type: "core-hub"
status: "ACTIVE"
summary: "7-Crate Headless Rust Workspace Architecture, Capacity Contracts & 10 MADR ADRs (`Base+Delta`, Dual-Layer Vault, Leiden Analytics, 4-Layer Bridge, Offline HTML Snapshot, Verbatim Evidence, Corpus Hygiene & Portable Vault MVP)"
applies_when: "Designing crates, checking colocation, capacity budgets, or reviewing ADRs ([@adr:*])"
tags: ["architecture", "rust", "sqlite", "tree-sitter", "worktree", "vault", "adr", "mcp"]
---
# ARCHITECTURE.md — `iwish-project-graph` System Architecture Hub

> **Index Shard:** `specs/_index/architecture.yaml` | **Updated:** `2026-12-08`
> **Research Baseline:** [specs/research/re-and-prior-art-baseline.md](research/re-and-prior-art-baseline.md) (`[@research:RE-BASELINE-01]`)

---

## 1. Tech Stack & 7-Crate Workspace Colocation (`iwish.config.yaml`)

- **Core Stack:** Rust `1.82+`, `tree-sitter` (tiered static grammar crates, offline 0-`dlopen`), `rusqlite` (bundled SQLite `3.46+` with FTS5 + `dbstat`), `zstd`, `ignore` (`.gitignore` walker), `gix` / `git2` or strict argv `git`, `cap-std` path sandbox, `serde`/`serde_json` (`BYTE_IDENTICAL` canonical export).
- **Crate Boundaries (`crates/`):**
  - `crates/pg-core` — Git common-dir resolution, repo ID hashing (`sha256(git_common_dir)[:12]`), `PG_CACHE_DIR` `$HOME` isolation, `.pgignore`/`.gitignore` traversal, read-only corpus `census` (`code | test | fixture | generated`), generated-file classification, hardened 5-class secret/PII/URL/Base64/env redactor, config loader (`.project-graph.yaml`).
  - `crates/pg-extract` — Tiered polyglot `tree-sitter` extraction, two-pass symbol/call/route/SQL/Markdown/ADR/annotation resolvers, identifier-segment splitting (`camelCase`/acronym/NFD), tiered `Variable` filter, `lsp_surface` canonical serializer, optional `mmap` semantic vector scorer (`P1`).
  - `crates/pg-store` — Single-writer SQLite WAL pipeline, `Zstd` `lsp_surface` BLOB store, `local_name_gen` edge dedup, partial `url_path` indexing, WAL -> `DELETE` snapshot sealing, lock-free `SQLITE_OPEN_READONLY | immutable` reader, segment-aware FTS5 (`schema_version = 3` with safe v2 read fallback), and reverse `file:line` enclosing symbol lookup.
  - `crates/pg-worktree` — `Base Snapshot + Git-Delta Overlay` coordinator (`merge-base-<sha12>.db` + `wt-<id>.delta.db` + `tombstones`), UNION query merger, repo-relative cross-worktree `compare`, deterministic Leiden community & God Node analytics, and overlay-aware `locate`.
  - `crates/pg-vault` — Dual-Layer Federated Vault (`<git_common_dir>/project-graph-vault/` or `PG_VAULT_DIR` canonical files + `vault-index.sqlite` FTS5 + `vault_links` to graph symbols, 6 Vault Patterns, portable `SessionCapsule` with `code_refs`/IDPI fence, atomic Tier-0 `vault-index.yaml`, 4-Layer Cross-App Artifact Bridge + `STALE_BY_CODE_CHANGE`, secret redaction, IDPI provenance tagging).
  - `crates/pg-mcp` — 2026 STDIO MCP JSON-RPC 2.0 server (`11` streamlined tools: `pg_context` with optional verbatim `include_source` + `pg_locate` + `pg_checkpoint` + `pg_analyze` + `pg_export` + `pg_search/callers/trace/impact/index/ingest`, actionable read-equivalence `initialize.instructions`, `--read-only` PEP enforcement, adaptive inline response caps, parent watchdog).
  - `crates/pg-cli` — Chromeless CLI binary `project-graph` (`index`, `query`, `callers`, `trace`, `impact`, `locate`, `census`, `communities`, `god-nodes`, `compare`, `status`, `export`, `vault [pack|read|pattern|bridge]`, `context`, `checkpoint`, `ingest`, `doctor`, `mcp`) plus Tab 3 Vault Context Picker (`workbench.html`).

---

## 2. Topology & Layer Isolation Diagram

```text
+------------------------------------------------------------------------------+
| CONSUMING HOSTS (100% Optional Dependency on Host Side)                      |
|  Native IDEs / Agent Harnesses (Antigravity, Claude Code, Codex, Cursor, Pi) |
|  Host Diagram Renderers / Topology Scanners / SARIF & Audit Integrations      |
+--------------------------------------+---------------------------------------+
                                       | STDIO MCP (11 tools) | CLI (<15ms RO) | JSON IR
                                       v
+------------------------------------------------------------------------------+
| project-graph (Headless Rust Binary, ~18-30 MiB Core, 0 WebUI)               |
|                                                                              |
|  [pg-cli] / [pg-mcp (PEP + ReadOnly + Watchdog)]                             |
|       |                                                                      |
|       +---> [pg-worktree: Lock-Free Union Reader]                            |
|       |        ├── Base (immutable DELETE DB @ <common-dir>/base-<sha>.db)   |
|       |        └── Worktree Delta (tiny WAL DB @ overlays/wt-<id>.delta.db)  |
|       |                                                                      |
|       +---> [pg-vault: Dual-Layer Federated Vault]                           |
|       |        ├── Layer 1 Plain Files: PG_VAULT_DIR (default project-graph-vault/) |
|       |        └── Layer 2 FTS5 Bridge: vault-index.sqlite <-> graph symbols |
|       |                                                                      |
|       +---> [pg-extract + pg-store] (Single-Writer Lock, Zstd lsp_surface)   |
+------------------------------------------------------------------------------+
```

---

## 3. Capacity, Latency & Footprint Budgets (`Little's Law` & Hardware Targets)

| Target Metric | Reference Baseline (`codebase-memory-mcp`) | Target SLA (`iwish-project-graph`) | Mechanism Enforcing Target |
| :--- | :---: | :---: | :--- |
| **Core Binary Footprint** | `319.28 MiB` | **`18–30 MiB`** (`-90%`) | Core `~15` language grammars + zero WebUI (`-29 MiB`) + external lazy vector pack (`-30 MiB`). |
| **DB Size (`Medium 1.5K` / `Large 10.9K` file monorepo)** | `303 MiB` / `439 MiB` | **`<= 45 MiB` / `<= 75 MiB`** | Zstd `lsp_surface` BLOB + data-JSON pruning (`-157 MiB` on medium cataloged repos), partial `url_path` index, tiered `Variable`. |
| **Worktree Incremental Delta (`8` parallel worktrees)** | `~3.5 GiB` (`8 x 439 MiB`) | **`1 Base + 8 x (<2 MiB) <= 91 MiB`** | Shared immutable `base.db` at `git_common_dir` + per-worktree `git diff` delta overlay. |
| **Stateless Cold CLI Read Latency** | `698–1,955 ms` (temp daemon) | **`< 15 ms` (`p95`)** | Direct `SQLITE_OPEN_READONLY \| immutable` without daemon spawn. |
| **Persistent `stdio` MCP Query Latency** | `18.7–31.4 ms` | **`< 25 ms` (`p95`)** | In-process prepared SQLite statements over mmap cache. |
| **Warm Incremental Sync (Small Edit)** | `1,956–2,463 ms` | **`< 250 ms` (`p95`)** | `surface_sha` closure repair + modified-file-only delta transaction. |
| **Concurrent Read Throughput (`16` agents)** | Serialized or daemon-queued | **`16/16` lock-free (`0` `SQLITE_BUSY`)** | Immutable sealed `DELETE` base snapshots + read-only delta attach. |

---

## 4. Architectural Decision Records (`[@adr:*]`)

- `[@adr:ADR-01]` **Headless Data Engine Rule:** Strictly omit embedded web servers and UI bundles. Emit deterministic Canonical Graph JSON IR v1, Mermaid, and DOT so host visual skills or coding agents own presentation.
- `[@adr:ADR-02]` **7 Load-Bearing Invariants Lock:** Preserve `lsp_surface` closure-repair (`v:2`, explicit empty rows, Zstd-compressed), `local_name_gen` edge dedup key, `surface_sha` incremental check, partial `url_path` index, single-writer publication with WAL -> `DELETE` sealing, parent-death watchdog, and non-local `Variable` retention (`[@adr:ADR-PG-INVARIANTS]`).
- `[@adr:ADR-03]` **Content-Addressed Common-Dir Storage & Repo-Relative QNs:** Isolate DB storage via `sha256(abs_git_common_dir)[:12]` inside `PG_CACHE_DIR` (or `<git_common_dir>/project-graph/`) while keeping all stored `file_path`, `qualified_name`, and `observed_calls` keys strictly repo-relative to fix cross-worktree `compare` and `Base+Delta` merges.
- `[@adr:ADR-04]` **Base Snapshot + Git-Delta Overlay:** Never re-index full repositories per git worktree; materialize only changed/dirty files and `tombstones` into `wt-<id>.delta.db` and merge at query time over the read-only sealed `base.db`.
- `[@adr:ADR-05]` **Dual-Layer Federated Vault & Host Fallback Contract:** Store canonical session capsules, leases, and handoff queues as secret-redacted plain files (`Markdown` + `JSON`/`JSONL`) under `PG_VAULT_DIR` (default `<git_common_dir>/project-graph-vault/`). Any host orchestrator without `project-graph` installed reads/writes Layer 1 directly via its own lightweight fallback; when `project-graph` is enabled, Layer 2 (`vault-index.sqlite`) provides `< 10 ms` FTS5 search and Axis-2 symbol cross-links (`[@adr:ADR-PG-FEDERATED-VAULT]`).
- `[@adr:ADR-06]` **Config-Driven Annotations & Neutral Extensions:** Support user/host tag regexes in `.project-graph.yaml` and external `ingest` payloads (`annotations`, `observed_calls`, `diagnostics`) with zero hardcoded references to external SDLC frameworks.
- `[@adr:ADR-07]` **Tiered Offline Single-Binary Grammars (Zero Runtime `dlopen`):** Bundle `~15` core languages (`Python`, `TS/TSX`, `JS`, `Rust`, `Go`, `Java`, `C/C++`, `SQL`, `Prisma`, `Markdown`, `YAML`, `JSON`, `TOML`, `Shell`) statically in the default binary and optionally enable full language packs via Cargo feature flags or Zstd parse-table compression.
- `[@adr:ADR-08]` **Single-File Zero-Server Offline HTML Export (`export --format html`):** Extend `ADR-01` cleanly for human/agent inspection without violating zero-daemon or binary-budget rules: emit a deterministic, CSP-locked (`default-src 'none'`), zero-CDN, XSS-escaped single-file 3-tab HTML document (`Map | Timeline & Artifacts | Garden & Profile`) using pure inline vanilla JS/CSS (`< 30 KiB` template, `0` HTTP server ports, `0` React/Three.js bloat).
- `[@adr:ADR-09]` **Read-Equivalent Verbatim Slicing, `ranges_trustworthy` Freshness Gate & Adaptive Inline Budget (`[@lib:dna-spannercg]`):** Adopt clean-room evidence-first retrieval patterns without pulling external Cloud Spanner, Docker Omni (`16 GB` RAM), or Node.js/WASM runtimes into the Rust binary. Keep `pg_context` metadata-only (`4,000` chars default) for backward compatibility; when `include_source: true`, read strictly jail-confined disk slices verified against indexed SHA-256 (`fresh | drifted | missing`), suppress range-based slicing when `ranges_trustworthy == false` to prevent stale line mis-citations, redact secrets/home paths, and cap responses monotonically under an inline ceiling (`13K / 18K / 24K` chars) so host harnesses never externalize payloads to temp files.
- `[@adr:ADR-10]` **Manual Distilled Portable Vault MVP & 3-Tier Progressive Context Index (`vault-index.yaml` + `pg_context`):** Layer-1 capsule Markdown+YAML frontmatter is the canonical metadata SSOT; `vault-index.yaml` (`<= 2 KB`) is the single atomic machine-readable Tier-0 routing manifest (injected at most once per session, never every turn); `vault-index.sqlite` stays a derived search accelerator (never a second SSOT); `vault pack` explicitly materializes redacted, IDPI-fenced capsules into user-visible gitignored `.project-graph/portable/` (`0600` permissions, never inside `.git/`); MVP uses model-controlled `pg_context(mode="vault")` (`11` MCP tools total, zero tool sprawl), explicitly deferring MCP Resources (`pg-vault://`), Copy MCP URI, raw transcript archives, `$HOME` crawling, locked IDE SQLite scraping (`state.vscdb`/`threads.db`), per-harness auto-hooks, `CLAUDE.md`/`AGENTS.md` auto-inject, and `vault_fts` segment migration to V2.
- `[@adr:ADR-11]` **Graph-Grounded Passive Semantic Data Plane vs External Active Bridge Separation:** Following the `/party-mode` adversarial council verdict, `iwish-project-graph` MUST remain a **0-daemon, 0-port, `$HOME`-free, 11-tool STDIO MCP passive semantic data plane** rather than implementing a generic agent mail broker (`mcp_agent_mail_rust` overlap), PTY/UI wake injectors, or cross-project auto-trigger daemons (which introduce Confused Deputy / IDPI worm blast radius and break `ADR-01`, `ADR-03`, `ADR-05`, `ADR-06`, and `ADR-10`). **Phase 1 (`E12`)** lives inside `iwish-project-graph`: Symbol-Scoped TTL Leases + 1-hop blast-radius overlap warnings, monotonic IDPI-fenced `events.jsonl` with `hop_count <= 2` loop-breaker and `idempotency_key` deduplication, pull-only coordination extensions inside `pg_context`/`pg_checkpoint`, read-only `SEP-3415` `events/list` + `events/poll`, and CLI `vault events` / bounded `vault watch` NDJSON. **Phase 2 (External Consumer Contract)** lives strictly outside `iwish-project-graph` (in an opt-in host orchestrator / `Iwish-2.0` sidecar) consuming `vault watch` or `events/poll`, enforcing `inboundPolicy: accept|hold|refuse`, requiring HITL consent across repo boundaries, and dispatching through official harness APIs (`codex queue`, Claude `SEP-3415`/socket, Antigravity `CreateConversation`).
