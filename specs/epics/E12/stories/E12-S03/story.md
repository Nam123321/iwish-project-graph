---
id: E12-S03
epic: E12
title: "Pull-Only Coordination in pg_context/pg_checkpoint & SEP-3415 events/list + events/poll"
status: completed
fr_refs: ["FR-24"]
wcs: 3
target_files:
  - crates/pg-mcp/src/catalog.rs
  - crates/pg-mcp/src/instructions.rs
  - crates/pg-mcp/src/lib.rs
  - crates/pg-mcp/src/tools.rs
  - crates/pg-mcp/tests/mcp_invariants.rs
  - server.json
  - .claude-plugin/plugin.json
  - .antigravity-plugin/plugin.json
---
# `E12-S03` — Pull-Only Coordination in `pg_context`/`pg_checkpoint` & `SEP-3415` `events/list` + `events/poll`

## 1. Context & Contract Delta
Exposes Phase-1 graph-grounded coordination through the existing `11`-tool MCP surface (zero new tools, zero daemons, zero TCP/HTTP ports) plus read-only `SEP-3415` (`io.modelcontextprotocol/events`, `modes: ["poll"]`) JSON-RPC methods `events/list` and `events/poll`. Syncs `toolCatalogSha256` identically across all 3 plugin manifests.

## 2. Acceptance Criteria (`Given / When / Then`)
1. **Given** an MCP `initialize` request, **When** negotiated, **Then** `capabilities.extensions["io.modelcontextprotocol/events"]` reports `{ "modes": ["poll"] }`, total tools equals exact `11`, and `instructions` stays `<= 1,500` chars.
2. **Given** `--read-only` mode, **When** calling `events/list`, `events/poll`, or `pg_context(since_seq=0, include_coordination=true)`, **Then** calls succeed read-only with `untrusted_data: true` and valid `nextCursor`/`events_next_seq`; calling `pg_checkpoint(pattern="lease"|"handoff")` fails with `-32003`.
3. **Given** a writable MCP session, **When** calling `pg_checkpoint(pattern="lease", lease_action="claim", touched_symbols=[...])` or `pattern="handoff"`, **Then** 1-hop `blast_radius_warnings` are computed against live leases, `hop_count > 2` fails cleanly, and matching events appear in subsequent `events/poll` calls.
4. **Given** all 3 plugin manifests (`server.json`, `.claude-plugin/plugin.json`, `.antigravity-plugin/plugin.json`), **When** checked by `mcp_invariants`, **Then** `toolCatalogSha256` matches `catalog_sha256()` byte-for-byte.
