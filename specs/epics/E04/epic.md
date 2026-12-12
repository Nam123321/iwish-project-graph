---
id: E04
title: "Dual-Layer Federated Vault (Files + FTS5 + VaultLinks)"
status: completed
readme:
  status: USER_CONFIRMED
  role_summary: "Dual-Layer Federated Cross-Harness Vault combining plain SSOT session/handoff files with FTS5 symbol cross-links."
wave: 2
depends_on: ["E01"]
fr_refs: ["FR-07"]
wcs: 6
crates: ["pg-vault"]
---
# `[@epic:E04]` — Dual-Layer Federated Vault (`Files + FTS5 + VaultLinks`)

## 0. Epic README
Coordinates shared Layer 1 plain Markdown/JSONL session capsules under `PG_VAULT_DIR` (default `<git_common_dir>/project-graph-vault/`) with Layer 2 SQLite FTS5 indexing and `vault_links`.

## 1. Scope & Disjoint Ownership
- Implement Layer 1 plain Markdown/JSONL reader & atomic publisher under `PG_VAULT_DIR` (`sessions/<harness>/<sid>.md`, `vault-sessions.json`, `handoff-queue.jsonl`, `timeline.jsonl`) preserving 100% compatibility with host fallbacks.
- Implement Layer 2 `vault-index.sqlite` FTS5 BM25 indexer + `vault_links` cross-linking sessions/handoffs to repo-relative files, code symbols, and annotations.
- Enforce secret/home-path redaction pre-write and IDPI provenance tagging on all read responses.

## 2. Candidate Stories (`3`)
1. `E04-S01`: Layer 1 canonical session capsule & handoff file codec + secret redactor.
2. `E04-S02`: Layer 2 `vault-index.sqlite` FTS5 indexer & incremental watcher/sync.
3. `E04-S03`: Graph-to-Vault cross-linker (`vault_links`) & IDPI provenance envelope.

<!-- BEGIN AUTO-UPSERT:EPIC-README-STORIES -->
### Synchronized Story Table (`iwish sync`)
| Story ID | Story Title | What This Story Solves for the Epic & Project | Status | Workbench Deep-Link |
| :--- | :--- | :--- | :--- | :--- |
| `E04-S01` | [Layer 1 Canonical Session Capsule, Path Lease & Handoff Codec](stories/E04-S01/story.md) | 1. **Given** a `SessionCapsule` containing bearer tokens, API keys, JWTs, PEM blocks, or workstation home paths, **When** `publish_session_capsule` runs under exclusive `File::lock()`, **Then** `pg_co | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E04-S01` |
| `E04-S02` | [Layer 2 vault-index.sqlite FTS5 Indexer & Layer 1 Fallback](stories/E04-S02/story.md) | 1. **Given** Layer 1 `sessions/**/*.md` capsules and `handoff-queue.jsonl` entries, **When** `sync_vault_index` creates or opens `vault-index.sqlite` (`PRAGMA busy_timeout = 5000; PRAGMA journal_mode | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E04-S02` |
| `E04-S03` | [Graph-to-Vault Cross-Linker (vault_links) & IDPI Provenance Envelope](stories/E04-S03/story.md) | 1. **Given** Layer 1 capsules/handoffs referencing `touched_files`, `touched_symbols`, `annotations`, and `branch`, **When** `link_vault_to_graph(vault_root, graph_reader)` executes, **Then** `vault_l | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E04-S03` |
<!-- END AUTO-UPSERT:EPIC-README-STORIES -->
