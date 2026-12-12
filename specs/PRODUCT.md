---
id: "HUB-PRODUCT"
type: "core-hub"
status: "ACTIVE"
summary: "Standalone-First Headless Rust Polyglot Code Graph, Multi-Worktree Base+Delta Overlay & Federated Vault Product Vision (`12` FRs)"
applies_when: "Checking FRs ([@fr:*]), Personas ([@persona:*]), or Standalone vs Host Boundaries"
tags: ["product", "prd", "fr", "personas", "rust", "code-graph", "multi-worktree", "vault", "mcp"]
---
# PRODUCT.md — `iwish-project-graph` Executive Product Hub

> **Mission:** Standalone-first headless Rust polyglot code graph, multi-worktree Base+Delta overlay, and federated cross-harness knowledge vault MCP/CLI plugin.
> **Clean-Room Research Baseline:** [specs/research/re-and-prior-art-baseline.md](research/re-and-prior-art-baseline.md) (`[@research:RE-BASELINE-01]`)

---

## 1. Target Personas (`[@persona:*]`)

- `[@persona:SOLO-DEV]` — **Polyglot Developer & AI Coding User:** Installs one self-contained Rust binary (`pg` / `project-graph`) as an offline MCP/CLI plugin across any TypeScript/Python/Rust/Go/Java/SQL repo to trace callers, blast radius, HTTP/DB edges, and docs at `0` LLM cost.
- `[@persona:SWARM-ORCHESTRATOR]` — **Multi-Worktree & Parallel Sub-Agent Coordinator:** Runs `N` parallel worktrees or concurrent read-only/mutating CLI agents (`Antigravity`, `Claude Code`, `Codex`, `Grok Build`, `Cursor`, `OMP`, `Pi`) sharing `1` immutable `base.db` page cache plus `< 2 MiB` per-worktree deltas with `0` `SQLITE_BUSY`.
- `[@persona:HOST-FRAMEWORK]` — **Orchestration Platform Integrator:** Connects external governance, SARIF security scanners, Jira/RFC linkers, or host visual diagram compilers via Canonical Graph JSON IR, config-driven `.project-graph.yaml` annotations, and `ingest_links`, while maintaining 100% fallback readiness when `project-graph` is absent.

---

## 2. Explicit Scope Boundaries & Anti-Goals (`Headless Engine Rule`)

1. **Zero Embedded WebUI or HTTP Asset Bloat:** Never ship an embedded Three.js/React WebUI (`-29 MiB`) or bind local web ports by default. Output deterministic `Canonical Graph JSON`, `Mermaid`, and `Graphviz DOT` for host UI tools or agent-native rendering.
2. **Zero Hardcoded Host-Framework Coupling:** Never hardcode vendor-specific spec frameworks (e.g., proprietary SDLC anchors or `specs/*.md` conventions) inside the Rust engine; expose neutral config-driven `annotations` and `ingest_links`.
3. **Zero Runtime `dlopen` Plugin Fragility:** Never download or `dlopen` native `.so`/`.dylib` grammars at runtime; ship offline single-binary tiered static/Zstd-packed grammars.
4. **Zero `$HOME` or Working-Tree Pollution:** Isolate all caches/DBs under `<git_common_dir>` or explicit `PG_CACHE_DIR`; never write stray state inside `$HOME` or dirty `git status`.

---

## 3. Standalone Chromeless Surface Topology (`portal_id: none` UI)

- **`cli`:** Self-contained binary `project-graph` (`index | query | callers | trace | impact | compare | export | vault | ingest | mcp | doctor`, chromeless stdout/JSON).
- **`mcp`:** 2026 Model Context Protocol Server (`STDIO` only by default, `10` intent-aggregated tools, `--read-only` mode).

---

## 4. Functional Requirements Master Index (`[@fr:*]`)

