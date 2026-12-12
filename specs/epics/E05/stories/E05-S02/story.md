---
id: E05-S02
epic: E05
title: "pg-mcp 10-Tool 2026 STDIO Server, --read-only PEP & Parent-Exit Watchdog"
status: completed
fr_refs: ["FR-09", "FR-10"]
wcs: 5
target_files:
  - crates/pg-mcp/Cargo.toml
  - crates/pg-mcp/src/lib.rs
  - crates/pg-mcp/src/protocol.rs
  - crates/pg-mcp/src/catalog.rs
  - crates/pg-mcp/src/safety.rs
  - crates/pg-mcp/src/tools.rs
  - crates/pg-mcp/src/watchdog.rs
  - crates/pg-mcp/tests/mcp_invariants.rs
---
# `E05-S02` — `pg-mcp` 10-Tool 2026 STDIO Server, `--read-only` PEP & Parent-Exit Watchdog

## Acceptance Criteria (`Given / When / Then`)
1. **Given** an MCP client over STDIO (newline-delimited JSON-RPC 2.0 or `Content-Length` framing), **When** `initialize`, `notifications/initialized`, `ping`, and `tools/list` execute, **Then** the server responds cleanly with zero stray stdout logs and exposes the exact `10`-tool catalog (`<= 12` cap) carrying 2025-2026 `readOnlyHint`, `destructiveHint`, `idempotentHint`, and `openWorldHint` annotations.
2. **Given** `McpServerConfig { read_only: true, .. }`, **When** `tools/list` or `tools/call` executes for `pg_index`, `pg_vault_publish`, or `pg_ingest`, **Then** `tools/list` omits mutating tools and `tools/call` returns JSON-RPC `-32003` (`READ_ONLY_SESSION_FORBIDDEN`) without touching DB or vault files.
3. **Given** tool responses containing secrets, local user paths, or oversized payloads, **When** any tool returns or `pg_vault_search` surfaces vault hits, **Then** `pg_core::redact_secrets_and_paths` scrubs secrets/paths, payload length stays strictly `<= 5,000` chars, `pg_vault_search` wraps hits with `ProvenanceEnvelope` (`source_tier: "vault_note"`), and delta indexing validates paths via `WorkspaceJail` into `delta.db` without overwriting `base.db`.
4. **Given** `run_stdio_server` with `watchdog_interval_ms` (default `500 ms`), **When** stdin hits EOF or parent PID changes (`getppid() == 1` on Unix), **Then** the server exits cleanly without leaving orphan processes or WAL locks.
