---
name: fast-patch
version: "2.10.0"
category: implementation
binds_flow: fast-patch
control_mode: outer_wall_free_loop
default_hitl_profile: milestone
aliases:
  - quick-dev
  - quick-spec
description: "Executes bounded CS<=2 quick-dev micro-changes via TDD, contract checks, code-review, and 4-axis SSOT sync into patch receipts. Use when shipping isolated tweaks. For bugs use fix-bug."
use_when:
  - "Implementing isolated `risk_tier == 1` / `CS <= 2` micro-features or small scoped tweaks (`<= 2` files, zero DB/auth schema changes)"
  - "Running a streamlined Quick-Dev lane (`code-tdd` -> `code-review` -> `Same-PR 4-Axis Fast Reconcile` -> `reflect`)"
do_not_use_when:
  - "Investigating and fixing root-cause defects or QA-rejected bugs (use `fix-bug`)"
  - "Refactoring existing code or completed stories while preserving behavior (use `refactor-code`)"
  - "Building throwaway multi-variant spikes in scratch space (use `prototype-spike`) or triaging mid-flight scope/stack pivots (use `pivot-scope`)"
  - "Delivering a full multi-file vertical Story slice (`CS >= 3` or schema/auth delta -> use `build-story`) or triaging production outages (use `incident-ops`)"
reads_hubs:
  - iwish.config.yaml
  - specs/index.yaml
  - specs/ROADMAP.md
  - specs/DATA_AND_API.md
  - specs/DESIGN.md
mutates_hubs:
  - specs/index.yaml
required_anchors:
  - '[@hub:ROADMAP]'
provides_contracts:
  - file:.iwish/state/fast-patch-triage.json
  - file:.iwish/state/static-verification-report.json
  - file:.iwish/receipts/latest.fast-patch.json
consumes_contracts:
  - file:iwish.config.yaml
  - file:specs/index.yaml
default_tools:
  - "Dual-Surface Plane B tools: `iwish_brief`, `iwish_flow_step`, `iwish_context_impact`, `iwish_verify_static_check`, `iwish_sync_ssot`, `iwish_memory_admit`, `iwish_verify` (Interactive V10 MCP) or `iwish brief fast-patch`, `iwish impact <id>`, `iwish test`, `iwish verify static --changed`, `iwish sync --from-code`, `iwish evolve admit-lesson`, `iwish gate` (Headless CLI)"
  - "Native workspace search, surgical `edit_file`, and `ask_question` (`Unified Inline Ask`)"
outputs:
  - .iwish/state/fast-patch-triage.json
  - .iwish/state/static-verification-report.json
  - .iwish/receipts/latest.fast-patch.json
composes_skills:
  - code-tdd
  - code-review
  - reflect
references:
  - references/sbrp-refactor-pivot-and-quicktrack-rubric.md
---

# Composite Quick-Dev Lane: `/fast-patch` (`risk_tier == 1` / `CS <= 2`)

## 1. Primary Goal & Atomic Escalation Router
`/fast-patch` (aliases: `/quick-dev`, `/quick-spec`) is the ultra-lean 4-node delivery lane bound to **`.iwish/flows/fast-patch.yaml`** exclusively for small, unambiguous `CS <= 2` changes (`<= 2` touched files, zero DB schema migrations, zero auth/RBAC/billing mutations).
- **Wave-Stepped Dispatch (`Pattern 5.3`):** Run `iwish brief fast-patch` to load the active wave into the Turn-Tail Recency Zone, require concise `mode:return-to-caller` worker receipts (record 1-line `skip_rationale` if skipped), and advance fail-closed via `iwish brief fast-patch --wave next`.
- **Automatic Specialist Escalation (Zero Monolith):** In Node 0, immediately route out-of-scope requests to their dedicated Day-2 Atomic Skill: bug investigation -> **`/fix-bug`**, behavior-preserving cleanup -> **`/refactor-code`**, throwaway multi-variant experiment -> **`/prototype-spike`**, requirement/stack pivot -> **`/pivot-scope`**, or `CS >= 3` feature -> **`/build-story`**.

## 2. Four-Node Execution Spine (`N0 .. N3`)
1. **Node 0 (`fast_patch_mode_triage`):** Run `iwish_context_impact` (`iwish impact <id>`), verify `CS <= 2` eligibility (`<= 2` files, zero schema/auth delta), and write `.iwish/state/fast-patch-triage.json` (or escalate cleanly to `/fix-bug`, `/refactor-code`, `/prototype-spike`, `/pivot-scope`, or `/build-story`).
2. **Node 1 (`patch_execution_and_red_green` — `code-tdd` bounded loop `<= 5`):** Write `>= 1` failing `RED` test first, implement the minimal surgical edit until `GREEN`, and run `iwish test`.
3. **Node 2 (`static_and_ssot_reconciliation` — `code-review` + Same-PR 4-Axis Sync):** Run `iwish_verify_static_check` (`iwish verify static --changed`), independent `code-review` on the diff, and `iwish_sync_ssot(from_code=True)` (`iwish sync --from-code`, updating `specs/DESIGN.md` + `/preview-fe` if tokens/UI changed).
4. **Node 3 (`memory_admission_and_closeout` — `reflect` & Receipt):** Persist durable insights via `reflect` (`iwish_memory_admit`), emit `.iwish/receipts/latest.fast-patch.json`, and confirm `iwish_verify` (`iwish gate`).

## 3. References (Progressive Disclosure)
- [Quick-Dev `CS <= 2` Fast-Lane & Day-2 Specialist Routing Rubric](references/sbrp-refactor-pivot-and-quicktrack-rubric.md)
