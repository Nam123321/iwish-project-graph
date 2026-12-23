---
id: E11
title: 'Portable Vault MVP: Hardened Redactor, Tier-0 Routing Index, vault pack/read
  & Tab Vault Picker'
status: completed
readme:
  status: USER_CONFIRMED
  role_summary: 'Manual distilled portable context MVP grounded in Codex adversarial
    review: close 5 redact.rs bypasses, add code_refs SHA-256 freshness + on-disk
    IDPI fence to SessionCapsule, emit atomic Tier-0 vault-index.yaml (<= 2 KB), add
    CLI vault pack/read (.project-graph/portable/), extend pg_context(mode=''vault'')
    filters, and redesign Tab 3 Vault into a 3-zone multi-select context picker.'
wave: 7
depends_on:
- E10
fr_refs:
- FR-19
- FR-20
- FR-21
wcs: 13
crates:
- pg-core
- pg-vault
- pg-mcp
- pg-cli
task_status: completed
---
# `[@epic:E11]` — Portable Vault MVP: Hardened Redactor, Tier-0 Routing Index, `vault pack`/`read` & Tab Vault Picker

## 0. Epic README
Implements the streamlined **Manual Distilled Portable Context MVP** locked after the independent Codex adversarial cross-check (`[@adr:ADR-10]`), without touching `E10`'s crate boundaries or inflating MVP scope with fragile harness-specific automation.

**Explicit Deferred V2 / Non-Goals (`[@adr:ADR-10]`):**
- Zero raw conversation transcript archiving in `@`-attached files.
- Zero `$HOME` crawling or hot reads of locked IDE SQLite DBs (`state.vscdb`, `threads.db`, `session-store.db`).
- Zero per-harness auto-hooks or auto-injection into `CLAUDE.md`, `AGENTS.md`, or `.cursor/rules`.
- Zero mandatory MCP Resources (`pg-vault://`) or `Copy MCP URI` button until a client UX matrix confirms cross-IDE support.
- Zero `vault_fts` segment tokenizer migration until benchmark evidence shows recall deficiency on Markdown prose.

## 1. Scope & Disjoint Ownership
- `pg-core`: hardened 5-class secret/PII/URL/Base64/env redactor (`redact.rs`) + safe `0600` export permission helper.
- `pg-vault`: portable `SessionCapsule` (`repo_id`, `git_sha`, `code_refs`, on-disk IDPI fence, write-time cap), `evaluate_freshness` coverage for sessions, atomic Tier-0 `vault-index.yaml` (`<= 2 KB`), and `session_id`/`tags` filters on `vault-index.sqlite`.
- `pg-mcp`: `pg_context(mode="vault")` additive `session_id`/`tags` filters while keeping total MCP tools at `11`.
- `pg-cli`: `vault pack` / `vault read` (user-visible gitignored `.project-graph/portable/`, never inside `.git/`), Live UI CSRF-protected `POST /api/vault/pack`, and redesigned Tab 3 Vault Context Picker in `workbench.html` (`Multi-Select` + Sticky Copy Bar: `Copy Distilled Prompt Block` + `Copy @path`).

## 2. Candidate Stories (`4`)
1. `E11-S01`: Hardened Redaction Gate (5-Bypass Closure), Write-Time Cap & `0600` Export Policy.
2. `E11-S02`: Portable `SessionCapsule` (`code_refs` SHA-256 + Freshness + On-Disk IDPI Fence) & Atomic Tier-0 `vault-index.yaml`.
3. `E11-S03`: CLI `vault pack` / `vault read` (`.project-graph/portable/`) & Filtered `pg_context(mode="vault")`.
4. `E11-S04`: Tab 3 Vault Context Picker UI (`Multi-Select` + Sticky Copy Bar & Live `/api/vault/pack`).

<!-- BEGIN AUTO-UPSERT:EPIC-README-STORIES -->
### Synchronized Story Table (`iwish sync`)
| Story ID | Story Title | What This Story Solves for the Epic & Project | Status | Workbench Deep-Link |
| :--- | :--- | :--- | :--- | :--- |
| `E11-S01` | [Hardened Redaction Gate (5-Bypass Closure), Write-Time Cap & 0600 Export Policy](stories/E11-S01/story.md) | Establishes the mandatory `G-REDACT` security gate before any portable vault file can leave `.git/`. Closes all 5 verified bypass classes in `crates/pg-core/src/redact.rs` and enforces write-time trun | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E11-S01` |
| `E11-S02` | [Portable SessionCapsule (code_refs + Freshness + IDPI Fence) & Atomic Tier-0 vault-index.yaml](stories/E11-S02/story.md) | Implements `[@entity:PortableVaultCapsule]` and `[@entity:VaultRoutingIndex]`: brings `SessionCapsule` up to parity with `VaultPatternEntry` for SHA-256 freshness checking, embeds an explicit IDPI fen | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E11-S02` |
| `E11-S03` | [CLI vault pack / vault read (.project-graph/portable/) & Filtered pg_context(mode=vault)](stories/E11-S03/story.md) | Implements explicit materialization of distilled portable capsules into a user-visible gitignored folder (`.project-graph/portable/`, never inside `.git/`) and extends `vault-index.sqlite` + `pg_conte | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E11-S03` |
| `E11-S04` | [Tab 3 Vault Context Picker UI (Multi-Select + Sticky Copy Bar & Live /api/vault/pack)](stories/E11-S04/story.md) | Redesigns Tab 3 (`3. Vault`) in `crates/pg-cli/assets/workbench.html` into a Law-of-Simplicity **Hybrid Split Workspace** (`Left Pane: Frozen-Header Columnar Table [default] OR Grouped Source Lanes` + | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E11-S04` |
<!-- END AUTO-UPSERT:EPIC-README-STORIES -->
