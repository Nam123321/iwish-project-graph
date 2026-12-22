---
name: build-epic
version: "2.9.0"
category: core-sdlc
aliases: []
binds_flow: build-epic
control_mode: outer_wall_free_loop
default_hitl_profile: milestone
composes_skills:
  - epic-sync
  - build-story
  - audit-360
  - audit-codebase-drift
  - blast-radius
  - code-tdd
  - optimize-loop
  - reflect
  - self-evolve
  - devops-ci
description: "Orchestrates multi-story epic waves, merge convergence, and retro into receipt artifacts. Use when delivering an epic. For one story use build-story."
outputs:
  - specs/ROADMAP.md
  - .iwish/state/roadmap-lock.json
  - .iwish/state/epics/readiness-report.md
  - .iwish/state/epics/retrospective.md
references:
  - references/sprint-parallelism-and-retro-rubric.md
---

# Top-Level Composite Epic Orchestrator: `/build-epic` (`E0 -> E3`)

## 1. Primary Goal
Deliver a complete multi-Story Epic across conflict-free Sprint waves (`Sprint 1..K`) — isolating parallel Story execution before dispatch, merging Story deltas deterministically onto the `8` Macro Hubs, auditing cross-story seams via `/audit-360 --mode epic`, and closing out PR/CI gates via `/devops-ci`.
- **Option 5 Thin-Kernel Flow & `Explain-or-Run`:** Start with `iwish preflight --skill build-epic --epic <EPIC_ID>` (`<= 1,024B`, `0` `.cursor.json` writes), run Sprint waves with concise `mode:return-to-caller` worker receipts (record 1-line `skip_rationale` in `skipped_skills` for any skipped skill), and seal Epic closeout via `iwish closeout --epic <EPIC_ID>` (verifies child story closeout receipts + `roadmap-lock.json` and writes `<EPIC_ID>/closeout.<git_tree_sha>.json`). Legacy `iwish brief build-epic --track-cursor` / `--wave next` remains supported when needed.

```mermaid
flowchart TD
    E0["E0: epic-sync + Plane B Sprint DAG\n(MUST-ASK Bindings + USER_CONFIRMED epic.md)"] --> E1["E1: Pre-Wave Hydration -> subflow_ref build-story\n(4-Point Pre-Check + defer_hub_promotion: true\n-> git merge-tree -> hub-sync.lock)"]
    E1 --> E2A["E2a: subflow_ref audit-360 (--mode epic)\n(7-Pillar Audit + 4 Contract Compilers)"]
    E2A --> E2B["E2b: Mode A Seam Convergence (code-tdd <= 2)\n(0-Iter Fast-Path + preview-fe / viz-spec)"]
    E2B --> E25["E2.5: Mode B Opt-In (--optimize)\n(optimize-loop autoresearch_metric_hillclimb)"]
    E25 --> E3["E3: Plane B Retro & Lessons + subflow_ref devops-ci\n(retrospective.md + 2-Strike watch-pr + Wave Unblock)"]
```

## 2. Stage-by-Stage Execution Spine (`.iwish/flows/build-epic.yaml`)

1. **Stage E0 (`epic_readiness_and_sprint_schedule`):**
   - Plane B runs `JITBindingResolver.verify_project_bindings_gate("build-epic")` (`iwish bindings check`, `< 5ms` once configured; validates `pr_github_gate`, `hitl_profile`, `native_parallel_dispatch`, `post_epic_retro_and_evolve_policy`, `arena_policy`, and Gate 69 CI verification readiness via `setup-verification`) while surfacing 4-Pool companion skills (including native harness / external CLI skills via `MODE_3_HYBRID`).
   - Run `epic-sync` (`epic-plan --mode confirm`) to **Deepen-in-Place** the Planning phase's Build-Ready `epic.md` and `story.md` blueprints (`status: draft`) against live code/Hubs and re-verify `WCS` + Structural Triggers (`iwish roadmap split-story` / `split-epic` escape hatch with HITL confirmation if hidden complexity triggers fire) before confirming `epic.md` (`USER_CONFIRMED`, readiness report at `.iwish/state/epics/<epic_id>/readiness-report.md`), then compute `Sprint 1..K` lanes via `RoadmapSchedulerEngine`.

