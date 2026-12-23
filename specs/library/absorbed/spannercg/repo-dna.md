---
id: "lib:dna-spannercg"
kind: "absorbed_dna"
title: "SpannerCG Clean-Room Code Graph Architecture Patterns"
status: "ACTIVE"
tags: ["library", "absorbed", "code-graph", "mcp", "context-budget", "corpus-hygiene"]
applies_when: "Designing retrieval-augmented code exploration, verbatim line-numbered MCP responses, pre-index corpus scoping, identifier-segment FTS indexing, or multi-harness plugin manifests"
source_uri: "https://github.com/cloudspannerecosystem/spannercg"
source_hash: "git:0be8aa41"
evaluated_at: "2026-12-22"
ttl_days: 180
license: "MIT"
track: "REFERENCE_ONLY (with clean-room pattern grafts)"
---
# Absorbed Knowledge DNA: `cloudspannerecosystem/spannercg` (`[@lib:dna-spannercg]`)

> **Pinned Snapshot:** `0be8aa41` (`v0.1.19`, MIT, pushed `2026-12-22T01:33:42Z`, `1,447` stars) · **Mode:** Clean-room architectural dissection only (zero verbatim upstream code, zero runtime adoption).

## 1. Classification & Scope Verdict
- **Upstream Runtime Stack:** TypeScript / Node.js `>= 22.16`, bundled `web-tree-sitter` WASM grammars (`40MB+`), optional SCIP indexers, Google Cloud Spanner or local Spanner Omni Docker (`4 vCPU / 16 GB RAM`), plus local SQLite store.
- **Deterministic Track Verdict:** `MODE_A_ENGINE_CANDIDATE` -> **`REFERENCE_ONLY`** for runtime/storage adoption; extract **6 clean-room architectural patterns** tailored for our single-binary headless Rust architecture (`iwish-project-graph`).
- **Why NOT adopt upstream runtime:**
  1. Cloud Spanner introduces external billing, IAM/WIF credentials, and remote data egress incompatible with zero-server local-first operation.
  2. Local Spanner Omni container requires `4 vCPU / 16 GB RAM` + Docker daemon overhead, defeating sub-`15ms` lock-free SQLite reads on developer laptops.
  3. Node.js `>= 22.16` plus dozens of multi-MB WASM grammars (`tree-sitter-cobol.wasm` alone is `16.3 MB`) bloats install footprint vs a single compiled Rust binary.
  4. Returning line-sliced code without strict freshness gating (`rangesTrustworthy`) risks misleading agents when local disk files drift from indexed line ranges.

## 2. 4-Pillar Agent Usage Flow & Runtime Mechanics Dissection
1. **Pre-Index Corpus Hygiene (`src/census/census.ts`, `src/extraction/generated-detection.ts`):**
   - Read-only `census` pass classifies every file into `code | test | fixture | generated` before indexing (`testData/`, `__fixtures__/`, `__snapshots__/`, `__mocks__/`, `fixtures/`, `*.pb.*`, `*.generated.*`, `*.min.js`).
   - Prevents fixture forests from inflating graph size and poisoning symbol resolution; generated-file detection **down-ranks** generated stubs behind real implementations during disambiguation instead of hiding them blindly.
2. **Read-Equivalent Compound Exploration (`src/mcp/tools.ts`, `src/mcp/source-provider.ts`):**
   - Default MCP surface leads with a single compound exploration entrypoint returning **(a) verbatim line-numbered source (`<num>\t<code>`)**, **(b) call/flow paths between endpoints**, **(c) blast-radius dependents**, and **(d) honest per-file freshness** (`fresh | drifted | as-built` + `rangesTrustworthy` flag controlling whether indexed line ranges may slice disk content safely).
   - Eliminates the second `read_file` round-trip and stops agents from falling back to windowed line reads after `rg`/`grep`.
3. **Identifier-Segment Indexing, Corroboration Ranking & Adaptive Inline Budget (`src/search/identifier-segments.ts`, `src/mcp/tools.ts`, `__tests__/explore-corroboration-ranking.test.ts`, `__tests__/explore-output-budget.test.ts`):**
   - Materializes lowercase word segments split across `camelCase` / `PascalCase` / acronyms (`HTMLParser` -> `html`, `parser`) and NFD-normalized prose words so natural-language/cross-lingual queries hit code symbols that raw FTS5 `unicode61` leaves glued together.
   - Adds a **multi-term corroboration guard** so dense UI/mesh clusters do not bury a smaller backend/entry file matched by `>= 2` distinct query terms.
   - Scales output caps monotonically by repo size (`13K` -> `18K` -> `24K` chars) while enforcing a strict **inline ceiling (`~24K` chars)** so host harnesses do not externalize the MCP payload to a temp file that costs an extra read + cache-write.
4. **Zero-Friction Server Instructions & Multi-Harness Packaging (`src/mcp/server-instructions.ts`, `plugin/.antigravity-plugin/plugin.json`, `plugin/rules/AGENTS.md`, `plugin/skills/*/SKILL.md`):**
   - Concise MCP `initialize.instructions` playbook ("treat returned source as already read; trust unflagged files; read only flagged stale files; do not re-verify with grep").
   - Canonical `.antigravity-plugin/plugin.json`, `.claude-plugin/plugin.json`, `.codex-plugin/plugin.json` manifests alongside thin `SKILL.md` and `AGENTS.md` rules.

## 3. 5-Column Gap Matrix (`spannercg` vs `iwish-project-graph`)

