---
id: E07-S02
epic: E07
title: "Pure-Rust Deterministic Leiden Community Detection & God Node Scorer"
status: completed
fr_refs: ["FR-13"]
wcs: 3
target_files:
  - crates/pg-worktree/src/analytics.rs
  - crates/pg-worktree/src/lib.rs
  - crates/pg-worktree/tests/analytics_invariants.rs
---
# `E07-S02` — Pure-Rust Deterministic Leiden Community Detection & God Node Scorer

## Acceptance Criteria (`Given / When / Then`)
1. **Given** an overlay graph with 2 or more densely coupled clusters and sparse cross-cluster links, **When** `analyze_graph` runs with default `LeidenConfig`, **Then** it separates clusters with modularity `Q > 0.30` and guarantees via BFS refinement that every emitted community is internally connected.
2. **Given** repeated invocations or permuted node/edge input orderings, **When** `analyze_graph` runs, **Then** community IDs (`comm-00`, `comm-01`, ...), modularity, and God Node rankings are 100% deterministic.
3. **Given** a hub symbol connected across multiple communities alongside low-degree leaf nodes, **When** God Nodes are scored, **Then** the hub ranks above leaves with `cross_community_edges`, `betweenness_proxy`, `hub_score`, and `risk_tier` (`CRITICAL | HIGH | MEDIUM`).
