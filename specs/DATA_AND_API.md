---
id: "HUB-DATA_AND_API"
type: "core-hub"
status: "ACTIVE"
summary: "SQLite Base+Delta & Federated Vault DDL, Crate DDR Ownership (`OWNS/MUTATES/READS`), Canonical Graph JSON IR v1 & Dual-Layer Fallback Contract"
applies_when: "Designing SQLite tables ([@entity:*]), DDR claims, Canonical Graph JSON IR, or Vault Contracts ([@api:*])"
tags: ["data", "sqlite", "fts5", "zstd", "ddl", "ddr", "vault", "ir", "api"]
---
# DATA_AND_API.md — `iwish-project-graph` Data, Schema & IR Contracts

> **Index Shard:** `specs/_index/data.yaml` | **Updated:** `2026-12-08`
> **Architecture Owner:** [specs/ARCHITECTURE.md](ARCHITECTURE.md)

---

## 1. Crate DDR Ownership Matrix (`OWNS / MUTATES / READS`)

| Crate / Domain | `OWNS` Entities | `MUTATES` Entities | `READS` Entities |
| :--- | :--- | :--- | :--- |
| **`pg-core`** | `[@entity:RepoIdentity]`, `[@entity:IndexConfig]` | — | `.gitignore`, `.pgignore`, `.project-graph.yaml` |
| **`pg-store`** | `[@entity:GraphNode]`, `[@entity:GraphEdge]`, `[@entity:EdgeConfidence]`, `[@entity:LspSurface]`, `[@entity:FileHash]`, `[@entity:IndexCoverage]`, `[@entity:Annotation]`, `[@entity:ObservedCall]`, `[@entity:Diagnostic]` | `nodes`, `edges`, `lsp_surface`, `file_hashes`, `index_coverage`, `annotations`, `observed_calls`, `diagnostics`, `nodes_fts` | `RepoIdentity` |
| **`pg-worktree`** | `[@entity:WorktreeManifest]`, `[@entity:DeltaTombstone]`, `[@entity:LeidenCommunity]`, `[@entity:GodNode]` | `overlays/wt-<id>.delta.db`, `tombstones` | `base.db` (`READ ONLY`), `WorktreeManifest` |
| **`pg-vault`** | `[@entity:VaultDocument]`, `[@entity:VaultLink]`, `[@entity:VaultPattern]`, `[@entity:ArtifactBridgePointer]` | `vault/sessions/**`, `decisions/**`, `lessons/**`, `runbooks/**`, `checkpoints/**`, `profiles/**`, `garden/**`, `artifact-bridge.jsonl`, `vault-index.sqlite` | `nodes` (`qualified_name`, `file_path`), `VaultDocument`, workspace native artifacts (read-only pointers) |
| **`pg-cli` / `pg-mcp`** | `[@api:CanonicalGraphIR]`, `[@api:McpToolSurface]` | Dispatches write commands under single-writer lock | All read views via `pg-worktree` & `pg-vault` |

---

## 2. Canonical SQLite Schemas

### 2.1 `base.db` & `wt-<id>.delta.db` Graph Schema (`[@entity:GraphNode]`, `[@entity:GraphEdge]`, `[@entity:LspSurface]`)

All `file_path` and `qualified_name` fields are **repo-relative POSIX strings** (zero machine/worktree prefixes). Single-project-per-DB eliminates redundant `project` column copies inside high-volume edge B-trees.

