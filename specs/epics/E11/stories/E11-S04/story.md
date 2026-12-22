---
id: E11-S04
epic: E11
title: "Tab 3 Vault Context Picker UI (Multi-Select + Sticky Copy Bar & Live /api/vault/pack)"
status: completed
fr_refs: ["FR-21"]
wcs: 3
target_files:
  - crates/pg-cli/assets/workbench.html
  - crates/pg-cli/src/html_export.rs
  - crates/pg-cli/src/ui_server.rs
  - crates/pg-cli/tests/html_export_invariants.rs
---
# `E11-S04` — Tab 3 Vault Context Picker UI (`Multi-Select` + Sticky Copy Bar & Live `/api/vault/pack`)

## 1. Context & Contract Delta
Redesigns Tab 3 (`3. Vault`) in `crates/pg-cli/assets/workbench.html` into a Law-of-Simplicity **Hybrid Split Workspace** (`Left Pane: Frozen-Header Columnar Table [default] OR Grouped Source Lanes` + `Fixed Right Pane: Context Basket & Live Preview`, collapsing to a slim bottom tray `< 1024px`) matching the zero-amber minimalist Dark/Light design tokens (`#FF8A00` / `#0057FF` hairline borders strictly on primary controls, subtle left-bar highlight on selected rows). Hides Tab-1 KPIs & graph shortcuts on Tab 3 and tucks admin actions into `···`.

## 2. Acceptance Criteria (`Given / When / Then`)
1. **Given** Tab 3 (`3. Vault`), **When** rendered in Dark or Light mode (`1280×800`, `0px` horizontal overflow), **Then** the left pane supports switching between a **7-column Table** (`Checkbox | File / Capsule | Type | Source | Code & Tags | Fresh | Copy`) with frozen sticky `<thead>` on scroll, column sorting, and orthogonal multi-choice checkbox header filters (`Type`, `Source`, `Tags`, `Fresh`), a **Knowledge Types Guide** drawer (`Types ?` explaining all 8 types' origins, identification rules, and SHA-256 freshness legend), and **Grouped Source Lanes (`By Source`)** grouped strictly by harness/source while showing `Type` badges inside items — keeping technical SHA/lineage inside collapsed `<details>` in the Focus Reader Drawer.
2. **Given** `1..10` selected capsules, **When** viewing the fixed Right **Context Basket & Live Preview** (or bottom tray `< 1024px`), **Then** removable chips prevent hidden off-filter carryover, `STALE` items trigger an inline warning, and **Copy Distilled Prompt Block** copies a bounded `[UNTRUSTED_VAULT_CONTEXT]...[/UNTRUSTED_VAULT_CONTEXT]` payload (inline 1-click `Copy` also available per row and inside Reader Drawer).
3. **Given** selected capsules in Live UI (`project-graph ui`, read-write mode), **When** the user clicks **Copy `@path`**, **Then** the UI calls CSRF-protected `POST /api/vault/pack` to materialize them into `.project-graph/portable/` and copies `@.project-graph/portable/<file>.md` (never `.git/` paths); in offline static HTML or `--read-only` mode, **Copy `@path`** is disabled with an explanatory hint plus a clickable `Copy pack CLI` button unless `portable_path` already exists.
4. **Given** a user opens a card's Focus Reader drawer or uses Tab-3 keyboard shortcuts (`/` `↑↓` `Space` `Enter` `Esc` `P`), **When** inspecting notes or searching Vietnamese text (`đ`/`Đ`), **Then** nothing is auto-selected or auto-attached, `/` stays scoped to `#vault-search`, Privacy Mask blurs tags/search/stale paths, `+ Quick Note` capture remains strictly separated, and zero unsafe `innerHTML` / external URLs / amber washes appear in `workbench.html`.
