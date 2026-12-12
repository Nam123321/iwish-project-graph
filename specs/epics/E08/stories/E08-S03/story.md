---
id: E08-S03
epic: E08
title: "pg_context & pg_checkpoint MCP Tools, CLI & Non-Iwish Repo E2E"
status: completed
fr_refs: ["FR-14"]
wcs: 2
target_files:
  - crates/pg-mcp/src/catalog.rs
  - crates/pg-mcp/src/tools.rs
  - crates/pg-cli/src/router.rs
  - server.json
  - crates/pg-mcp/tests/mcp_invariants.rs
  - crates/pg-cli/tests/cli_invariants.rs
---
# `E08-S03` — `pg_context` & `pg_checkpoint` MCP Tools, CLI & Non-Iwish Repo E2E

## Acceptance Criteria (`Given / When / Then`)
1. **Given** a repo with ZERO `.iwish/` and ZERO `specs/` directories (only source files, `README.md`, `CLAUDE.md`, `MEMORY.md`, `.omp/*.md`), **When** `index`, `checkpoint` (`pg_checkpoint`), `vault bridge --scan`, and `context` (`pg_context`) run, **Then** all succeed cleanly, returning 4-layer context (`living_implicit_spec` + graph hits + 6 Vault Patterns + native pointers wrapped in IDPI envelopes `<= 5,000` chars) with bi-temporal `valid_from_sha`/`superseded_by`.
2. **Given** a code file referenced by a checkpoint is modified on disk, **When** `pg_context` or `context` runs again, **Then** `stale_alerts` surfaces the item as `STALE_BY_CODE_CHANGE` with exact `stale_files`.
3. **Given** `--read-only` PEP mode on CLI or streamlined `10`-tool MCP (zero legacy aliases `pg_vault_search`/`pg_vault_publish`/`pg_compare`), **When** `pg_checkpoint`, `checkpoint`, or `vault pattern` is invoked, **Then** it is rejected fail-closed while `pg_context` and `context` remain permitted (`readOnlyHint: true`).
