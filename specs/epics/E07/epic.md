---
id: E07
title: "Leiden Community Detection, God Nodes & EXTRACTED | INFERRED Edge Confidence"
status: completed
readme:
  status: USER_CONFIRMED
  role_summary: "Pure-Rust deterministic Leiden clustering, cross-community God Node detection, and EXTRACTED | INFERRED edge confidence across CLI, MCP (pg_analyze), and IR v1.1."
wave: 4
depends_on: ["E06"]
fr_refs: ["FR-13"]
wcs: 7
crates: ["pg-store", "pg-extract", "pg-worktree", "pg-mcp", "pg-cli"]
---
# `[@epic:E07]` — Leiden Community Detection, God Nodes & `EXTRACTED | INFERRED` Edge Confidence

## 0. Epic README
Adds deterministic architectural clustering (Leiden 3-phase modularity + BFS internal-connectivity refinement), cross-community God Node hub scoring, and explicit `EXTRACTED | INFERRED` edge confidence labels without any external graph crate dependencies.

## 1. Scope & Disjoint Ownership
- `pg-store`: `EdgeConfidence` (`EXTRACTED | INFERRED`) + deterministic `classify_edge_confidence`.
- `pg-extract`: Stamp `"confidence"` and `"confidence_score"` into Pass-2 resolved edges and semantic edges.
- `pg-worktree`: `analytics.rs` pure-Rust deterministic Leiden community detection + God Node hub scorer over Base+Delta overlay.
- `pg-mcp` & `pg-cli`: Add `pg_analyze`, CLI `communities` and `god-nodes`, and enrich `IrNode`, `IrEdge`, and `CanonicalGraphIr`.

## 2. Candidate Stories (`3`)
1. `E07-S01`: `EXTRACTED | INFERRED` edge confidence classifier & Pass-2 provenance stamping.
2. `E07-S02`: Pure-Rust deterministic Leiden community detection + God Node hub scorer.
3. `E07-S03`: CLI (`communities`, `god-nodes`), MCP (`pg_analyze`), IR v1.1 enrichment & invariants.

<!-- BEGIN AUTO-UPSERT:EPIC-README-STORIES -->
### Synchronized Story Table (`iwish sync`)
| Story ID | Story Title | What This Story Solves for the Epic & Project | Status | Workbench Deep-Link |
| :--- | :--- | :--- | :--- | :--- |
| `E07-S01` | [EXTRACTED | INFERRED Edge Confidence Classifier & Pass-2 Stamping](stories/E07-S01/story.md) | 1. **Given** any edge `(edge_type, provenance, props_json)`, **When** `classify_edge_confidence` executes, **Then** explicit `"confidence"` overrides (`EXTRACTED` / `INFERRED`) are honored and otherwi | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E07-S01` |
| `E07-S02` | [Pure-Rust Deterministic Leiden Community Detection & God Node Scorer](stories/E07-S02/story.md) | 1. **Given** an overlay graph with 2 or more densely coupled clusters and sparse cross-cluster links, **When** `analyze_graph` runs with default `LeidenConfig`, **Then** it separates clusters with mod | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E07-S02` |
| `E07-S03` | [CLI (communities, god-nodes), MCP (pg_analyze) & IR v1.1 Enrichment](stories/E07-S03/story.md) | 1. **Given** an indexed repo (even with `--read-only` PEP), **When** `project-graph communities` or `project-graph god-nodes` runs, **Then** both succeed read-only and emit structured community/God No | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E07-S03` |
<!-- END AUTO-UPSERT:EPIC-README-STORIES -->
