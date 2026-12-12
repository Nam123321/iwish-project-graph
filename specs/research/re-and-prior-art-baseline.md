---
title: Clean-Room RE & Architectural Baseline for `iwish-project-graph`
status: ACTIVE
anchors:
  - "[@research:RE-BASELINE-01]"
  - "[@adr:ADR-PG-HEADLESS-AXIS2]"
  - "[@adr:ADR-PG-BASE-DELTA-WORKTREE]"
  - "[@adr:ADR-PG-FEDERATED-VAULT]"
  - "[@adr:ADR-PG-INVARIANTS]"
---

# Clean-Room RE & Architectural Baseline (`[@research:RE-BASELINE-01]`)

> [!IMPORTANT]
> **Standalone Clean-Room Mandate:**
> `iwish-project-graph` is a standalone, MIT-licensed, 100% **headless** Rust polyglot code graph, multi-worktree Base+Delta overlay, and federated cross-harness Vault plugin (CLI + 2026 STDIO MCP). It contains **zero UI server/WebGL bundle** and **zero hardcoded references** to external orchestrators or host frameworks.

---

## 1. Comparative Baseline (`DeusData/codebase-memory-mcp` v0.12.1 & `sunerpy/codegraph-rust` v0.57.0)

| Dimension | Adopted Strength from `codegraph-rust` (`v0.57.0`) | Adopted Strength from `codebase-memory-mcp` (`v0.12.1`) | Target Architecture in `iwish-project-graph` |
| :--- | :--- | :--- | :--- |
| **Core Stack & Binary** | Rust workspace, feature-gated `tree-sitter` crates, `cap-std` sandboxed path jail, byte-identical deterministic JSON export (`BYTE_IDENTICAL`), fast stateless CLI (`76–221 ms`) & warm incremental sync (`112–644 ms`). | Single-file SQLite persistence, offline zero-API-cost extraction (`HTTP_CALLS`, `Route`, `Table`, `EnvVar`, Markdown `Section`, universal `ADR`), `index_coverage` honesty (`parse_partial`, `parse_unusable`, `skipped`), `observed_calls` runtime trace linking. | Rust workspace (`~18–30 MiB` tiered core binary), zero embedded WebUI (`graph-ui` omitted; emits Canonical Graph JSON + Mermaid/DOT). |
| **Axis Scope Boundary** | Pure Axis-2 polyglot AST + call/import resolution + FTS5 symbol search (`4` core low-token MCP tools by default). | Universal Markdown section/code-span resolution + ADR conventions (`adr/` directories, `Status` + `Decision`), separate from any proprietary framework semantics. | Pure **Axis-2 + Universal Markdown/ADR + Config-Driven Annotations** (`.project-graph.yaml` regex/tag patterns + generic `ingest_links` API). Host frameworks supply presets externally. |
| **Storage & Multi-Worktree** | Smaller DB footprint (`122–147 MiB`) via concise schema; `worktreeMismatch` detection. | Strict `$HOME` isolation via cache-dir env override (`CBM_CACHE_DIR`-style), preventing repo working-tree dirtiness. | **Base Snapshot + Git-Delta Overlay** anchored at `git --git-common-dir` (`~30–65 MiB` Base + `< 2 MiB`/worktree delta; lock-free `SQLITE_OPEN_READONLY`). |
| **Vault & Cross-Harness** | `stdio` MCP (`HOME`-isolated when redirected). | Persistent per-project ADR summaries; native multi-harness awareness. | First-class **Federated Vault** (`vault-index.sqlite` + immutable per-session capsules) cross-linked to repo-relative graph symbols & paths. |

---

## 2. Seven Non-Negotiable Load-Bearing Invariants (`[@adr:ADR-PG-INVARIANTS]`)

Optimizations MUST preserve these 7 empirical invariants discovered during prior-art analysis:

