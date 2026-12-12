---
id: E05-S03
epic: E05
title: "Idempotent pg_ingest (observed_calls, SARIF, annotations) & Standalone Registry Manifests"
status: completed
fr_refs: ["FR-08", "FR-10"]
wcs: 3
target_files:
  - crates/pg-mcp/src/ingest.rs
  - crates/pg-mcp/tests/mcp_invariants.rs
  - server.json
  - .claude-plugin/plugin.json
---
# `E05-S03` — Idempotent `pg_ingest` & Standalone Registry Manifests

## Acceptance Criteria (`Given / When / Then`)
1. **Given** runtime `observed_calls`, SARIF 2.1.0 `diagnostics`, or external `annotations`/`links` keyed by repo-relative QNs and paths, **When** `pg_ingest` executes one or more times with the same payload, **Then** records are stored idempotently (no duplicate diagnostics or double-counted `hit_count`), secrets/paths are redacted, and `pg_trace` overlays the ingested `observed_calls` hit counts.
2. **Given** `server.json` (2026 MCP registry schema) and `.claude-plugin/plugin.json` at the repository root, **When** validated for standalone purity, **Then** both manifests declare STDIO-only `project-graph mcp` transport with `--read-only` PEP metadata and contain zero host-framework or local workstation path references.