```sql
CREATE TABLE IF NOT EXISTS store_meta (
  k TEXT PRIMARY KEY,
  v TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS file_hashes (
  rel_path TEXT PRIMARY KEY,
  sha256 TEXT NOT NULL,
  mtime_ns INTEGER NOT NULL DEFAULT 0,
  size_bytes INTEGER NOT NULL DEFAULT 0,
  lang TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS nodes (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  label TEXT NOT NULL,                  -- File, Folder, Module, Class, Function, Method, Variable, Route, Table, EnvVar, Section, ADR
  name TEXT NOT NULL,
  qualified_name TEXT NOT NULL UNIQUE,  -- Strictly repo-relative canonical QN
  file_path TEXT NOT NULL DEFAULT '',
  start_line INTEGER NOT NULL DEFAULT 0,
  end_line INTEGER NOT NULL DEFAULT 0,
  props_zstd BLOB,                      -- Optional Zstd-compressed JSON properties when > 256 bytes
  props_json TEXT NOT NULL DEFAULT '{}' -- Small inline JSON properties
);
CREATE INDEX IF NOT EXISTS idx_nodes_file ON nodes(file_path);
CREATE INDEX IF NOT EXISTS idx_nodes_label_name ON nodes(label, name);

CREATE TABLE IF NOT EXISTS edges (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  source_id INTEGER NOT NULL REFERENCES nodes(id) ON DELETE CASCADE,
  target_id INTEGER NOT NULL REFERENCES nodes(id) ON DELETE CASCADE,
  type TEXT NOT NULL,                   -- CALLS, IMPORTS, HTTP_CALLS, READS_TABLE, WRITES, TESTS, MENTIONS, SUPERSEDES, CONTAINS
  url_path TEXT DEFAULT NULL,
  local_name_gen TEXT NOT NULL DEFAULT '', -- #768: non-null dedup discriminator for IMPORTS
  props_json TEXT NOT NULL DEFAULT '{}',
  UNIQUE(source_id, target_id, type, local_name_gen)
);
CREATE INDEX IF NOT EXISTS idx_edges_src_type ON edges(source_id, type);
CREATE INDEX IF NOT EXISTS idx_edges_tgt_type ON edges(target_id, type);
CREATE INDEX IF NOT EXISTS idx_edges_type_src ON edges(type, source_id);
CREATE INDEX IF NOT EXISTS idx_edges_url_path ON edges(url_path) WHERE url_path IS NOT NULL;

CREATE TABLE IF NOT EXISTS lsp_surface (
  rel_path TEXT PRIMARY KEY,
  surface_sha TEXT NOT NULL,            -- SHA-256 of canonical uncompressed v:2 surface JSON
  codec_version INTEGER NOT NULL DEFAULT 2,
  defs_zstd BLOB NOT NULL,              -- Zstd-compressed exported symbol & Python namespace facts
  ref_bloom BLOB DEFAULT NULL,
  config_ctx TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS index_coverage (
  rel_path TEXT NOT NULL,
  kind TEXT NOT NULL,                   -- parse_partial | parse_unusable | skipped_read | skipped_oversized | skipped_catalog
  detail TEXT NOT NULL DEFAULT '',
  PRIMARY KEY (rel_path, kind)
);

CREATE TABLE IF NOT EXISTS annotations (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  namespace TEXT NOT NULL,              -- Neutral tag namespace (e.g., jira, rfc, fr, adr, entity)
  key TEXT NOT NULL,
  file_path TEXT NOT NULL,
  line INTEGER NOT NULL DEFAULT 0,
  target_qn TEXT DEFAULT NULL,
  UNIQUE(namespace, key, file_path, line)
);
CREATE INDEX IF NOT EXISTS idx_annotations_ns_key ON annotations(namespace, key);

CREATE TABLE IF NOT EXISTS observed_calls (
  caller_qn TEXT NOT NULL,
  callee_qn TEXT NOT NULL,
  label TEXT NOT NULL DEFAULT '',
  hit_count INTEGER NOT NULL DEFAULT 1,
  last_seen TEXT NOT NULL,
  PRIMARY KEY (caller_qn, callee_qn, label)
);

CREATE TABLE IF NOT EXISTS diagnostics (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  tool TEXT NOT NULL,
  rule_id TEXT NOT NULL,
  severity TEXT NOT NULL,
  file_path TEXT NOT NULL,
  line INTEGER NOT NULL DEFAULT 0,
  target_qn TEXT DEFAULT NULL,
  message TEXT NOT NULL
);

CREATE VIRTUAL TABLE IF NOT EXISTS nodes_fts USING fts5(
  name, qualified_name, label, file_path, doc_text,
  tokenize='unicode61 remove_diacritics 2'
);

-- Used ONLY inside wt-<id>.delta.db overlays
CREATE TABLE IF NOT EXISTS tombstones (
  rel_path TEXT PRIMARY KEY,
  reason TEXT NOT NULL DEFAULT 'deleted_or_modified'
);
```