| ID | Capability (1 Actor + 1 Portal + Verifiable State) | Priority | Status | Target Crate / Owner |
| :--- | :--- | :---: | :---: | :--- |
| `[@fr:FR-01]` | **Content-Addressed Cache Isolation & Repo Discovery:** Resolve canonical repo ID via `sha256(git_common_dir)` (`PG_CACHE_DIR`-isolated, zero `$HOME` writes) and walk workspace files honoring `.gitignore`, `.pgignore`, scratch dirs, and symlinks (`cap-std` jail). | `P0` | `ACTIVE` | `pg-core` |
| `[@fr:FR-02]` | **Tiered Offline Polyglot AST, Route & DB Extraction (`~15` Core Languages):** Extract files, functions, classes, methods, tiered `Variable` bindings (keeping module/exported/handler/env bindings), HTTP routes/calls, SQL/Prisma tables, Markdown sections, and universal ADRs via single-binary `tree-sitter`. | `P0` | `ACTIVE` | `pg-extract` |
| `[@fr:FR-03]` | **Two-Pass Resolution & Edge Dedup (`local_name_gen`):** Run deterministic `unresolved_refs -> resolved_refs` resolution for `CALLS`, `IMPORTS` (with `local_name_gen` dedup), `HTTP_CALLS`, `READS_TABLE`, `MENTIONS`, `TESTS`, and `SUPERSEDES` with edge `provenance` and `index_coverage` (`parse_partial`/`parse_unusable`/`skipped`). | `P0` | `ACTIVE` | `pg-extract` + `pg-store` |
| `[@fr:FR-04]` | **Zstd `lsp_surface` Closure-Repair Cache & Data Catalog Pruning:** Serialize deterministic exported symbol surfaces (`v:2` + `surface_sha` + explicit empty rows), compress `defs_blob` via Zstd (`4x-6x`), and skip passive JSON/data catalogs (`> 128 KiB`) and derived plugin mounts. | `P0` | `ACTIVE` | `pg-store` |
| `[@fr:FR-05]` | **Single-Writer WAL -> `DELETE` Seal + Direct `< 15 ms` Immutable Reads:** Serialize mutations in one writer using WAL, seal published snapshots cleanly to `DELETE` mode, and serve stateless CLI/read-only queries via direct `SQLITE_OPEN_READONLY \| immutable` (`0` temp-daemon cold tax). | `P0` | `ACTIVE` | `pg-store` + `pg-cli` |
| `[@fr:FR-06]` | **Multi-Worktree `Base + Git-Delta Overlay` & Fixed `compare`:** Share 1 sealed `base.db` (`merge-base-<sha12>.db`) across all git worktrees, index only `git diff` + dirty files into `< 2 MiB` `wt-<id>.delta.db` + `tombstones`, use repo-relative `qualified_name`, and execute accurate cross-worktree graph diffs. | `P0` | `ACTIVE` | `pg-worktree` |
| `[@fr:FR-07]` | **Dual-Layer Federated Cross-Harness Vault (`Layer 1 Files + Layer 2 FTS5`):** Persist secret-redacted immutable session capsules & handoff cards in plain Markdown/JSONL under `PG_VAULT_DIR` (default `<git_common_dir>/project-graph-vault/`, SSOT fallback layer) and index them with BM25 + `vault_links` to Axis-2 symbols in `vault-index.sqlite`. | `P0` | `ACTIVE` | `pg-vault` |
| `[@fr:FR-08]` | **Config-Driven Annotations & External Link/Trace Ingestion:** Extract custom tag patterns (e.g., Jira/RFC/host anchors) defined in `.project-graph.yaml` and support idempotent `ingest` for runtime `observed_calls`, SARIF diagnostics, and external link batches keyed by repo-relative `qualified_name`. | `P0` | `ACTIVE` | `pg-extract` + `pg-store` |
| `[@fr:FR-09]` | **Headless IR & Diagram Export (`JSON IR` / `Mermaid` / `DOT`):** Export deterministic byte-identical Canonical Graph JSON IR v1 (including `base_sha`, delta flags, layer hints, `index_coverage`), filtered Mermaid, and Graphviz DOT slices for host visual renderers or agent-native diagrams. | `P0` | `ACTIVE` | `pg-cli` + `pg-mcp` |
| `[@fr:FR-10]` | **2026 `10`-Tool STDIO MCP Server + `--read-only` PEP + Parent Watchdog:** Expose `10` intent-aggregated MCP tools with accurate `readOnlyHint`/`destructiveHint` annotations, IDPI output wrapping, secret redaction, `5,000`-char response caps, `--read-only` write lock, and parent-exit watchdog cleanup. | `P0` | `ACTIVE` | `pg-mcp` |
| `[@fr:FR-11]` | **External CLI Swarm Projection Helper (`doctor` / `env`):** Output isolated read-only env descriptors (`PG_CACHE_DIR`, `PG_BASE_DB`, `PG_DELTA_DB`, `PG_VAULT_DIR`) and pre-sliced 3-Zone context JSON for external headless coding CLIs (`0` redundant indexing). | `P1` | `ACTIVE` | `pg-cli` + `pg-worktree` |
| `[@fr:FR-12]` | **Lazy `mmap` Semantic Vector Pack (`RotSQ` 4-Bit):** Optional external pretrained token embedding pack (`0` bytes in core binary, `0` RAM when disabled) enabling multi-signal semantic similarity discovery (`SEMANTICALLY_RELATED`). | `P1` | `ACTIVE` | `pg-extract` + `pg-store` |
