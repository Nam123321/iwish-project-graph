---
id: E08-S02
epic: E08
title: "4-Layer Cross-App Artifact Bridge & STALE_BY_CODE_CHANGE Freshness Engine"
status: completed
fr_refs: ["FR-14"]
wcs: 3
target_files:
  - crates/pg-vault/src/bridge.rs
  - crates/pg-vault/src/lib.rs
  - crates/pg-vault/tests/patterns_and_bridge_invariants.rs
---
# `E08-S02` — 4-Layer Cross-App Artifact Bridge & `STALE_BY_CODE_CHANGE`

## Acceptance Criteria (`Given / When / Then`)
1. **Given** native harness artifacts (`PG_ANTIGRAVITY_BRAIN_DIR/*.md`, `.antigravity/*.md`, `CLAUDE.md`, `.claude/plans/*.md`, `AGENTS.md`, `.codex/*.md`) or generic repo docs (`README.md`, `docs/**/*.md`, `adr/**/*.md`), **When** the 4-layer bridge scans the repo, **Then** it records pointer + SHA-256 + extracted `code_refs` + redacted excerpt in `artifact-bridge.jsonl` and indexes `kind = "native_artifact"` into `vault-index.sqlite` without ever copying, duplicating, or mutating the native files (`0` split-brain).
2. **Given** a `Checkpoint` or `ArtifactBridgeRecord` referencing `src/app.py` with its live SHA-256 snapshot, **When** `src/app.py` is subsequently edited on disk, **Then** `evaluate_freshness` transitions the item deterministically from `FRESH` to `STALE_BY_CODE_CHANGE` listing `src/app.py` in `stale_files`.