### 2.2 Dual-Layer Federated Vault Schema & Host Fallback (`[@entity:VaultDocument]`, `[@entity:VaultLink]`)

Anchored at **`PG_VAULT_DIR`** (defaulting to `<git_common_dir>/project-graph-vault/`, with an optional host-configured path):
- **Layer 1 — Canonical On-Disk Source of Truth (Works 100% WITHOUT `project-graph`):**
  - `sessions/<harness_id>/<session_id>.md`: YAML frontmatter (`session_id`, `harness_id`, `branch`, `worktree_id`, `story_id`, `touched_files`, `touched_symbols`, `annotations`, `updated_at`, redacted `summary`).
  - `vault-sessions.json` (active path claims/leases), `handoff-queue.jsonl` (`open -> accepted -> completed | archived`), `timeline.jsonl`.
  - Any host orchestrator or IDE workflow running without `project-graph` reads and writes **Layer 1 directly** via plain-file/lexical fallback.
- **Layer 2 — `vault-index.sqlite` FTS5 + Graph Cross-Link Index (`pg-vault`):**

```sql
CREATE TABLE IF NOT EXISTS vault_docs (
  doc_id TEXT PRIMARY KEY,              -- e.g. session:antigravity:<sid> or handoff:HO-...
  kind TEXT NOT NULL,                   -- session_capsule | handoff | adr | lesson
  harness_id TEXT NOT NULL,
  session_id TEXT NOT NULL DEFAULT '',
  branch TEXT NOT NULL DEFAULT '',
  worktree_id TEXT NOT NULL DEFAULT '',
  file_path TEXT NOT NULL,
  sha256 TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  body_md TEXT NOT NULL                 -- Secret- and path-redacted Markdown
);

CREATE TABLE IF NOT EXISTS vault_links (
  doc_id TEXT NOT NULL REFERENCES vault_docs(doc_id) ON DELETE CASCADE,
  link_kind TEXT NOT NULL,              -- file | symbol | annotation | branch
  target_ref TEXT NOT NULL,
  PRIMARY KEY (doc_id, link_kind, target_ref)
);
CREATE INDEX IF NOT EXISTS idx_vault_links_target ON vault_links(link_kind, target_ref);

CREATE VIRTUAL TABLE IF NOT EXISTS vault_fts USING fts5(
  doc_id UNINDEXED, title, body_md, harness_id, branch,
  tokenize='unicode61 remove_diacritics 2'
);
```

---

## 3. Canonical Graph JSON IR v1 & Export API (`[@api:CanonicalGraphIR]`)

Deterministic, byte-identical output for host visual renderers and coding agents (`pg export --format json|mermaid|dot`):

```json
{
  "schema_version": "1.0",
  "repo_id": "sha256_12hex",
  "base_sha": "abcdef123456",
  "worktree_id": "wt-main",
  "staleness": { "changed_on_disk": false, "stale_files_count": 0 },
  "coverage": { "indexed_files": 626, "parse_partial": 2, "skipped": 12 },
  "nodes": [
    { "id": "src.api.routes.create_order", "label": "Function", "layer_hint": "api", "file": "src/api/routes.py", "line": 42, "in_delta": true, "community_id": "comm-00", "is_god_node": false, "degree": 4 }
  ],
  "edges": [
    { "source": "src.api.routes.create_order", "target": "src.services.orders.persist", "type": "CALLS", "provenance": "static_ast", "confidence": "EXTRACTED" }
  ],
  "annotations": [
    { "namespace": "fr", "key": "FR-04", "file": "specs/PRODUCT.md", "line": 48, "target_qn": "src.api.routes.create_order" }
  ],
  "communities": [],
  "god_nodes": []
}
```

