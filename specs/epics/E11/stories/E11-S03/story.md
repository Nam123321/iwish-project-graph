---
id: E11-S03
epic: E11
title: "CLI vault pack / vault read (.project-graph/portable/) & Filtered pg_context(mode=vault)"
status: completed
fr_refs: ["FR-20"]
wcs: 3
target_files:
  - crates/pg-vault/src/index.rs
  - crates/pg-mcp/src/catalog.rs
  - crates/pg-mcp/src/tools.rs
  - crates/pg-cli/src/router.rs
  - crates/pg-cli/tests/cli_invariants.rs
  - crates/pg-mcp/tests/mcp_invariants.rs
  - server.json
  - .claude-plugin/plugin.json
  - .antigravity-plugin/plugin.json
---
# `E11-S03` — CLI `vault pack` / `vault read` (`.project-graph/portable/`) & Filtered `pg_context(mode="vault")`

## 1. Context & Contract Delta
Implements explicit materialization of distilled portable capsules into a user-visible gitignored folder (`.project-graph/portable/`, never inside `.git/`) and extends `vault-index.sqlite` + `pg_context(mode="vault")` with `session_id` and `tags` filtering for 3-tier progressive context loading (`vault-index.yaml` -> `pg_context(mode="vault")` -> `vault read` + `E10` `SourceSlice`), keeping the MCP catalog at `11` tools.

## 2. Acceptance Criteria (`Given / When / Then`)
1. **Given** active capsules/patterns in `vault_root`, **When** `project-graph vault pack [<id>...] [--output <dir>] [--json]` runs, **Then** it writes hardened-redacted, IDPI-fenced Markdown files (`0600`) to `.project-graph/portable/` (or `--output` jailed under `WorkspaceJail`, never inside `.git/`), updates `portable_path` in `vault-index.yaml`, and fails closed with exit code `3` under `--read-only` or exit code `4` on path escape.
2. **Given** a capsule ID, **When** `project-graph vault read <id> [--json]` runs (including under `--read-only`), **Then** it outputs the distilled capsule with live `evaluate_freshness` status (`FRESH | STALE_BY_CODE_CHANGE | MISSING_TARGET`) and IDPI fence.
3. **Given** entries indexed in `vault-index.sqlite`, **When** `pg_context` is called with `mode: "vault"` and optional `session_id` or `tags` filters, **Then** `vault_hits` returns only matching non-superseded entries with `title`, `summary`, `freshness`, `portable_path`, and `provenance` (keeping total MCP tools at `11` and syncing `toolCatalogSha256` across manifests if `pg_context` input schema changes).
4. **Given** `vault-index.sqlite` is deleted, **When** `pg_context(mode="vault")` or `vault read` executes, **Then** Layer-1 plain-file fallback still honors `session_id`/`tags` filters without error.
