---
id: E07-S03
epic: E07
title: "CLI (communities, god-nodes), MCP (pg_analyze) & IR v1.1 Enrichment"
status: completed
fr_refs: ["FR-13"]
wcs: 2
target_files:
  - crates/pg-cli/src/router.rs
  - crates/pg-cli/src/export.rs
  - crates/pg-mcp/src/catalog.rs
  - crates/pg-mcp/src/tools.rs
  - crates/pg-cli/tests/cli_invariants.rs
  - crates/pg-mcp/tests/mcp_invariants.rs
---
# `E07-S03` — CLI (`communities`, `god-nodes`), MCP (`pg_analyze`) & IR v1.1 Enrichment

## Acceptance Criteria (`Given / When / Then`)
1. **Given** an indexed repo (even with `--read-only` PEP), **When** `project-graph communities` or `project-graph god-nodes` runs, **Then** both succeed read-only and emit structured community/God Node reports.
2. **Given** an MCP `tools/call` for `pg_analyze` (`mode: "communities" | "god_nodes" | "full"`), **When** executed against an indexed repo, **Then** `readOnlyHint: true` is declared, response stays `<= 5,000` chars, and communities/God Nodes/edge confidence counts are returned.
3. **Given** `export --format json`, **When** `CanonicalGraphIr` is serialized, **Then** `IrNode` carries `community_id`, `is_god_node`, `degree`, `IrEdge` carries `confidence`, and root IR includes `communities` and `god_nodes`.
