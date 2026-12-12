---
title: "2026 Headless MCP Server & Dual-Harness Plugin Specification (`iwish-project-graph`)"
status: "ACTIVE"
anchors:
  - "[@adr:MCP-SERVER-ARCH]"
---
# MCP Server & Dual-Harness Packaging Spec (`[@adr:MCP-SERVER-ARCH]`)

> **Transport:** `STDIO` Only (`0` HTTP listeners, `0` prohibited port exposure) | **Active Tools:** `10` (`<= 12` cap) | **Max Inline Payload:** `5,000` chars

---

## 1. Intent-Aggregated 10-Tool Catalog (`MCP Spec 2025-2026 Annotations`)

| Tool Name | Execution Tier | `readOnlyHint` | `destructiveHint` | `idempotentHint` | Purpose & Bounded Output Contract |
| :--- | :--- | :---: | :---: | :---: | :--- |
| `pg_search` | Tier-1 RO | `true` | `false` | `true` | FTS5 + label + file-glob search across merged `Base+Delta` nodes (returns QN, label, file:line, `in_delta`, `changedOnDisk` staleness flag; `limit <= 50`). |
| `pg_callers` | Tier-1 RO | `true` | `false` | `true` | Inbound/outbound 1-hop `CALLS`, `HTTP_CALLS`, `READS_TABLE`, `IMPORTS`, or `TESTS` neighbors with `provenance`. |
| `pg_trace` | Tier-1 RO | `true` | `false` | `true` | Bounded BFS call/data path (`max_depth <= 6`) from entry route/handler to target sink/DB table, overlaying `observed_calls` hit counts. |
| `pg_impact` | Tier-1 RO | `true` | `false` | `true` | Transitive blast radius for modified symbols or `git diff` ranges, returning impacted tests, routes, and annotation links (`fr`/`adr`/`jira`). |
| `pg_compare` | Tier-1 RO | `true` | `false` | `true` | Accurate repo-relative semantic diff between current worktree delta and sealed `base.db` (or another worktree overlay). |
| `pg_export` | Tier-1 RO | `true` | `false` | `true` | Headless scoped subgraph export in `Canonical Graph JSON IR v1`, `Mermaid`, or `DOT` (`<= 150` nodes per slice). |
| `pg_vault_search` | Tier-1 RO | `true` | `false` | `true` | FTS5 BM25 + symbol/file-linked search across `PG_VAULT_DIR` (`sessions/**`, `handoffs`, `adrs`). Wraps foreign-session excerpts with IDPI provenance fences. |
| `pg_index` | Tier-2 Write | `false` | `false` | `true` | Build sealed `base.db` (coordinator) or incremental `wt-<id>.delta.db` for active worktree (`--only-delta` default inside linked worktrees). Rejected under `--read-only`. |
| `pg_vault_publish` | Tier-2 Write | `false` | `false` | `false` | Secret-redact and publish/update a session capsule (`sessions/<harness>/<sid>.md`) or handoff link into Layer 1 files + Layer 2 `vault-index.sqlite`. Rejected under `--read-only`. |
| `pg_ingest` | Tier-2 Write | `false` | `false` | `true` | Idempotently ingest external runtime `observed_calls`, SARIF `diagnostics`, or custom host `annotations`/`links` keyed by repo-relative QNs. Rejected under `--read-only`. |

---

## 2. PEP Filtering, Rug-Pull Pinning & Dual Plugin Manifest (`server.json`)

- **`--read-only` PEP:** When started with `--read-only`, `tools/list` strips `pg_index`, `pg_vault_publish`, and `pg_ingest` cleanly and `tools/call` returns `-32003` (`READ_ONLY_SESSION_FORBIDDEN`) if invoked.
- **Registry Manifest (`server.json` + `.claude-plugin/plugin.json`):** Packages the binary command (`project-graph mcp`), tool list SHA-256 baseline, installation metadata (`cargo install` / GitHub Releases `SHA256SUMS`), and a companion portable wrapper skill/playbook ready for native harness discovery and host-framework plugin intake.
