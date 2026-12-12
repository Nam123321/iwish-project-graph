---
id: E08
title: "6 Vault Patterns & 4-Layer Cross-App Artifact Bridge (pg_context / pg_checkpoint)"
status: completed
readme:
  status: USER_CONFIRMED
  role_summary: "6 Layer-1 Vault Patterns, 4-Layer Cross-App Artifact Bridge with zero split-brain, STALE_BY_CODE_CHANGE detection, and pg_context / pg_checkpoint working even on non-Iwish repos."
wave: 4
depends_on: ["E06"]
fr_refs: ["FR-14"]
wcs: 8
crates: ["pg-vault", "pg-mcp", "pg-cli"]
---
# `[@epic:E08]` — 6 Vault Patterns & 4-Layer Cross-App Artifact Bridge

## 0. Epic README
Extends `pg-vault` with 6 structured knowledge patterns (`decisions`, `lessons`, `runbooks`, `checkpoints`, `profiles`, `garden`) and a 4-Layer Cross-App Artifact Bridge that links native Antigravity/Claude/Codex/Generic artifacts via pointer+SHA-256 without split-brain, surfaces `STALE_BY_CODE_CHANGE`, and operates cleanly on repositories with zero `.iwish/` or `specs/` directories.

## 1. Scope & Disjoint Ownership
- `pg-vault`: `patterns.rs` (6 Layer-1 Markdown+YAML patterns + FTS5 sync), `bridge.rs` (4-layer discovery, `artifact-bridge.jsonl` registry, `vault_links` cross-link, `STALE_BY_CODE_CHANGE` freshness engine).
- `pg-mcp`: `pg_context` (read-only) and `pg_checkpoint` (mutating, blocked under `--read-only`).
- `pg-cli`: `context`, `checkpoint`, `vault pattern`, and `vault bridge` subcommands.

## 2. Candidate Stories (`3`)
1. `E08-S01`: 6 Vault Patterns (`decisions`, `lessons`, `runbooks`, `checkpoints`, `profiles`, `garden`).
2. `E08-S02`: 4-Layer Cross-App Artifact Bridge & `STALE_BY_CODE_CHANGE` Freshness Engine (zero split-brain).
3. `E08-S03`: `pg_context` & `pg_checkpoint` MCP tools, CLI commands & non-Iwish repo E2E verification.

<!-- BEGIN AUTO-UPSERT:EPIC-README-STORIES -->
### Synchronized Story Table (`iwish sync`)
| Story ID | Story Title | What This Story Solves for the Epic & Project | Status | Workbench Deep-Link |
| :--- | :--- | :--- | :--- | :--- |
| `E08-S01` | [6 Vault Patterns (decisions, lessons, runbooks, checkpoints, profiles, garden)](stories/E08-S01/story.md) | 1. **Given** any of the 6 `VaultPatternKind` variants (`Decision`, `Lesson`, `Runbook`, `Checkpoint`, `Profile`, `Garden`), **When** `publish_pattern_entry` persists it, **Then** it writes a secret/pa | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E08-S01` |
| `E08-S02` | [4-Layer Cross-App Artifact Bridge & STALE_BY_CODE_CHANGE Freshness Engine](stories/E08-S02/story.md) | 1. **Given** native harness artifacts (`PG_ANTIGRAVITY_BRAIN_DIR/*.md`, `.antigravity/*.md`, `CLAUDE.md`, `.claude/plans/*.md`, `AGENTS.md`, `.codex/*.md`) or generic repo docs (`README.md`, `docs/**/ | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E08-S02` |
| `E08-S03` | [pg_context & pg_checkpoint MCP Tools, CLI & Non-Iwish Repo E2E](stories/E08-S03/story.md) | 1. **Given** a repo with ZERO `.iwish/` and ZERO `specs/` directories (only source files, `README.md`, `CLAUDE.md`, `MEMORY.md`, `.omp/*.md`), **When** `index`, `checkpoint` (`pg_checkpoint`), `vault | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E08-S03` |
<!-- END AUTO-UPSERT:EPIC-README-STORIES -->
