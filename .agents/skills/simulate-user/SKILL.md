---
name: simulate-user
version: "2.9.0"
category: quality-and-release
description: "Evaluates UI flows and CLI ergonomics via personas into SIM-* friction reports. Use when testing onboarding clarity. For live QA use ship-verify."
do_not_use_when:
  - "Pure internal background daemons or SQL migrations with zero human-facing UI, CLI, or report surface"
outputs:
  - .iwish/state/scratch/simulate-user-report.md
  - specs/epics/<vs>/<epic>/<story>/ui-spec.md
references:
  - references/real-user-dimensions-and-quick-mode.md
---

# Multi-Persona Behavioral UX Simulation (`simulate-user`)

## 1. Primary Goal
Uncover confusing workflows, dead-end errors, patience-budget exhaustion, screen-share privacy leaks, and narrow-viewport friction by walking real domain Personas across the product's human-facing surfaces **once per UX change** — never rubber-stamping layouts with generic praise. Under **Explain-or-Run (`G-SIM-REQUIRED`)**, skipping `simulate-user` requires a valid 1-line `skip_rationale` in `skipped_skills` and is deterministically rejected (`false_skip` BLOCKER) if UI/FE files were touched or **Decision-1 Hinge 2** (`iwish eval-rubric hinge --hinge-stage live_outcome`) flags a Spec-Reality Gap.

## 2. Execution Modes & 4 Human UX Surfaces

1. **Dual-Write-Mode Posture (`READ_ONLY_SCOUT` vs Manual Co-Creation):**
   - **Subagent `READ_ONLY_SCOUT` Mode (Inside Flows):** Writes `>= 3` concrete friction findings (`SIM-F01..N`) with `Before -> After` remediation proposals exclusively to `.iwish/state/scratch/simulate-user-report.md` (`0` direct `specs/**`, `src/**`, or HTML mutations), validated by `QAEvidenceVerifier.verify_simulate_user_report()`.
   - **Manual Standalone Mode (`/simulate-user` or `--apply`):** Walks any `ui-spec.md`, localhost URL, `file://` workbench, or CLI surface; emits `.iwish/state/scratch/simulate-user-report.md` FIRST, consults via `Unified Inline Ask` (`(Recommended)` first, `"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt"` / `"Pause so I can read the detailed file first"`, and Manual Input), and ONLY applies surgical `Before -> After` edits to `ui-spec.md` (`user_simulation_gate: PASS`) upon user confirmation.
   - **Quick Sanity Mode (`--quick`):** Runs the 4-point inline check (`Golden Path Clarity`, `Primary Error Recovery`, `Patience Budget vs. Click Count`, `Mobile/Desktop Spot-Check`) for lightweight `single_file_story` deltas (`story.md §3.2`).

2. **All 4 Human UX Surfaces:**
   - **Web / Mobile Portals:** Host Shell routes, `5 UI States` (`Populated, Loading, Empty, Error, Permission-Denied`) x `>= 3 Viewports` (`375px / 768px / 1280px`), keyboard navigation, WCAG 2.1 AA.
   - **Offline HTML Workbenches (`file://`):** Zero-CORS rendering, `@container` reflow (`375px..1920px`), single-language prose clarity, `0` fabricated metrics.
   - **CLI / TUI / Slash Commands:** Discoverable `--help` / `--dry-run` / `--json`, typo recovery, deterministic exit codes, non-TTY safety.
   - **Agent Reports & `Unified Inline Ask`:** `UCLI`-calibrated cognitive density and clear default-first trade-offs.

3. **8 `REAL-USER` Behavioral Floor + SaaS UX Hardening Checks:**
   - Walk `>= 3` domain personas from `specs/product/personas.yaml` (or synthesize `[AGENT_INFERRED]` domain personas when absent) across First-Time Onboarding, Day-30 Repeat/Batch, and `>= 1` Stress/Concurrency scenario covering **Reality, Emotion, Action (`JUMP/ABANDON/COPY-PASTE`), Language/Telex, Unexpected Paths, Social Screen-Share Privacy, Extreme Data Volume (`0 / 1 / 100+`), and Repeat Shortcuts**.
   - **Mandatory 3 SaaS Product Checks:**
     1. **Zero Dev-Jargon / Internal-ID Leak Audit:** Flag internal spec/engineering identifiers (`ADR-\d+`, `I-Wish`, `KV Prefix Hash`, `SHA-256`, `Scratchpad`, raw `SCREAMING_ENUM` tokens) exposed on tenant/end-user UI labels or empty/error states.
     2. **Multi-Locale & Natural Prose Dead-End Check:** Inspect actual locale bundles (`i18n/locales/*`) vs `personas.yaml`; test natural non-English prose inputs (Latin/Vietnamese, CJK, Hangul) so parsers or rule builders never fail-closed on non-English syntax.
     3. **Dual-Consumer Check (Human Author vs AI Agent Consumer):** Whenever a feature produces workspace instructions, templates, or agent rules, audit both human setup clarity (`<= 4` clicks, Quick-Start/ChatOps) AND downstream AI agent runtime compliance (token budget, primacy/recency structure, secret/IDPI guardrails).

## 3. Point-of-Need References
- [8 REAL-USER Dimensions, Anti-Rubber-Stamp Mutation Ledger, Stress Scenarios & Quick Mode](references/real-user-dimensions-and-quick-mode.md)
