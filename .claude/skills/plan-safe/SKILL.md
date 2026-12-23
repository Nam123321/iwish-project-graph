---
name: plan-safe
version: "2.9.0"
category: quality-and-verification
aliases:
  - plan-proven-safe
  - proven-safe
  - plan
binds_flow: plan-proven-safe
control_mode: causal_dag_artifact
default_hitl_profile: milestone
composes_skills:
  - simulate-user
  - party-mode
description: "Validates pre-code Story plans via target-file reads, Slot 4 lessons, FMEA, and Gate 3A contracts. Use when hardening plans before coding. For delivery use build-story."
do_not_use_when:
  - "Executing full Story implementation from specification through TDD code and QA (use build-story)"
outputs:
  - .iwish/state/scratch/simulate-user-report.md
  - .iwish/state/plans/<story_id>.impl-plan.json
  - .iwish/state/plans/<story_id>.seam-lock.json
  - .iwish/receipts/latest.acceptance.json
references:
  - references/fmea-8pillar-and-runtime-realism-rubric.md
---

# Proven-Safe Pre-Code Implementation Planning (`plan-safe`)

## 1. Primary Goal
Prove an implementation plan is grounded in the real codebase, free of config/seam contradictions, stress-tested proportionally to `risk_tier`, and explicitly approved by the user (`Gate 3A`) before mutating production source code.
- **Option 5 Thin-Kernel Flow & `Explain-or-Run`:** Start with `iwish preflight --skill plan-safe --story <ID>` (`<= 1,024B`, `0` `.cursor.json` writes), require concise `mode:return-to-caller` challenger/scout receipts (record 1-line `skip_rationale` in `skipped_skills` for any skipped skill), and seal Gate 1 via `iwish lock-plan --story <ID>` (verifies `planning.approve_impl_plan` + `roadmap-lock.json`, compiles `.seam-lock.json`, stamps `lock-plan.<git_tree_sha>.json`). Legacy `iwish brief plan-safe --track-cursor` / `--wave next` remains available.

## 2. Execution Spine (`.iwish/flows/plan-proven-safe.yaml`)

1. **Node 1 (`static_and_sentinel_verification` — `0`-Token Plane B Gate):**
   - Plane B verifies stack/colocation parity against `iwish.config.yaml`, `< 50ms` `iwish radar check` advisories (`ACT_NOW`/CRITICAL CVEs & `CHALLENGE_ASSUMPTIONS` proposals), `.iwish/adversarial-profile.yaml` freshness, `.iwish/state/unknowns-ledger.yaml` (`RPN >= 150` blockers), sealed evaluation lock integrity, and Sentinel boundaries (`0` pre-code LLM subagents spawned).

2. **Node 2 (`multi_persona_ux_simulation` — Conditional Standalone `READ_ONLY_SCOUT`):**
   - Skipped in `0ms` when `portal_id == "none"` or when fresh within the current SHA from `build-story` Stage S1. When run standalone on UI/CLI/workbench surfaces, writes `>= 3` friction findings (`SIM-F01..N`) to `.iwish/state/scratch/simulate-user-report.md` (`0` direct `specs/**` writes).

3. **Node 3 (`bounded_refinement_loop` — Grounded Plan, Slot 4 Lessons, 4-Question Checkpoint & `M1` SHA-256 Sealed Probes):**
   - **Risk-Tier Fast-Path & `pstack` Uncertainty Rule:** When `risk_tier == 1` (`single_file_story`, `CS <= 2`), bypass heavy `unknowns`/`arena`/`formal-verify` ceremony and execute crisp target-file reads + `M1` probes + single Cross-Family Challenger. When `risk_tier >= 2`, close open `RPN >= 150` items via `unknowns` and resolve competing architectural/algorithm forks via `arena` before locking the plan. Regardless of tier, when `confidence < 0.75` across `>= 2` viable technical options (`auto_arena_on_uncertainty: true`), propose `/arena` (production) or `/prototype-spike` (throwaway UI/feasibility) via `Unified Inline Ask`.
   - Read `story.md`, all active `required_spokes` (`data-spec.md`, `ui-spec.md`), `specs/DATA_AND_API.md`, `.iwish/adversarial-profile.yaml`, `>= 80%` of cited existing `target_files`, and **CGC Slot 4 `Reasoning Lessons`** (`.iwish/memory/lessons-ledger.jsonl`). Run read-only **`iwish nav --map overview --json`** + **`iwish nav --map alerts --json`** (and `--map path --from-node ... --to-node ... --json` on cross-layer changes) to inspect real 4-layer seams, stubs, and drift before locking file boundaries.
   - Author/refine `story.md §4` (`single_file_story`, inside `IWISH-PLAN-BLIND-STRIP`) or `<story_dir>/impl-plan.md` (`conditional_delta_spokes`) using the matching archetype (`WEB_SAAS_RLS | CLI_AND_COMPILER_LOCKING | OFFLINE_WORKBENCH_FILE_PROTOCOL`) and trace the **5-Rung `blast-radius`**.
   - **Zero-Decision Handoff Rule & 4-Question Throughput Checkpoint (Before Locking Plan):** Verify (1) all `required_spokes` (`data-spec.md`/`ui-spec.md`) are read and reconciled, (2) cited `target_files` & symbols exist in real code, (3) `RPN >= 150` unknowns and architectural forks are resolved (`unknowns` / `arena`) leaving **`0` unresolved architectural, schema, API, or file-placement decisions** for the downstream builder, and (4) `M1` probes + `ADP-01..14` pathology checks match `.iwish/adversarial-profile.yaml`.
   - Synthesize **`M1` `ContractProbeGenerator`** black-box probes under `tests/eval/sealed/probes/` sealed via **SHA-256 manifest** (`.iwish/state/eval-locks.json`, `0o644` default for clean worktree lifecycle; opt-in `posix_readonly=True` for `0o444`) + `ADP-10` Config/Seed Satisfiability checks (`defaults >= min_floors`). Auto-trigger `preview-fe` whenever `portal_id != "none"` and Story has UI delta (`ui_spec_present == true` or `story_has_ui_delta == true`); trigger `viz-spec` on net-new `[@adr:*]` or phasing deltas (Derived Visual Artifacts, never SSOT).

