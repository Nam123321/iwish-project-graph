---
name: build-story
version: "2.9.0"
category: sdlc-execution
binds_flow: build-story
control_mode: outer_wall_free_loop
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

- **Pre-Flight Runtime Bindings & 4-Pool JIT Skill Discovery (`0` LLM Tokens):** Run `iwish bindings check` to validate project bindings (`planning_cli`, `coding_engine_cli`, `review_cli_mode`, `hitl_profile`, `pr_github_gate`, `worktree_cleanup_policy`, `arena_policy`, `optimize_loop_policy`, `post_story_reflect_policy`, `post_approve_retention_days`, `native_skill_composition_mode`), check verification readiness (`setup-verification`), and surface companion skills plus decision telemetry (`iwish trail append`).
- **Option 5 Thin-Kernel Flow (`<= 4` Ceremony Calls) & `Explain-or-Run`:** Start with `iwish preflight --skill build-story --story <ID>` (`<= 1,024B`, `0` `.cursor.json` writes), run your native inner loop freely, and seal the 3 deterministic transaction gates (`iwish lock-plan --story <ID>` -> `iwish verify all --story <ID>` -> `iwish closeout --story <ID>`). Legacy wave-stepped `iwish brief build-story --track-cursor` / `--wave next` remains supported when explicit cursor stepping is needed; always keep concise `mode:return-to-caller` subagent receipts and record a 1-line `skip_rationale` in `skipped_skills` for any skipped skill.

```mermaid
flowchart LR
    S1["S1: Adaptive Spec\n(spec-story + conditional spokes\n--up-to-spec clean halt)"] --> S2["S2: subflow_ref plan-proven-safe\n(M1 Probes + Gate 3A)"]
    S2 --> S3["S3: code-tdd + 0-Token Sieve\n(RED->GREEN + 4 Contract Compilers\n+ 1x post-green preview-fe)"]
    S3 --> S4A["S4a: subflow_ref audit-360\n(Plan-Blind R1 + Clustered R2+\n<= 6 global loop cap)"]
    S4A --> S4B["S4b: subflow_ref ship-verify\n(Live Browser/API QA + Hub Sync)"]
```

## 2. Four-Stage Execution Spine (`.iwish/flows/build-story.yaml`)

### Stage S1 (`spec_and_design_readiness_wave` — Skipped `0ms` if `story.md` Ready & Fresh SHA)
1. **`spec-story`:** **Deepen-in-Place** `story.md` (`status: draft`) with testable EARS ACs + YAML `oracle:` blocks, a **Surface Contract (`Actions + Data Widgets -> [@api:*]` & `terminal_state`)** for UI stories, inline `§3.1/3.2` deltas, and `§4` inside `IWISH-PLAN-BLIND-STRIP`, classifying scope via `iwish plan classify-scope --apply`. **Escape Hatch (`SPLIT_REQUIRED`):** if deepening reveals hidden structural bloat, HALT S1, propose split options via `Unified Inline Ask`, run `iwish roadmap split-story`, and reschedule before S2.
2. **Conditional Delta Spokes (`G-MICRO-SPEC-DELTA-ONLY`):** Invoke `data-contract` or `design-portal-workbench` (`ui-design`) + `simulate-user` (`G-SIM-REQUIRED`) ONLY when scope classification triggers them (skip cleanly when `portal_id == "none"`). Stop here when `--up-to-spec` (`/spec-slice`) is passed.

### Stage S2 (`proven_safe_planning` — `subflow_ref: plan-proven-safe`)
1. Run nested `plan-safe` (`skip_if_fresh_within_sha: true`): inspect `>= 80%` cited `target_files`, consult Slot 4 `Reasoning Lessons`, seal `M1` black-box probes (`0o644` default), pause at Mandatory **`Gate 3A` (`planning.approve_impl_plan`)**, and compile `.iwish/state/plans/<story_id>.impl-plan.json` via `iwish plan compile-contracts` (0-LLM deterministic pre-build checks enforce `DEV_JARGON_TOKENS` and UI skip validity cleanly). **Agent Judgment (`CS <= 2` Suggestion):** For isolated `CS <= 2` slices touching no shared API/DB seams, concise inline plan notes in `story.md §4` suffice; for `CS >= 3` or cross-module seams, generate `active.seam-lock.json`. Outer verification walls always stay mandatory; set `status: in_progress`.

