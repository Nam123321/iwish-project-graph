---
name: spec-story
version: "2.9.0"
category: product-and-roadmap
aliases:
  - make-story-spec
  - story-spec
description: "Authors vertical Story specs (`story.md`, AC Given/When/Then, data/UI deltas) aligned to Hub anchors and Epic contracts. Use when detailing one story before planning. For epics use epic-sync; for hardening use plan-safe."
outputs:
  - specs/epics/<vs>/<epic>/<story>/story.md
references:
  - references/ears-oracle-and-spoke-thresholds.md
---

# Vertical Story Specification (`spec-story`)

## 1. Primary Goal
Translate a single Epic capability slice into an unambiguous, executable vertical Tracer-Bullet specification in `specs/epics/<vs>/<epic>/<story>/story.md` without scattering redundant micro-files across `specs/`.

## 2. Domain Principles & Minimum Quality Floor

1. **Model the Domain First & Story README Synthesis Contract (`sharpen` Lens):**
   - Identify the exact user/system outcome, domain invariants, state transitions, branded IDs, real upstream contracts in `specs/DATA_AND_API.md` and `specs/DESIGN.md`, and `Explicit Assumptions` + `Autonomy Boundaries (Always / Ask First / Never)` before drafting tasks.
   - **Mandatory Story README Frontmatter & Section 0:** Always populate `readme.role_summary` in YAML frontmatter and Section 0 (*Executive Summary*) of `story.md` so `iwish sync` deterministically projects every Story's purpose, status, and workbench deep-link into its parent `epic.md` (`AUTO-UPSERT:EPIC-README-STORIES`).
   - When modifying a previously `completed` Story (`--refactor`), transition `status` to `refactored`, read the living schema/API/UI baseline from Macro Hubs (`specs/data/*`, `specs/design/*`), apply surgical hunk edits rather than overwriting historical ACs, and append a dated row (`YYYY-MM-DD | Pivot/Ref | Trigger Reason | AC/EC Delta | Updated Specs`) under `## 5. Amendment Changelog` in `story.md` (enforced by `G-STORY-STATUS-ENUM`).

2. **Default Single-File Story Law & Fail-Closed Plane B Scope Classification:**
   - Keep lightweight Stories self-contained inside `story.md` (`status: draft -> ready`, `risk_tier: 1 | 2 | 3`, `spec_lifecycle: active_delta`):
     - **Section 2 (`EARS` + `oracle:`):** Write `>= 3` EARS Acceptance Criteria (`WHEN <trigger> WHILE <precondition>, THE SYSTEM SHALL <response>`), each paired with a deterministic YAML `oracle:` block, `[EDGE-CASE]` negative/boundary cases, and PBAC permission checks.
     - **Section 3 (`Inline Delta Pointers`):** Reference unchanged entities/patterns via `1`-line `REUSE_PTR: [@entity:*]` / `[@pattern:*]`; inline compact tweaks (`<= 3` columns, `<= 2` routes) directly in `§3.1` and `§3.2`, including deterministic `data-testid` contracts for UI elements.
     - **Section 4 (`Plan-Blind Envelope`):** Wrap the compact execution task manifest, FMEA rows, and `iwish-contracts` block inside `<!-- BEGIN IWISH-PLAN-BLIND-STRIP --> ... <!-- END IWISH-PLAN-BLIND-STRIP -->` so downstream reviewers evaluate implemented code against requirements without plan confirmation bias.
   - **Mandatory Plane B Scope Classification & WCS Split Escape Hatch (Zero Agent Bypass):** Run `iwish plan classify-scope --story-file <story_dir>/story.md --apply` to compute and persist `micro_spec_mode`, `required_spokes`, `wcs_assessment`, and `split_escalation` deterministically via `ScopeAndSpokeClassifier`. Missing required `data-spec.md` or `ui-spec.md` fails closed at `iwish brief build-story --wave next`. Whenever `split_escalation.status == "SPLIT_REQUIRED"`, **HALT before locking `ready`**, present vertical split proposals via `Unified Inline Ask`, and execute `iwish roadmap split-story` (or set `split_override_approved: true` only on explicit user approval).

3. **Conditional Delta Spokes, Brownfield ICP & Multi-Locale Parity, `simulate-user` & `preview-fe`:**
   - **Brownfield Premise & Multi-Locale Sanity Check (Before Freezing `story.md`):** Never blindly turn legacy internal DevTools UI/jargon (`ADR-*`, `KV Hash`, raw enum codes, `AGENTS.md` file internals) into EARS ACs without persona validation; cross-check actual repo locale directories (e.g. `src/i18n/locales/*`) against `personas.yaml` & `specs/DESIGN.md` so multi-locale products are never narrowed to a single locale or market.
   - When `required_spokes` includes `data-spec.md`, delegate to `data-contract` for `<story_dir>/data-spec.md`.
   - When `portal_id != "none"`:
     - Run `simulate-user` (`>= 3` personas, 8 `REAL-USER` dimensions, emitting `.iwish/state/scratch/simulate-user-report.md` with `SIM-F*` or setting `user_simulation_gate: PASS` — enforced as a **`BLOCKER`** by `G-SIM-REQUIRED`). If `required_spokes` includes `ui-spec.md`, run `design-portal-workbench` alongside linked `design_tool_binding`; if staying inline in `story.md §3.2`, run `simulate-user --quick` when non-trivial UX is touched, or full `simulate-user` on user-facing tenant flows.
     - Whenever a Story introduces UI deltas (`ui-spec.md` or `story.md §3.2`), mount the approved screen via `fe-story-mounter` and refresh `specs/design/visuals/design-system-and-portals.html` via `preview-fe` so the user can experience the full live UI before Gate 3A.

4. **`Unified Inline Ask` & Transaction Boundary:**
   - Escalate ambiguous business invariants or 1-Way Door scope trade-offs via `Unified Inline Ask` (`(Recommended)` first, `"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt"` / `"Pause so I can read the detailed file first"` pointing to `story.md`, and native Manual Input), then run `iwish_sync_ssot` + `iwish_verify` (or `iwish sync` + `iwish gate` in headless shells).

## 3. Point-of-Need References
- [EARS Acceptance Oracles, Single-File vs. Conditional Spoke Thresholds & Amendment Protocol](references/ears-oracle-and-spoke-thresholds.md)