| Dimension | Upstream Pattern | Current `iwish-project-graph` State | Risk / Gap | Clean-Room Decision |
| :--- | :--- | :--- | :--- | :--- |
| **Verbatim Line-Numbered Evidence** | Compound explore returns `<n>\t<code>` + freshness + `rangesTrustworthy` | `pg_context` returns `qualified_name`, `label`, `file_path`, `start_line` (no `end_line`, no code body); `pg_search` returns `start_line`/`end_line` only | Agents must issue extra `read_file` calls guessing line windows -> context bloat across turns | **ADOPT PATTERN (`P0`)** in `pg-mcp` + `pg-cli` (`context-pack` / `pg_context` / opt-in `include_source`) |
| **Exact `file:line` Enclosing Symbol Lookup** | Line-number citations map directly back to symbol bounds | No CLI/MCP command to resolve `file:line` -> enclosing `qualified_name`, `start_line..end_line`, callers | Cannot replace or enrich `rg`/`grep` hits or stack traces in `<10ms` | **ADOPT PATTERN (`P0`)** (`locate <file:line>` / `pg_locate`) |
| **Tokenization & Ranking (`camelCase` + Corroboration)** | `name_segment_vocab` + generated down-ranking + multi-term corroboration | `nodes_fts` uses `unicode61 remove_diacritics 2` only (`crates/pg-store/src/schema.rs:94-97`); no generated down-ranking | Natural-language or partial-term queries miss `PascalCase`/`camelCase` symbols; generated stubs crowd top hits | **ADOPT PATTERN (`P1`)** in `pg-store` + `pg-extract` (add `segments` column in `nodes_fts` + down-rank generated/fixture paths) |
| **Pre-Index Corpus Scoping (`census`)** | Read-only `code/test/fixture/generated` classifier before indexing | `crates/pg-core/src/walker.rs` skips internal dirs + `.gitignore`/`.pgignore` + sensitive/oversized catalogs, no fixture/generated classification | Fixture forests and generated code inflate node count and timeout risk on large monorepos | **ADOPT PATTERN (`P1`)** (`project-graph census --json` + non-destructive ranking/exclude suggestions) |
| **Adaptive Inline Output Budget & MCP Playbook** | Tiered `13K..24K` cap + actionable `initialize.instructions` | Fixed `max_chars` (`500..5000`, default `4000`) in `pg_context`; 1-line `initialize.instructions` (`crates/pg-mcp/src/lib.rs:161`) | Hard `4-5K` cap cannot fit verbatim source windows; 1-line instruction gives agents no read-equivalence guidance | **ADOPT PATTERN (`P1`)** (adaptive budget tiers with `<= 24K` inline cap for source mode + crisp instructions) |
| **Distributed Storage / Docker Omni / WASM / SCIP** | Cloud Spanner + Docker Omni `16 GB` RAM + `40MB+` WASMs + optional SCIP | Single Rust binary, SQLite WAL/DELETE immutable Base+Delta overlays, Tree-sitter native | Extreme infra bloat & credential/billing surface for Spanner/Omni | **REFERENCE_ONLY** (`SCIP` overlay ingest kept as optional future `P2` track via `pg_ingest`) |

## 4. Mandatory Value Gate for Clean-Room Upgrades (`iwish-project-graph`)

| Proposed Upgrade (Clean-Room) | `pain_addressed` | `iwish_gap_closed` | `expected_measurable_outcome` |
| :--- | :--- | :--- | :--- |
| **P0-A: Verbatim Line-Numbered Source + `rangesTrustworthy` in `pg_context` / `context-pack`** | Agents re-read entire 100+ line windows after graph lookup, causing cumulative context bloat | `pg_context` omits `end_line` and source slices; `crates/pg-mcp/src/tools.rs:1412-1419` | Cut redundant follow-up `read_file` calls by eliminating blind window reads; `0` stale-range mis-slices via SHA/mtime drift guard |
| **P0-B: `locate` (`file:line` -> enclosing symbol + range + 1-hop summary)** | `rg`/`grep` hits and test tracebacks lack enclosing function bounds | No reverse `file:line` index query exposed in CLI/MCP (`crates/pg-store/src/schema.rs:29`) | Sub-`5ms` symbol-bound lookup serving external enrichers/hooks with zero duplicate AST parsing |
| **P1-A: Identifier-Segment Indexing + Generated-File Down-Ranking** | FTS5 misses `camelCase`/`PascalCase` subwords; generated stubs crowd real implementations | `nodes_fts` relies on `unicode61` without subword segmentation (`crates/pg-store/src/schema.rs:94-97`) | Higher top-5 recall on natural-language & cross-lingual symbol queries without adding external embeddings |
| **P1-B: Pre-Index `census` (`code \| test \| fixture \| generated`)** | Large monorepos silently index fixture forests & codegen trees, bloating DB & index latency | `crates/pg-core/src/walker.rs` lacks `fixture`/`generated` role classification | Explicit pre-index corpus summary + safe `.pgignore` recommendations before full index |
| **P1-C: Adaptive Inline Output Budget & Actionable MCP `instructions`** | Too-small `4-5K` cap strips evidence; too-large `>25K` payload gets externalized to disk | Fixed `max_chars` cap + generic 1-line `instructions` (`crates/pg-mcp/src/lib.rs:161`) | Single-call answers fit inline without host file externalization and clearly instruct read-equivalence + drift rules |
| **P2 (Optional): Compiler-Verified SCIP Edge Overlay + Official Plugin Manifest Sync** | Heuristic Tree-sitter edges miss complex DI / overload / dynamic dispatch in huge repos | No optional `pg_ingest` SCIP overlay codec; manifest check against latest Antigravity schema | Optional higher-precision `EXTRACTED` call edges when users already run SCIP in CI, keeping core binary zero-dependency |
