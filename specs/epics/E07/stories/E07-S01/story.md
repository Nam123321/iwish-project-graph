---
id: E07-S01
epic: E07
title: "EXTRACTED | INFERRED Edge Confidence Classifier & Pass-2 Stamping"
status: completed
fr_refs: ["FR-13"]
wcs: 2
target_files:
  - crates/pg-store/src/confidence.rs
  - crates/pg-store/src/lib.rs
  - crates/pg-extract/src/resolver.rs
  - crates/pg-extract/src/semantic.rs
  - crates/pg-cli/src/export.rs
  - crates/pg-cli/src/router.rs
  - crates/pg-mcp/src/tools.rs
---
# `E07-S01` — `EXTRACTED | INFERRED` Edge Confidence Classifier & Pass-2 Stamping

## Acceptance Criteria (`Given / When / Then`)
1. **Given** any edge `(edge_type, provenance, props_json)`, **When** `classify_edge_confidence` executes, **Then** explicit `"confidence"` overrides (`EXTRACTED` / `INFERRED`) are honored and otherwise AST/import/containment/supersedes/observed edges resolve to `EXTRACTED` while `SEMANTICALLY_RELATED`, `HTTP_CALLS`, `READS_TABLE`/`WRITES`, `MENTIONS`, and heuristic/name-fallback `CALLS` resolve to `INFERRED`.
2. **Given** Pass-2 extraction and semantic vector scoring, **When** edges are persisted into SQLite, **Then** every edge carries `"confidence"` and `"confidence_score"` in `props_json` without breaking `local_name_gen` deduplication.
3. **Given** `IrEdge`, `pg_callers`, `pg_trace`, and CLI `callers`/`trace` JSON output, **When** edges are queried or exported, **Then** each edge surfaces `"confidence": "EXTRACTED" | "INFERRED"` deterministically.
