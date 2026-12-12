---
name: build-story
version: "2.9.0"
category: sdlc-execution
binds_flow: build-story
default_hitl_profile: milestone
aliases: []
composes_skills:
  - spec-story
  - data-contract
  - ai-architect
  - design-portal-workbench
  - simulate-user
  - plan-safe
  - code-tdd
  - data-factory
  - audit-360
  - ship-verify
description: "Orchestrates story delivery across spec, plan, TDD, audit-360, and ship-verify into receipts. Use when building a story. For epics use build-epic."
outputs:
  - .iwish/state/plans/active.impl-plan.json
  - .iwish/state/eval-report.json
  - .iwish/state/static-verification-report.json
  - .iwish/state/party-story-review-report.json
  - .iwish/receipts/latest.acceptance.json
references:
  - references/plan-blind-rcp-v1-rubric.md
---

# Composite Vertical Story Orchestrator: `/build-story` (`S1 -> S4`)

## 1. Primary Goal
Deliver a complete, production-wired vertical Story slice (`draft -> ready -> in_progress -> in_review -> pending_qa -> completed`) by composing single-purpose atomic skills (`spec-story`, `code-tdd`) with nested verification subflows (`plan-proven-safe`, `audit-360`, `ship-verify`) and Plane B's `0`-token Contract Compilers.

- **Pre-Flight Runtime Bindings & 4-Pool JIT Skill Discovery (`0` LLM Tokens):** `JITBindingResolver.verify_project_bindings_gate()` (`iwish bindings check`) validates `MUST-ASK` bindings (`planning_cli`, `coding_engine_cli`, `review_cli_mode`, `hitl_profile`, `pr_github_gate`, `worktree_cleanup_policy`, `arena_policy`, `optimize_loop_policy`, `post_story_reflect_policy`, `post_approve_retention_days`, `native_skill_composition_mode`), verifies verification readiness (`setup-verification` / Gate 69), and surfaces 4-Pool companion skills (Project Local, Canonical I-Wish, Native Harness, External CLI skills) plus 3-Tier Decision Cascade telemetry (`iwish trail append`).
- **Wave-Stepped Dispatch (`Pattern 5.3`) & `Explain-or-Run`:** Run `iwish brief build-story` to load Stage `S1` into the Turn-Tail Recency Zone, collect concise `mode:return-to-caller` subagent receipts across `S1 -> S4` (if skipping any composed skill, record a single-line `skip_rationale` in `skipped_skills`), and advance fail-closed via `iwish brief build-story --wave next`.

```mermaid
flowchart LR
    S1["S1: Adaptive Spec\n(spec-story + conditional spokes\n--up-to-spec clean halt)"] --> S2["S2: subflow_ref plan-proven-safe\n(M1 Probes + Gate 3A)"]
    S2 --> S3["S3: code-tdd + 0-Token Sieve\n(RED->GREEN + 4 Contract Compilers\n+ 1x post-green preview-fe)"]
    S3 --> S4A["S4a: subflow_ref audit-360\n(Plan-Blind R1 + Clustered R2+\n<= 6 global loop cap)"]
    S4A --> S4B["S4b: subflow_ref ship-verify\n(Live Browser/API QA + Hub Sync)"]
```

## 2. Four-Stage Execution Spine (`.iwish/flows/build-story.yaml`)

### Stage S1 (`spec_and_design_readiness_wave` — Skipped `0ms` if `story.md` Ready & Fresh SHA)
1. **`spec-story`:** **Deepen-in-Place** the granular `story.md` blueprint (`status: draft`, `readme.readme_status: DRAFT`) — writing detailed EARS ACs + YAML `oracle:` blocks, a **Surface Contract (`Actions + Data Widgets -> [@api:*]` & `terminal_state`)** for UI stories, inline `§3.1/3.2` deltas, and `§4` inside `IWISH-PLAN-BLIND-STRIP` — while running `iwish plan classify-scope --apply` against live codebase paths. **Escape Hatch (`split_escalation.status == "SPLIT_REQUIRED"`):** if deepening reveals `WCS` or Structural Trigger violation, HALT S1, present split proposals via `Unified Inline Ask`, execute `iwish roadmap split-story`, and reschedule Sprint lanes before moving to S2.
2. **Conditional Delta Spokes (`G-MICRO-SPEC-DELTA-ONLY`):** Invoke `data-contract` or `design-portal-workbench` (`ui-design`) + `simulate-user` (`G-SIM-REQUIRED`) ONLY when `ScopeAndSpokeClassifier` thresholds fire. Stop cleanly here when `--up-to-spec` (`/spec-slice`) is passed.

### Stage S2 (`proven_safe_planning` — `subflow_ref: plan-proven-safe`)
1. Run nested `plan-safe` (`skip_if_fresh_within_sha: true`): inspect `>= 80%` cited `target_files`, consult Slot 4 `Reasoning Lessons`, seal `M1` black-box probes (`0o644` default), run **Decision-1 Hinge 1 (`iwish eval-rubric hinge --hinge-stage pre_build --story <ID> --cs <N>`)** when `CS >= 3` or touching new UI/Arch seams (`0` LLM tokens on `CS <= 2`), pause at Mandatory **`Gate 3A` (`planning.approve_impl_plan`)**, and compile `.iwish/state/plans/<story_id>.impl-plan.json` via `iwish plan compile-contracts`. **Agent Judgment (`CS <= 2` Suggestion):** For isolated `CS <= 2` slices touching no shared API/DB seams, you may omit extra intermediate seam-lock files and write concise inline plan notes in `story.md §4` instead; for `CS >= 3` or cross-module seams, generate `active.seam-lock.json`. Outer verification walls (`iwish test`, `iwish verify static --changed`, `audit-360`, `ship-verify`) always stay mandatory regardless of complexity score, and set `status: in_progress`.

