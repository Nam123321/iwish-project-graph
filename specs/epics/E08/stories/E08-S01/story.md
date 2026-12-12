---
id: E08-S01
epic: E08
title: "6 Vault Patterns (decisions, lessons, runbooks, checkpoints, profiles, garden)"
status: completed
fr_refs: ["FR-14"]
wcs: 3
target_files:
  - crates/pg-vault/src/patterns.rs
  - crates/pg-vault/src/layer1.rs
  - crates/pg-vault/src/lib.rs
  - crates/pg-vault/tests/patterns_and_bridge_invariants.rs
---
# `E08-S01` — 6 Vault Patterns

## Acceptance Criteria (`Given / When / Then`)
1. **Given** any of the 6 `VaultPatternKind` variants (`Decision`, `Lesson`, `Runbook`, `Checkpoint`, `Profile`, `Garden`), **When** `publish_pattern_entry` persists it, **Then** it writes a secret/path-redacted Markdown+YAML file atomically under `.vault.lock` in `decisions/`, `lessons/`, `runbooks/`, `checkpoints/<harness_id>/`, `profiles/`, or `garden/` while rejecting path-escape or symlink targets.
2. **Given** published entries across all 6 pattern directories, **When** `sync_vault_index` and `search_vault` execute, **Then** every pattern entry is indexed in `vault_docs` + `vault_fts` + `vault_links` with accurate `kind` and remains searchable via Layer-1 fallback even if SQLite is deleted.
