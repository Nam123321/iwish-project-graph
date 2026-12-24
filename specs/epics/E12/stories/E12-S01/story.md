---
id: E12-S01
epic: E12
title: "Symbol-Scoped TTL Leases & 1-Hop Blast-Radius Overlap Detection"
status: completed
fr_refs: ["FR-22"]
wcs: 3
target_files:
  - crates/pg-vault/src/layer1.rs
  - crates/pg-vault/src/lib.rs
  - crates/pg-vault/tests/coordination_invariants.rs
---
# `E12-S01` — Symbol-Scoped TTL Leases & 1-Hop Blast-Radius Overlap Detection

## 1. Context & Contract Delta
Upgrades `PathClaim` (`vault-sessions.json`) backward-compatibly into `[@entity:SymbolLease]` with `symbols`, `ttl_secs` (`60..=86400`, default `1800`), `expires_at`, and optional `owner_pid`. Adds lazy ghost-lease expiration pruning, exact path/symbol conflict rejection, `0600` atomic `O_NOFOLLOW` persistence, and pure acyclic `detect_lease_blast_radius_overlaps`.

## 2. Acceptance Criteria (`Given / When / Then`)
1. **Given** a legacy `vault-sessions.json` without `symbols`/`ttl_secs`/`expires_at`/`owner_pid`, **When** read via `read_vault_sessions`, **Then** it deserializes cleanly with default TTL `1800` and empty `symbols`.
2. **Given** a claim whose `expires_at` is in the past, **When** `read_vault_sessions`, `claim_paths`, or `release_paths` runs, **Then** the expired ghost lease is pruned so another session can acquire the same path/symbol without conflict.
3. **Given** Session A holds an active lease on symbol `S_a`, **When** Session B checks or claims a symbol `S_b` that shares a 1-hop graph edge with `S_a`, **Then** `detect_lease_blast_radius_overlaps` returns a structured `BlastRadiusWarning` identifying Session A's harness, session, worktree, and edge type.
4. **Given** Session A holds an active lease on `src/auth.rs` or `auth::verify`, **When** Session B attempts to claim the exact same path or symbol, **Then** `claim_paths` returns `VaultError::Conflict`.