### Stage S3 (`hermetic_tdd_and_code_implementation` + `post_code_anti_cheat_and_wave0_sieve`)
1. **Plane B 5-Slot CGC Pre-Hook (`0` LLM Subagent):** Automatically inject `.impl-plan.json` (Control Plane) + Macro Hubs/ACs (Slot 3, excluding `PROMOTED_TO_HUB` tombstones) + Slot 4 `Reasoning Lessons`.
2. **Vertical-Slice TDD (`code-tdd` / `OutcomeCapsule`):** When `coding_engine_cli == native`, execute `code-tdd` (`RED -> GREEN -> Clean Domain Code`). When `coding_engine_cli` routes to External CLI (`omp`, `pi`, `claude`, `codex`, `agy`), pass `.impl-plan.json` + Slot 4 lessons through `OutcomeCapsuleRunner` (skipping interactive `code-tdd` turns cleanly while enforcing independent Plane B test/gate verification). When implementing UI (`portal_id != "none"`): **Sibling-Tab Grounding** is required — read 1–2 existing sibling views in the same Settings/Feature folder and inspect `.iwish/stack-profile.yaml` (`ui_profile.css_tokens`, `ui_profile.semantic_classes`) before authoring components, verify Dark Mode native control styling (`accent-color` on checkboxes/radios so browser default blue does not leak), and finish with a single post-green `preview-fe` sync (`specs/design/mounted-stories.json` + `specs/design/visuals/design-system-and-portals.html` — Derived Visual Artifact, forbidding per-story HTML previews).
3. **`0`-Token Plane B Sieve (`post_code_anti_cheat_and_wave0_sieve`):** Before spending any review tokens, run `iwish test` + `M1..M3` Dynamic Oracles + **`ContractCompilerSuite`** (`G-SPLIT-BRAIN-AND-REACHABILITY`, `G-ENTITY-SCHEMA-PARITY`, `G-API-TRIANGULATION-PARITY`, `G-HOST-SHELL-INTEGRITY`) + **`iwish qa verify-surface-parity --story <ID>`** (`G-FE-SURFACE-PARITY`: zero orphan/noop buttons, zero mock constants/charts without BE APIs) + `SUPPRESSION-MUZZLE-01` + `iwish verify static --changed` + `SentinelWatchdog`. Any deterministic contract failure loops straight back to `code-tdd`!

### Stage S4 (`plan_blind_dual_arena_review` + `story_verify_and_closeout`)
1. **Nested `subflow_ref: audit-360` (`--mode story`):**
   - **Plan-Blind R1 + Full AST Symbol-Slice Closure:** Strip `impl-plan` and `IWISH-PLAN-BLIND-STRIP` narratives while providing complete symbol/caller/callee context (`0` blind byte-size diff truncation).
   - **Opt-In Review Arena Arms (`capability_mode: arena_graft`, `capability_arms: [fast-anything, iwish-bughunter]` on `plan_blind_dual_arena_review`):** When the user has installed `EL4CTEO/fast-anything` or `Nam123321/iwish-bughunter` (from Control Plane Optional Ecosystem & MCP Repos), run untouched `fast-anything` read-only (`fast_scan --explain` / `fast_scan` / `fast_bench`) and/or `/bughunter` (`defensive` read-only `bh_surface_map` + `bh_scan_agent_and_leaks`) in parallel with `audit-360` at Stage S4a, compare and graft via `iwish arena graft --scope <story_id> --input <arm1.json> --input <arm2.json> --summary` (or `iwish arena run`), and merge verified optimization and AppSec findings into `.iwish/state/party-story-review-report.json`; strictly skip (`0ms`, zero errors) for any arm not installed.
   - **Convergence & `<= 6` Global Cap:** Filter unproven prose via `AdversarialFalsifier`, cluster sibling defects via `iwish review converge --report-file .iwish/state/audit-360-report.json --round <N> --max-rounds 4 --summary`, enforce fail-closed `iwish review adjudicate` (`ACT_ON > 0` forces `REJECTED`), lock R2+ to `Delta + 1-Hop` (`deferring out-of-scope nitpicks`), and halt via `Unified Inline Ask` (`attack_the_premise_required`) if iteration hits `6`.
2. **Nested `subflow_ref: ship-verify` + `Decision-1` Hinge 2 + Reflection Closeout (`reflect` / `self-evolve`):** Run read-only Live Browser/API QA (`G-QA-01..09` + `G-FE-SURFACE-PARITY` via `iwish qa run` + **Decision-1 Hinge 2 `iwish eval-rubric hinge --hinge-stage live_outcome`** passing real built `ui_text_samples` + keyframes against `skipped_skills` to catch Spec-Reality Gaps and UI `false_skip` — `Explain-or-Run` never permits skipping `/party-mode` adversarial review or passing empty UI samples/screenshots on UI stories), then `iwish qa closeout`. Trigger `reflect` (`post_story_reflect_policy`) and `self-evolve` (plus `iwish eval calibrate-rubrics` on post-epic calibration) when `hit_count >= 3` / KPI anomalies fire, log decisions via `audit-trail`, and respect `parent_context` (`defer_hub_promotion: true`, `skip_pr_creation: true` inside parallel `build-epic` waves).

## 3. Point-of-Need References
- [ScopeAndSpokeClassifier, M1..M4 Vertical-Slice Lock & Plan-Blind RCP v1 Rubric](references/plan-blind-rcp-v1-rubric.md)