4. **Node 4 (`adversarial_party_and_acceptance_gate` — Risk-Adaptive Arena Challenge & Bounded Plan Self-Healing Loop):**
   - **Arena & Canonical CLI Dispatch:** Score 8-Pillar FMEA (`Pre-RPN -> Post-RPN <= 100`) and run Plan-Blind R1 challenge via `party-mode` grounded in `.iwish/adversarial-profile.yaml` and `ADP-01..14` (`risk_tier == 1`: single Cross-Family Challenger; `risk_tier >= 2` or Console `arena_arms`: dispatch external CLI arms via **`iwish cli stage-run --stage pre_code_review`** / **`adversarial_challenge`** — never raw shell ad-hoc `codex exec` — then synthesize `Consensus / Complementary / Contradictions` via **`iwish review adjudicate`**; `risk_tier == 3`: attach `formal-verify`; `milestone_pause: false`).
   - **Bounded Plan Remediation & Delta R2 Loop (`<= 3` Cycles + Circuit Breaker):** Whenever challengers uncover `ACT_ON`/FMEA blockers, group same-root-cause plan gaps into 1 surgical update batch, patch the plan, and re-run Delta R2 challenge + verification. Halt with `Unified Inline Ask` if **`same_area_churn`** occurs or unresolved blockers remain after **Cycle 3** before entering Gate 3A.

5. **Node 5 (`plan_approval_gate` — Non-Bypassable `Gate 3A` & Sharded Contract Compilation):**
   - **Pre-Code Visual Schema-Diff & 6-Check DB Scrutiny (Mandatory When Touching DB Schemas/Migrations):** Whenever the Story modifies `prisma/`, `migrations/`, `*.sql`, `drizzle`, or `alembic` schemas (high `Expected Pain` 1-Way Door), present a concise visual diff (`Mermaid erDiagram` diff or `As-Is | To-Be | Breaking Risk` table) BEFORE `Gate 3A` approval verifying: (1) zero-downtime lock safety (`CONCURRENTLY`, `NOT VALID`, default on `NOT NULL`; delegated to `squawk`/`atlas` when installed), (2) 3-phase Expand-and-Contract split for destructive DDL, (3) tenant-first composite index alignment for hot queries, (4) DB-level invariants (`CHECK`, partial `UNIQUE ... WHERE deleted_at IS NULL` for soft-deletes), (5) `ON DELETE` cascade blast-radius audit, and (6) explicit `ops.destructive_migration` user confirmation.
   - Verify `base_git_head_sha` freshness, `>= 80%` target-file read floor (`--dry-run` zero disk writes), and **Decision-1 Hinge 1 (`iwish eval-rubric hinge --hinge-stage pre_build --cs <N>`)** when `CS >= 3` or adding new UI/Arch seams (`0` tokens on `CS <= 2`). Pause at `planning.approve_impl_plan` via `Unified Inline Ask` (`(Recommended)` first, `"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt"` / `"Pause so I can read the detailed file first"`, and Manual Input), then run `iwish lock-plan --story <ID>` (calls `iwish plan compile-contracts` and stamps HMAC-signed `.iwish/receipts/<ID>/lock-plan.<git_tree_sha>.json`).

## 3. Point-of-Need References
- [8-Pillar Quantitative FMEA & 7-Dimension Runtime Realism Rubric](references/fmea-8pillar-and-runtime-realism-rubric.md)
