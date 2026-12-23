---
id: E11-S02
epic: E11
title: "Portable SessionCapsule (code_refs + Freshness + IDPI Fence) & Atomic Tier-0 vault-index.yaml"
status: completed
fr_refs: ["FR-19", "FR-20"]
wcs: 4
target_files:
  - crates/pg-vault/src/layer1.rs
  - crates/pg-vault/src/bridge.rs
  - crates/pg-vault/src/patterns.rs
  - crates/pg-vault/src/index.rs
  - crates/pg-vault/src/lib.rs
  - crates/pg-vault/tests/vault_invariants.rs
  - crates/pg-vault/tests/patterns_and_bridge_invariants.rs
---
# `E11-S02` — Portable `SessionCapsule` (`code_refs` + Freshness + IDPI Fence) & Atomic Tier-0 `vault-index.yaml`

## 1. Context & Contract Delta
Implements `[@entity:PortableVaultCapsule]` and `[@entity:VaultRoutingIndex]`: brings `SessionCapsule` up to parity with `VaultPatternEntry` for SHA-256 freshness checking, embeds an explicit IDPI fence directly on disk for `@file` safety, and generates a single atomic `<= 2 KB` Tier-0 routing manifest (`vault-index.yaml`) from Layer-1 frontmatter.

## 2. Acceptance Criteria (`Given / When / Then`)
1. **Given** a published `SessionCapsule`, **When** serialized by `format_session_capsule_md`, **Then** frontmatter includes `schema_version`, `repo_id`, `git_sha`, `valid_from_sha`, `superseded_by`, `tags`, `code_refs` (`Vec<CodeRefSnapshot>` with file-level SHA-256), and `untrusted_data: true`, and the Markdown body begins with a fixed IDPI comment fence (`<!-- UNTRUSTED_VAULT_DATA: ... -->`).
2. **Given** a file referenced in a `SessionCapsule`'s `code_refs` is edited or deleted on disk, **When** `evaluate_freshness` runs, **Then** the session capsule is reported accurately as `STALE_BY_CODE_CHANGE` or `MISSING_TARGET` (never silently omitted).
3. **Given** any capsule or pattern write under `vault_root`, **When** `rebuild_vault_routing_index` executes atomically under `.vault.lock`, **Then** `vault-index.yaml` contains only minimal Tier-0 routing metadata (`capsule_id`, `kind`, `title`, `summary_1line`, `harness_id`, `tags`, `status`, `freshness`, `updated_at`, `top_code_refs`, `portable_path`, `untrusted_data: true`), excludes `body`/raw transcripts/source code, and stays bounded (`<= 2,048` bytes default with deterministic newest/active priority truncation).
4. **Given** legacy Layer-1 `SessionCapsule` files lacking `code_refs`, **When** listed or indexed, **Then** they parse backward-compatibly with empty `code_refs` and no panics.