1. **Preserve `lsp_surface` Closure-Repair Semantics (`+ Zstd BLOB`):**
   - Retain deterministic per-file exported surface serialization + `surface_sha` hash (including explicit empty-surface rows so "no exports" stays distinct from "unindexed").
   - Store `defs_blob` compressed via **Zstd** (`4x–6x` smaller) and exclude non-code passive JSON data catalogs (`> 128 KiB`), `.gitignore`d outputs, and scratch directories (`prevents > 60% DB bloat` without breaking incremental closure repair).
2. **Preserve `local_name_gen` Edge Dedup Key & Partial `url_path` Indexing:**
   - Keep an explicit non-null discriminator column on `edges` (e.g., `local_name_gen = COALESCE(local_name, '')`) inside the `UNIQUE(source_id, target_id, type, local_name_gen)` constraint so multiple named imports between the same two modules never collide or fail deduplication.
   - Replace dense full-table `url_path` indexes with partial indexes (`WHERE url_path IS NOT NULL`) and avoid duplicating single-project prefixes across redundant edge indexes.
3. **Separate Storage Key from Repo-Relative `qualified_name` (`[@adr:ADR-PG-BASE-DELTA-WORKTREE]`):**
   - Key the cache directory/DB identity by `sha256(abs_git_common_dir)[:12]` (falling back to `sha256(canonical_root)[:12]` for non-git paths) to guarantee zero collisions across identically named folders.
   - Store all `file_path`, `qualified_name`, and `observed_calls` keys strictly **repo-relative** (zero machine/worktree path prefixes). This preserves trace joins across reindexes and fixes cross-worktree `compare_graphs`.
4. **Single-Writer Coordinator + WAL-to-`DELETE` Seal + Immutable Direct Reads:**
   - Perform indexing/mutations inside a single serialized writer using `PRAGMA journal_mode = WAL`, then checkpoint and seal published base snapshots back to `PRAGMA journal_mode = DELETE` (`merge-base-<sha12>.db` atomic pointer swap).
   - Serve stateless CLI read queries (`query`, `trace`, `impact`, `vault_search`) via direct **`SQLITE_OPEN_READONLY | immutable`** (< 15 ms, zero temp-daemon spawn, zero orphaned WAL read-locks).
5. **Tiered Variable Filtering (Never Blindly Drop All Variables):**
   - Retain module-level constants, exported bindings, config/env bindings (`EnvVar`/`CONFIGURES`), and top-level function-valued `const` declarations; skip only local temporary variables scoped inside function bodies unless `--include-locals` is requested.
6. **Lazy External Resource Loading for Semantic Vectors:**
   - Keep optional pretrained token embedding tables (for cosine / RotSQ / multi-signal semantic similarity edges) as an external lazy-`mmap` pack rather than baking 30 MiB static arrays into the core binary.
7. **100% Offline Single-Binary Grammar Packaging (Zero Runtime `dlopen`):**
   - Avoid fragile runtime `.so`/`.dylib` plugin downloads (breaks air-gapped CI & macOS hardened runtime). Keep core polyglot grammars (`~15` primary languages) statically compiled in the default profile (`~18–30 MiB`), with optional full-pack compile feature or in-binary Zstd parse-table decompression.

---

## 3. Constitutional Boundaries (`[@adr:ADR-PG-HEADLESS-AXIS2]`, `[@adr:ADR-PG-FEDERATED-VAULT]`)

- **Headless Engine Rule:** Emit deterministic `Canonical Graph JSON` (with explicit `schema_version`, `base_sha`, `worktree_delta`, `degraded_inputs`), `Mermaid`, and `Graphviz DOT` only. Visual rendering belongs to the calling environment (host IDE/UI skills or agent-generated views).
- **Generic Annotation & Link Ingestion:** Support `.project-graph.yaml` regex/tag rules and an `ingest_links` command so any host system (Jira, RFCs, SARIF security scanners, or SDLC spec anchors) can attach semantic links without polluting core binary schemas.
- **Federated Vault Quarantine (`MCP-WRAPPER-GOV-v1` Compatible):** Store session capsules at `PG_VAULT_DIR` (default `<git_common_dir>/project-graph-vault/`) with secret/path redaction before persistence, strict `project_root` path-jail enforcement, and explicit provenance metadata on every returned record so consuming agents can fence foreign-session notes safely.