---

## 4. E07–E09 Extensions (`EdgeConfidence`, `6` Vault Patterns, `4`-Layer Bridge & `10`-Tool MCP)

- **`[@entity:EdgeConfidence]` (`pg-store` / `pg-extract`):** Every edge carries `"confidence": "EXTRACTED" | "INFERRED"` plus `"confidence_score"` inside `props_json` and `IrEdge`. `EXTRACTED` covers `CONTAINS`, `IMPORTS`, `SUPERSEDES`, `observed_calls`, and resolved AST `CALLS`/`TESTS`; `INFERRED` covers `SEMANTICALLY_RELATED`, `HTTP_CALLS`, `READS_TABLE`/`WRITES`, `MENTIONS`, and heuristic name-fallback `CALLS`.
- **`[@entity:LeidenCommunity]` & `[@entity:GodNode]` (`pg-worktree::analytics`):** Pure-Rust deterministic 3-phase Leiden clustering (Local Moving + BFS Internal Connectivity Refinement + Aggregation) and cross-community hub scoring exposed via `pg_analyze`, `communities`, and `god-nodes`.
- **`[@entity:VaultPattern]` (`pg-vault::patterns`):** `6` Layer-1 Markdown+YAML pattern directories (`decisions/`, `lessons/`, `runbooks/`, `checkpoints/<harness>/`, `profiles/`, `garden/`) with `code_refs` SHA-256 snapshots indexed into `vault-index.sqlite`.
- **`[@entity:ArtifactBridgePointer]` (`pg-vault::bridge`):** `4`-Layer bridge (`Native Artifact Discovery -> artifact-bridge.jsonl Pointer Registry -> vault_links Cross-Link -> STALE_BY_CODE_CHANGE Freshness Engine`) anchored on `repo_id + symbol_qn + git_sha`, covering Antigravity (`PG_ANTIGRAVITY_BRAIN_DIR`, `.antigravity/`), Claude (`CLAUDE.md`, `MEMORY.md`, `.claude/plans/`), Codex/OMP (`AGENTS.md`, `.codex/`, `.omp/`), and non-Iwish generic docs (`README.md`, `docs/`, `adr/`) without duplicating native files; bi-temporal `valid_from_sha`/`valid_to_sha`/`superseded_by` on Decisions & Checkpoints.
- **Streamlined MCP Tools (`[@api:McpToolSurface]` `10` total in E07–E09, expanded to `11` in E10):** `pg_context` (read-only entry door returning 4 layers + `STALE_BY_CODE_CHANGE` + `living_implicit_spec`), `pg_analyze` (Leiden + `LOC*(degree+churn)` God Nodes + `compare`), `pg_export` (with `--summary`), `pg_search`, `pg_callers`, `pg_trace`, `pg_impact`, `pg_checkpoint` (mutating exit door for checkpoints/sessions/all 6 Vault Patterns + bi-temporal supersede), `pg_index`, and `pg_ingest`.

---

## 5. E10 Extensions (`SourceSlice`, `EnclosingSymbolHit`, `CorpusCensusReport`, `nodes_fts` v3 & `11`-Tool MCP)