2. **Stage E1 (`sprint_wave_guarded_dispatch` — Pre-Wave Isolation -> `subflow_ref: build-story` -> Post-Wave Merge):**
   - **Plane B Pre-Wave Hydration First (`0` Parallel Race Condition):** Before spawning any Story worker, `WorktreeCoordinator.check_parallel_story_readiness()` verifies isolation availability, disjoint `target_files` & DB `OWNS/MUTATES` write-sets, `4 * N` free non-prohibited ports in `[14000, 48999]`, and provider cooldowns — hydrating isolated workspaces (`native_isolated_workspace -> plane_b_git_worktree -> sequential_in_place`) **before** `build-story` starts.
   - **Guarded `build-story` Wave:** Pass `defer_hub_promotion: true` and `skip_pr_creation: (checkpoint_rule != "per_story")` so parallel Stories never collide on Macro Hubs.
   - **Plane B Post-Wave Merge & Hub Promotion:** Verify clean 3-way merge (`git merge-tree --write-tree`) + `SentinelWatchdog`, then promote merged Story deltas sequentially under `.iwish/state/hub-sync.lock` (`PROMOTED_TO_HUB`).

3. **Stage E2 (`epic_post_merge_horizontal_audit` + `epic_horizontal_convergence_loop`):**
   - Run nested **`subflow_ref: audit-360`** (`--mode epic`) across the merged Epic branch (`4 Contract Compilers` + cross-story integration tests). Whenever `step_overrides` (`arena_arms: [cli:*]`) or `cli_stage_bindings.post_code_review` configures an external CLI (e.g. `codex`), dispatch `iwish cli stage-run --stage post_code_review --verifier <cli> --prompt "..."` in parallel with `iw-auditor` and retain `.iwish/receipts/delegated-*.receipt.json`.
   - **Opt-In Review Arena Arms (`capability_mode: arena_graft`, `capability_arms: [fast-anything, iwish-bughunter]` on `epic_post_merge_horizontal_audit`):** ONLY when the user has installed `EL4CTEO/fast-anything` or `Nam123321/iwish-bughunter`, run `fast-anything` (read-only sanitized hot-path check) and/or `/bughunter` (`defensive` read-only cross-story auth, IDOR, and secret hygiene audit) in parallel with Epic-wide `audit-360`, adjudicate/graft via `iwish arena graft --scope <epic_id> --input <arm1.json> --input <arm2.json> --summary` (or `iwish arena run`), and merge verified findings into the Epic review report (`0ms` skip when uninstalled; never mutates `src/` during audit).
   - **Mode A (`0`-Iteration Fast-Path Default):** Skip in `0ms` when `audit-360`, `iwish verify static --changed`, and integration tests are clean; otherwise apply surgical cross-story seam fixes via **`code-tdd`** (`max_iterations: 2`, `stall_streak_limit: 1`, **forbidding recursive `build-story` rebuilds**).
   - Synchronize Derived Visual Artifacts (`preview-fe` -> `iwish viz design`, `specs/design/mounted-stories.json` + `specs/design/visuals/design-system-and-portals.html`, and conditional `viz-spec` -> `iwish viz arch` when architecture/ADR deltas merged) and verify via `iwish viz verify --all --strict-browser` **once** post-merge.
   - **Stage E2.5 (Opt-In `--optimize`):** Skipped in `0ms` unless `--optimize` or `epic_metric_rubric` is active (`optimize-loop` `autoresearch_metric_hillclimb`, `max_iterations: 4`).
   - **Auto-Triggered Standalone ARTEX Hook (`.iwish/artex.yaml` `hook_points.wave_end`):** When `.iwish/artex.yaml` exists with `enabled: true` and `hook_points.wave_end: true` (enforcing `wave_end_mode: diff_scoped_routes`), automatically hand off to `/artex-verify` (`trigger_point=wave_end`) after horizontal merge audit with mandatory SOW HITL confirmation (`0ms` skip when absent/disabled).

4. **Stage E3 (`epic_pr_gate_and_roadmap_unblock` — `/reflect` + `/self-evolve` + `subflow_ref: devops-ci`):**
   - Run **`reflect`** (`/retro`) + `iwish evolve harvest-trace --kpi` across all epic Story receipts, defects, and `.iwish/state/decisions.tsv` (`audit-trail`) to write `.iwish/state/epics/<epic_id>/retrospective.md` (`>= 0.80` admission into `.iwish/memory/`), then trigger **`self-evolve`** when recurring epic patterns (`hit_count >= 3`) or trace KPI regressions fire.
   - Delegate PR creation and bounded `babysit-pr` verification to **`devops-ci`**, stamp `epic.md` `status: completed`, and run `iwish closeout --epic <EPIC_ID>` (emits HMAC-signed `.iwish/receipts/<EPIC_ID>/closeout.<git_tree_sha>.json` + `<EPIC_ID>.receipt.json` and unblocks downstream DAG epics via `RoadmapSchedulerEngine.complete_epic_and_unblock()`).

## 3. Point-of-Need References
- [Sprint Parallelism, Deferred Hub Promotion & Closed-Loop Retro Rubric](references/sprint-parallelism-and-retro-rubric.md)
