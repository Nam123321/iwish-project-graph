---
id: E09
title: "3-Tab Standalone Offline HTML Export & graph-vault-ui Skill"
status: completed
readme:
  status: USER_CONFIRMED
  role_summary: "Deterministic zero-CDN CSP-locked 3-tab HTML export (Map | Timeline & Artifacts | Garden & Profile) plus skills/graph-vault-ui/SKILL.md and release self-dogfooding."
wave: 5
depends_on: ["E07", "E08"]
fr_refs: ["FR-15"]
wcs: 6
crates: ["pg-cli"]
---
# `[@epic:E09]` — 3-Tab Standalone Offline HTML Export & `graph-vault-ui` Skill

## 0. Epic README
Adds `export --format html [--embed]`, `status --json`, and `export --format json --summary` (`< 30ms` KPI summary) generating a deterministic, byte-identical, single-file offline 3-tab workbench (`Map | Timeline & Artifacts | Garden & Profile`) with `?theme=dark|light` Console embed support, strict CSP, XSS-escaped JSON payload, 100% backward compatibility with `Iwish-2.0`'s `project_graph_bridge.py`, standalone `skills/graph-vault-ui/SKILL.md`, and release self-dogfooding.

## 1. Scope & Disjoint Ownership
- `pg-cli`: `html_export.rs` + `export.rs` (`ExportFormat::Html`, `--output <path>` jailed write) + `html_export_invariants.rs`.
- `skills/graph-vault-ui/SKILL.md`: Cross-harness skill teaching agents when/how to generate and inspect the 3-tab standalone HTML and resolve `STALE_BY_CODE_CHANGE`.

## 2. Candidate Stories (`2`)
1. `E09-S01`: 3-Tab Standalone Offline HTML Exporter (`export --format html`).
2. `E09-S02`: `skills/graph-vault-ui/SKILL.md`, release binary build (`< 30 MiB`) & self-dogfooding.

<!-- BEGIN AUTO-UPSERT:EPIC-README-STORIES -->
### Synchronized Story Table (`iwish sync`)
| Story ID | Story Title | What This Story Solves for the Epic & Project | Status | Workbench Deep-Link |
| :--- | :--- | :--- | :--- | :--- |
| `E09-S01` | [3-Tab Standalone Offline HTML Exporter (Map | Timeline & Artifacts | Garden & Profile)](stories/E09-S01/story.md) | 1. **Given** an indexed repo with Leiden communities, God Nodes, `EXTRACTED`/`INFERRED` edges, timeline/handoffs, native bridge artifacts (`STALE_BY_CODE_CHANGE`), and 6 Vault Patterns, **When** `proj | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E09-S01` |
| `E09-S02` | [skills/graph-vault-ui/SKILL.md, Release Build (< 30 MiB) & Self-Dogfooding](stories/E09-S02/story.md) | 1. **Given** `skills/graph-vault-ui/SKILL.md`, **When** validated by `iwish gate`, **Then** it has valid frontmatter, `<= 24,000B` body, zero slop, and covers cross-harness + non-Iwish usage + offline | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E09-S02` |
<!-- END AUTO-UPSERT:EPIC-README-STORIES -->