- **`[@entity:SourceSlice]` (`pg-worktree` / `pg-mcp` / `pg-cli`):** Redacted, verbatim line-numbered source evidence emitted when `pg_context` runs with `include_source: true` (or `context-pack --include-source`).
  - Fields: `file_path` (repo-relative POSIX), `start_line`, `end_line`, `freshness` (`"fresh" | "drifted" | "missing"`), `ranges_trustworthy` (`bool`, `true` only when disk SHA-256 matches indexed `file_hashes.sha256`), `numbered_lines` (formatted `<line>\t<code>`), `symbols` (overlapping QNs), `redacted: true`.
  - Adjacent/overlapping ranges within a `gap_threshold` (`7 / 8 / 12 / 15` lines by repo tier) merge into one contiguous slice; when `ranges_trustworthy == false`, indexed line slicing is suppressed and an explicit drift notice instructs reading that file directly.
- **`[@entity:EnclosingSymbolHit]` (`pg-store` / `pg-worktree` / `pg-mcp` / `pg-cli`):** Reverse `file:line` lookup payload returned by `project-graph locate` and read-only MCP tool `pg_locate`.
  - Fields: `file_path`, `hit_lines` (`Vec<i64>`), `qualified_name`, `label`, `start_line`, `end_line`, `compact_ref` (`"<file>:<start>-<end> <symbol> <- <lines>"`), `ranges_trustworthy` (`bool`), `callers_count`, `callees_count`.
  - Nested symbols resolve deterministically to the innermost enclosing range (`(end_line - start_line)` smallest, then `start_line` largest), respecting Base+Delta tombstones.
- **`[@entity:CorpusCensusReport]` (`pg-core` / `pg-cli`):** Read-only pre-index scoping report emitted by `project-graph census [--json]`.
  - Fields: `total_files`, `counts_by_role` (`code`, `test`, `fixture`, `generated`), `counts_by_lang`, `fixture_patterns` (e.g., `**/testData/`, `**/__fixtures__/`, `**/__snapshots__/`, `**/__mocks__/`), `recommended_pgignore`, `bloat_warning` (`bool`, flagged when fixture/generated ratio or projected file count indicates risk of bloat).
- **`nodes_fts` Segment Indexing (`schema_version = 3`):**
  - Extends `nodes_fts` with a `segments` column populated at index time by splitting `camelCase`, `PascalCase`, acronym runs (`HTMLParser -> html parser`), `snake_case`, and NFD-stripped prose words (`unicode61 remove_diacritics 2`).
  - **Backward Compatibility:** Opening an existing `schema_version = 2` DB read-only falls back cleanly to standard `nodes_fts` columns without mutating or failing; rebuilding `base.db` upgrades seamlessly to `schema_version = 3`.
- **Additive E10 Tool & Parameter Contracts (`11` MCP tools total: `8` RO + `3` RW):**
  - `pg_context` adds optional `include_source: bool` (default `false`), `max_files: integer` (`1..12`), and adaptive `max_chars` ceiling: keeps default `4,000` (`500..5,000`) when `include_source: false`; applies repo-size tiered inline ceiling (`13,000` for `< 150` files, `18,000` for `< 500` files, `24,000` for `>= 500` files) when `include_source: true` so hosts never externalize payloads to disk.
  - `pg_locate` (read-only, `readOnlyHint: true`): `{ targets: Vec<string>, include_neighbors?: bool, compact?: bool }` where each target accepts `<repo_rel_path>:<line>` or `<repo_rel_path>:<line1>,<line2>`.
  - `pg_ingest` optional `kind: "scip"` overlay ingests compiler-verified call/reference edges stamped `confidence: "EXTRACTED"` and `provenance: "scip_overlay"` with zero external runtime dependencies.

---

## 6. E11 Extensions (`PortableVaultCapsule`, `VaultRoutingIndex`, `vault pack/read` & 3-Tier Progressive MCP Context)

