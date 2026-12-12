---
id: E04-S01
epic: E04
title: "Layer 1 Canonical Session Capsule, Path Lease & Handoff Codec"
status: completed
fr_refs: ["FR-07"]
wcs: 3
target_files:
  - crates/pg-vault/src/lib.rs
  - crates/pg-vault/src/layer1.rs
  - crates/pg-vault/src/provenance.rs
  - crates/pg-vault/tests/vault_invariants.rs
---
# `E04-S01` — Layer 1 Canonical Session Capsule, Path Lease & Handoff Codec

## Acceptance Criteria (`Given / When / Then`)
1. **Given** a `SessionCapsule` containing bearer tokens, API keys, JWTs, PEM blocks, or workstation home paths, **When** `publish_session_capsule` runs under exclusive `File::lock()`, **Then** `pg_core::redact_secrets_and_paths` scrubs summary, body, and metadata BEFORE atomic temp-file + `rename` persistence to `sessions/<harness_id>/<session_id>.md` with zero SQLite dependency.
2. **Given** symlinked `vault_root` paths, symlinked subdirectories, or traversal identifiers (`..`, `/`, `\`, leading `.`), **When** any Layer 1 Vault operation validates paths or IDs, **Then** it fails closed with `VaultError::PathEscape` or `VaultError::InvalidId`.
3. **Given** multi-harness `claim_paths` / `release_paths` calls on `vault-sessions.json` and `enqueue_handoff` / `transition_handoff` calls on `handoff-queue.jsonl`, **When** concurrent sessions claim overlapping paths or transition handoffs, **Then** overlapping claims fail with `VaultError::Conflict`, valid handoff lifecycles (`open -> accepted -> completed | archived`, `completed -> archived`) persist atomically, and redacted audit events append to `timeline.jsonl`.