### Stage S3 (`hermetic_tdd_and_code_implementation` + `post_code_anti_cheat_and_wave0_sieve`)
1. **Plane B 5-Slot CGC Pre-Hook (`0` LLM Subagent):** Automatically inject `.impl-plan.json` (Control Plane) + Macro Hubs/ACs (Slot 3) + Slot 4 `Reasoning Lessons`.
2. **Vertical-Slice TDD (`code-tdd` / External CLI Capsule):** When `coding_engine_cli == native`, execute `code-tdd` (`RED -> GREEN` unmocked internal seams). When delegated to an External CLI (`omp`, `pi`, `claude`, `codex`, `agy`), pass `.impl-plan.json` + Slot 4 lessons through the bounded runner while keeping independent Plane B test/gate verification. For UI stories (`portal_id != "none"`): **Sibling-Tab Grounding** is required — read 1–2 existing sibling views in the same feature folder and inspect `.iwish/stack-profile.yaml` (`ui_profile.css_tokens`, `ui_profile.semantic_classes`) before authoring components, verify Dark Mode native control styling (`accent-color`), and finish with 1 post-green `preview-fe` sync (refreshing `specs/design/mounted-stories.json` while treating visual workbenches strictly as `Derived Visual Artifact`, never SSOT).
3. **`0`-Token Plane B Sieve & Pre-R1 Reachability Gate (`post_code_anti_cheat_and_wave0_sieve`):** Run `iwish test --changed` (preferring `iwish test --changed` / `iwish test --workers auto` over raw runner invocations so test telemetry and sharding stay captured in Plane B) + `M1..M3` Dynamic Oracles + static contract parity (`iwish qa verify-surface-parity --story <ID>`, zero orphan/noop buttons or mock constants) + `iwish verify static --changed` (catching `REACH-NEW-EXPORT-NO-PROD-CALLER`, `SQL-RAW-COLUMN-PARITY`, `AUTH-HOOK-PRECEDENCE` BEFORE Wave 5 audit tokens are spent) + Sentinel checks. Any deterministic failure loops straight back to `code-tdd`.

### Stage S4 (`plan_blind_dual_arena_review` + `story_verify_and_closeout`)
1. **Nested `subflow_ref: audit-360` (`--mode story` — Parallel Dual-Track Wave 1):**
   - **Plan-Blind R1 + AST Symbol Closure:** Strip `impl-plan` and `IWISH-PLAN-BLIND-STRIP` narratives while giving complete caller/callee context (`0` blind diff truncation). Dispatch `code-review` + `party-mode` (`risk_tier >= 2`) + any configured external CLI (`cli_stage_bindings.post_code_review`) + active `parallel_review_when_installed` challengers concurrently in 1 turn BEFORE editing code.
   - **Root-Cause Batch Fix & Fresh-Auditor Cap:** Group findings by root cause, write failing regression tests for `CRITICAL`/`HIGH` defects before R2, and never reuse the same auditor conversation >2 rounds (R3 spawns a fresh auditor under Hard Triage Freeze). Converge via `iwish review converge --report-file .iwish/state/audit-360-report.json --round <N> --max-rounds 4 --summary --auditor-id <auditor_conv_id>` (auto-signing `.iwish/receipts/latest.audit-360.receipt.json`; builder never fabricates `adp_14_attestation`).
2. **Nested `subflow_ref: ship-verify` + Closeout (`iwish closeout`):** Run read-only Live QA (`iwish qa run --story <ID> --base-url <URL>` compiling repo-native `@playwright/test` `tests/e2e/<story>.iwish.spec.ts` + `.har`/`.webm`/`.png`, OR `iwish qa exec --id <STORY_ID> --package --cmd "<cmd>"` Non-UI Fast-Path when `portal_id: none` — for a genuinely backend-only delta on a UI-portal story, pass `--non-ui-rationale "<>=12-char reason>"` or declare `ui_change_required: false` in `story.md`) -> `iwish qa closeout` / `iwish closeout --story <ID>` (verifies Dual-Arm HMAC + structured transcript compliance + content-addressed `.iwish/receipts/<ID>/closeout.<git_tree_sha>.json` + `<ID>.receipt.json`). Trigger `reflect` and `self-evolve` when `hit_count >= 3` or repeating defects mark `deterministic_candidate: true`.

## 3. Point-of-Need References
- [ScopeAndSpokeClassifier, M1..M4 Vertical-Slice Lock & Plan-Blind RCP v1 Rubric](references/plan-blind-rcp-v1-rubric.md)