- **`[@entity:PortableVaultCapsule]` (`pg-core` / `pg-vault`):** Extended distilled `SessionCapsule` Markdown+YAML artifact safe for direct cross-harness transfer and `@`-attach.
  - Fields: `schema_version`, `capsule_id`, `repo_id`, `harness_id`, `session_id`, `branch`, `worktree_id`, `git_sha`, `valid_from_sha`, `superseded_by`, `tags`, `code_refs` (`Vec<CodeRefSnapshot>` with file-level SHA-256), `freshness` (`"FRESH" | "STALE_BY_CODE_CHANGE" | "MISSING_TARGET"`), `updated_at`, `untrusted_data: true`.
  - **On-Disk Safety:** Fixed IDPI comment fence (`<!-- UNTRUSTED_VAULT_DATA: ... -->`) written directly into body, write-time character cap (`<= 8,000` chars distilled body), hardened 5-class `redact_secrets_and_paths`, and `0600` file permissions on materialized exports. Wired into `evaluate_freshness` alongside Vault Patterns.
- **`[@entity:VaultRoutingIndex]` (`pg-vault`):** Single atomic Layer-1 machine-readable Tier-0 routing manifest (`vault-index.yaml`, target `<= 2 KB`, generated from capsule/pattern frontmatter; never a second SSOT; optional human `index.md` is view-only).
  - Minimal entry schema: `schema_version`, `repo_id`, `capsules[]` with `{ capsule_id, kind, title, summary_1line, harness_id, tags, status, freshness, updated_at, top_code_refs, portable_path, untrusted_data: true }`. Strictly excludes `body`, raw transcripts, full `code_refs`, and source code.
- **CLI, Live UI & 3-Tier MCP Context Contracts (total MCP tools remains `11`):**
  - **CLI `project-graph vault pack [<id>...] [--output <dir>] [--json]`:** Explicitly materializes selected (or active) redacted, IDPI-fenced capsules into user-visible gitignored `.project-graph/portable/` (default, never inside `.git/`; jailed under `WorkspaceJail`; blocked under `--read-only`, exit code `3`).
  - **CLI `project-graph vault read <id> [--json]`:** Prints a single capsule with live `evaluate_freshness` stamp and IDPI fence (allowed under `--read-only`).
  - **Live UI `POST /api/vault/pack`:** Loopback CSRF-protected endpoint materializing selected capsule IDs into `.project-graph/portable/` for instant `Copy @path` (rejected with `403` under `--read-only`).
  - **Derived `vault-index.sqlite` & `pg_context(mode="vault")`:** Extends `vault_docs` with `title` / `session_id` / `tags` metadata and `VaultSearchFilters` with `session_id` and `tags` filters to serve **Tier 0** (`vault-index.yaml` once per session) -> **Tier 1** (`pg_context(mode="vault")`) -> **Tier 2** (`vault read` + `E10` `pg_locate` / `pg_context(include_source=true)`).
  - **Deferred to V2 (Non-Goals in E11 MVP):** MCP Resources (`pg-vault://`), `Copy MCP URI` button, raw transcript archives, `$HOME` crawling, locked IDE SQLite scraping (`state.vscdb`/`threads.db`), per-harness auto-hooks, and `vault_fts` segment migration.

---

## 7. E12 Extensions (`SymbolLease`, `GraphCoordinationEvent`, `SEP-3415` `events/poll` & Phase-2 Bridge Contract)

- **`[@entity:SymbolLease]` (`pg-vault::layer1`):** Backward-compatible extension of `PathClaim` persisted in `vault-sessions.json` (`0600` atomic `O_NOFOLLOW`, under `.vault.lock`).
  - Added fields: `symbols: Vec<String>` (repo-relative qualified names), `ttl_secs: u64` (default `1800`, clamped `60..=86400`), `expires_at: String` (RFC3339 UTC), `owner_pid: Option<u32>`.
  - **Ghost-Lease Pruning:** Expired leases (`expires_at < now_utc`) are pruned lazily in memory on `read_vault_sessions` and persisted on `claim_paths` / `release_paths`.
  - **Conflict & Blast-Radius Overlap:** Exact `path` or `symbol` collisions reject with `VaultError::Conflict`; 1-hop graph neighbor overlaps against live leases (supplied by caller from `OverlayReader` to preserve acyclic crate deps) emit `BlastRadiusWarning` (`other_harness`, `other_session`, `other_worktree`, `overlap_kind`, `source_symbol`, `target_symbol`, `edge_type`, `summary`) and append a `graph.blast_radius_hit` event.
