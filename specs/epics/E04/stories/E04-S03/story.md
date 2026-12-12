---
id: E04-S03
epic: E04
title: "Graph-to-Vault Cross-Linker (vault_links) & IDPI Provenance Envelope"
status: completed
fr_refs: ["FR-07"]
wcs: 3
target_files:
  - crates/pg-vault/src/links.rs
  - crates/pg-vault/src/provenance.rs
  - crates/pg-vault/tests/vault_invariants.rs
---
# `E04-S03` — Graph-to-Vault Cross-Linker (`vault_links`) & IDPI Provenance Envelope

## Acceptance Criteria (`Given / When / Then`)
1. **Given** Layer 1 capsules/handoffs referencing `touched_files`, `touched_symbols`, `annotations`, and `branch`, **When** `link_vault_to_graph(vault_root, graph_reader)` executes, **Then** `vault_links` (`file`, `symbol`, `annotation`, `branch`) is populated and symbol/annotation references are validated and enriched against `GraphReader` (`nodes`, `annotations`) when supplied.
2. **Given** `query_vault_links(vault_root, target_ref)` or `query_vault_links_filtered` queries, **When** matching links exist in `vault-index.sqlite` (or Layer 1 fallback when SQLite is absent), **Then** matching records return deterministically and cascade-prune when Layer 1 docs are deleted and synced.
3. **Given** any Vault read or search operation (`read_session_capsule`, `read_handoff`, `search_vault`, `query_vault_links`), **When** responses are returned, **Then** every payload is wrapped in `ProvenanceEnvelope` (`untrusted_data: true`, `provenance`, `harness_id`, `session_id`, `worktree_id`, `updated_at`) with `<= 5,000`-char inline text caps.
