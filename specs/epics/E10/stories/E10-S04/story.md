---
id: E10-S04
epic: E10
title: "Actionable MCP Instructions, Antigravity Plugin Parity & Optional SCIP Overlay"
status: completed
fr_refs: ["FR-18"]
wcs: 3
target_files:
  - crates/pg-mcp/src/lib.rs
  - crates/pg-mcp/src/ingest.rs
  - crates/pg-mcp/src/catalog.rs
  - crates/pg-cli/src/router.rs
  - .antigravity-plugin/plugin.json
  - skills/graph-vault-ui/SKILL.md
  - crates/pg-mcp/tests/mcp_invariants.rs
---
# `E10-S04` — Actionable MCP `instructions`, `.antigravity-plugin/plugin.json` Parity & Optional SCIP Overlay

## 1. Context & Contract Delta
Completes zero-friction agent adoption and optional compiler-verified accuracy without adding runtime dependencies: upgrades MCP `initialize.instructions`, aligns multi-harness plugin packaging with `.antigravity-plugin/plugin.json`, and supports optional `ingest scip` / `pg_ingest(kind: "scip")` edges stamped `EXTRACTED`.

## 2. Acceptance Criteria (`Given / When / Then`)
1. **Given** an MCP `initialize` request on an indexed repo, **When** the server responds, **Then** `result.instructions` provides concise (`<= 1,500` chars) read-equivalence guidance covering `pg_context(include_source: true)`, `pg_locate`, treating unflagged returned source as already read, and reading only files flagged `drifted` / `ranges_trustworthy: false`.
2. **Given** `.antigravity-plugin/plugin.json`, `.claude-plugin/plugin.json`, and `server.json`, **When** validated by `manifests_exist_and_satisfy_standalone_purity`, **Then** all manifests share consistent version, `toolCatalogSha256`, clean-room wording, and zero workstation paths or forbidden internal names.
3. **Given** a bounded SCIP JSON edge-overlay payload ingested via `project-graph ingest scip <file>` or `pg_ingest({ kind: "scip", ... })`, **When** ingested inside a writable session, **Then** matching edges are stored idempotently with `confidence: "EXTRACTED"` and `provenance: "scip_overlay"`, survive subsequent `index --base` rebuilds via `carry_forward_ingest_state`, and are rejected fail-closed under `--read-only`.
4. **Given** zero SCIP tooling installed on the host machine, **When** building, testing, or running `project-graph`, **Then** the binary operates with `0` errors and `0` added runtime dependencies.