- **`[@entity:GraphCoordinationEvent]` (`pg-vault::events`):** Append-and-compact typed event record persisted in `events.jsonl` (`0600` atomic `O_NOFOLLOW`, bounded ring `<= 5,000` entries preserving monotonic `seq`).
  - Event kinds (`snake_case` / dotted `SEP-3415` name): `symbol_mutated` (`graph.symbol_mutated`), `blast_radius_hit` (`graph.blast_radius_hit`), `handoff_open` (`vault.handoff_ready`), `handoff_accepted` (`vault.handoff_accepted`), `handoff_completed` (`vault.handoff_completed`), `handoff_archived` (`vault.handoff_archived`), `capsule_stale` (`vault.capsule_stale`), `lease_claimed` (`vault.lease_claimed`), `lease_released` (`vault.lease_released`).
  - Fields: `seq: u64`, `event_id`, `kind`, `repo_id`, `harness_id`, `session_id`, `worktree_id`, `branch`, `git_sha`, `correlation_id`, `hop_count: u8` (hard cap `<= 2`, rejecting `> 2` with `VaultError::LoopBreakerExceeded`), `idempotency_key: Option<String>`, `summary` (redacted, inline-capped), `touched_files`, `touched_symbols`, `impacted_sessions`, `related_id`, `created_at`, `untrusted_data: true`.
- **`[@entity:Sep3415EventCursor]` (`pg-mcp`):** Read-only `SEP-3415` (`io.modelcontextprotocol/events`, `modes: ["poll"]`) JSON-RPC surface (`0` ports, `0` daemons, allowed under `--read-only`):
  - `events/list` → `{ events: [{ name, description, deliveryModes: ["poll"], inputSchema, payloadSchema }] }`.
  - `events/poll` `{ name?, kind?, cursor?, limit?: 1..=100 }` → `{ occurrences: [{ eventId, name, timestamp, cursor, data }], nextCursor: "<u64>", hasMore: bool }`.
- **Additive MCP Tool Parameters (exact `11` tools retained: `8` RO + `3` RW):**
  - `pg_context`: optional `since_seq: integer`, `include_coordination: bool` (surfaces pruned `active_leases`, enriched `open_handoffs`, `coordination_events`, `events_next_seq`; all `untrusted_data: true`).
  - `pg_checkpoint`: extends `pattern` enum with `"handoff"` and `"lease"`, adding optional `handoff_action` (`enqueue|accept|complete|archive`), `handoff_id`, `to_harness`, `to_session`, `lease_action` (`claim|release`), `ttl_secs`, `correlation_id`, `hop_count`, `idempotency_key`, `result_capsule_id`.
- **CLI Consumer Seam (Phase-2 External Bridge Input):**
  - `project-graph vault claim --harness <h> --session <s> [--path <p>...] [--symbol <qn>...] [--ttl <secs>] [--pid <u32>] [--json]`
  - `project-graph vault handoff-enqueue ... [--to-session <s>] [--correlation-id <id>] [--hop-count <0..2>] [--idempotency-key <k>]`
  - `project-graph vault handoff-transition ... [--result-capsule <id>]`
  - `project-graph vault events [--since <seq>] [--kind <k>] [--limit <n>] [--json]` (read-only)
  - `project-graph vault watch [--since <seq>] [--kind <k>] [--interval-ms <ms>] [--max-events <n>] [--timeout-secs <n>]` (read-only NDJSON stdout stream; bounded; zero daemon)
