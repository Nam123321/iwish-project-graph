# Guarded Sprint Parallelism, Deferred Hub Promotion & Closed-Loop Retrospective Rubric (`build-epic`)

## 1. Pre-Flight `JITBindingResolver.verify_project_bindings_gate()` Matrix

Before Node 0 (`epic_readiness_and_sprint_schedule`) dispatches any agent or mutates Epic state, `JITBindingResolver.verify_project_bindings_gate(scope="build-epic", active_story_meta=..., prompt_overrides=...)` evaluates the two-tier project execution bindings contract:

| Policy Tier | Binding Key(s) | Pre-Node-0 Enforcement Behavior |
| :--- | :--- | :--- |
| **Tier 1 (`MUST-ASK`)** | `pr_github_gate.checkpoint_rule`, `sprint_parallelism.mode`, `orchestration_driver`, `hitl_autonomy_preset` | When `dev_execution_bindings.configured == false`, halts cleanly before Node 0 with `status: MUST_ASK_REQUIRED` and presents a ranked `Unified Inline Ask` (`(Recommended)` option first + detailed file review pause option). Once persisted via `persist_project_bindings_selection()`, subsequent runs pass in `< 5ms`. |
| **Tier 1B (`Conditional MUST-ASK`)** | `design_tool_binding.active_provider`, `cli_stage_bindings` | Prompts for `design_tool_binding.active_provider` when an Epic/Sprint contains UI stories (`portal_id != "none"`) and neither `iwish.config.yaml` nor `.iwish/design-platform.yaml` has locked a provider (or multiple design tools are detected without a primary). Prompts for `cli_stage_bindings` (`5` stages) when `orchestration_driver == "delegated_cli_fleet"` and at least `2` external CLIs are installed in `.iwish/tooling-registry.yaml:external_agent_clis`. |
| **Tier 2 (`DEFAULT`)** | `draft_pr_by_default: true`, `worktree_cleanup_policy: "archive_patch_then_prune"`, `max_parallel_stories: 3`, `default_external_cli: "native_harness"`, `browser_qa_driver: "auto"`, `qa_evidence_retention_days: 7` | Applied deterministically with zero user interruption unless overridden via CLI flags, `epic_overrides`, or transient natural-language prompt directives. |

### 4-Tier Precedence Hierarchy (Zero Config Pollution)
1. **Transient Prompt Override (`event_override` in `.iwish/state/runs/<run_id>.json`):** Parsed via `parse_transient_prompt_overrides()` from flags (`--sequential`, `--optimize`, `--pr-per-story`, `--pr-manual`, `--single-session`, `--autonomous`) or natural-language phrasing; never mutates `.iwish/bindings.yaml` on disk.
2. **Persistent Epic Override (`dev_execution_bindings.epic_overrides[<epic_id>]`):** Scoped per Epic when explicitly requested by the user.
3. **Project Default (`dev_execution_bindings` in `.iwish/bindings.yaml`):** Confirmed once per repository.
4. **Canonical System Defaults:** Safe Native-First defaults (`native_harness`, `auto_native_first`, `co_pilot_gates`).

---

## 2. 4-Point Deterministic Parallel Sprint Pre-Check (`WorktreeCoordinator.check_parallel_story_readiness`)

At the start of each Sprint `1..K` in Node 1 (`sprint_wave_guarded_dispatch`), `WorktreeCoordinator.check_parallel_story_readiness()` evaluates all candidate Stories scheduled in that Sprint:

| Check ID | Invariant Verified | Failure / Constraint Handling (Graceful Degradation, Zero Crash) |
| :--- | :--- | :--- |
| **Check 1: Isolation Availability** | Active harness supports `native_isolated_workspace` (via `.iwish/harness-profile.yaml` `native_parallel_execution` / isolated spawn tool) or repository supports `plane_b_git_worktree`. | Walks the 3-tier fallback chain `native_isolated_workspace -> plane_b_git_worktree -> sequential_in_place`. |
| **Check 2: Disjoint `target_files` & Disjoint DB Write-Set** | `0` shared `target_files`, `0` shared mutating database tables/entities (`OWNS` / `MUTATES` DDR claims), and `0` concurrent database schema migrations (`has_migration`). Shared `READS` claims are permitted. | Partitions conflicting Stories via deterministic graph coloring into sequential `sub_waves` within the Sprint instead of aborting. |
| **Check 3: Dynamic Port Pool Capacity** | Verifies `4 * N` unbound, non-prohibited TCP ports in `[14000, 48999]` (`0` prohibited ports from `iwish.config.yaml` and `.iwish/tooling-registry.yaml`). | Clamps `effective_max_parallel_stories` to `verified_free_port_count // 4`, falling back to `sequential_in_place` when fewer than `2` full 4-port bundles are available. |
| **Check 4: Provider Quota & `429` Cooldown Health** | Inspects `.iwish/state/cli-cooldowns.json` for active HTTP `429` rate-limit cooldown windows. | Degrades gracefully to `sequential_in_place` (`1` Story at a time) until provider cooldowns clear. |

---

## 3. Safeguard `E2` (`defer_hub_promotion`) & Post-Merge Sequential Promotion

Concurrent Story branches mutating `specs/DATA_AND_API.md`, `specs/DESIGN.md`, `specs/ARCHITECTURE.md`, or `specs/index.yaml` simultaneously would trigger Git merge conflicts across sibling worktrees. Safeguard `E2` eliminates this class of collision:

1. **Isolated Story Execution (`defer_hub_promotion: true`):**
   - Each parallel Sprint branch passes `defer_hub_promotion: true` and `skip_pr_creation: true` (unless `pr_github_gate.checkpoint_rule == "per_story"`) in `parent_context` to `build-story`.
   - Inside its isolated workspace, `build-story` authors code, tests, and Story-local delta specs (`story.md` + optional delta spokes) without touching root Macro Hubs.
2. **In-Memory 3-Way Merge Verification:**
   - As each sub-wave finishes, the Epic coordinator verifies clean tree convergence via `git merge-tree --write-tree` (`iwish worktree merge`) and replays `SentinelWatchdog` transaction-boundary checks (`G-SENTINEL-PROOF-OF-WATCH`).
3. **Serialized Hub Promotion Under `hub-sync.lock`:**
   - Once Story branches merge cleanly onto the Epic branch, `WorktreeCoordinator.run_post_merge_deferred_hub_promotion()` acquires exclusive POSIX file lock `.iwish/state/hub-sync.lock` and promotes each Story's delta anchors sequentially to Macro Hubs (`promote_story_deltas_to_hubs()` + `PROMOTED_TO_HUB` tombstone compaction).

---

## 4. Dual-Mode Post-Merge `optimize-loop` Contract (Node 2 Mode A vs. Node 2.5 Mode B)

| Dimension | Node 2 — Mode A (`epic_horizontal_convergence`) | Node 2.5 — Mode B (`autoresearch_metric_hillclimb`) |
| :--- | :--- | :--- |
| **Activation** | **Default ON** after all Sprint waves merge onto the Epic branch. | **Opt-In ONLY** (`--optimize` flag or `epic_metric_rubric` declared in `epic.md`); `0ms` skip otherwise. |
| **Fast-Path** | **`0` iterations / `0` LLM tokens** when cross-story integration tests, `audit-codebase-drift`, and `simulate-user` pass on the post-merge baseline. | Immediate pass-through when opt-in flag/rubric is absent. |
| **Loop Budget** | `preset: epic_horizontal_convergence` (`max_iterations: 2`, `stall_streak_limit: 1`, isolated `.worktrees/loop-epic-conv-*`). | `preset: autoresearch_metric_hillclimb` (`max_iterations: 4`, `stall_streak_limit: 2`, `KEEP` / `DISCARD` ratcheting). |
| **Scope & Recursion Ban** | **Surgical cross-story seam patches ONLY** (DTO adapters, shared route wiring, contract alignment). **Zero recursion into `build-story` or `plan-safe` (`ERR_FLOW_CYCLE_DETECTED` guard).** | Quantitative latency, throughput, bundle-size, or rubric score hillclimbing guarded by full Epic regression suite (`guard_regressions == 0`). |

---

## 5. Closed-Loop Retrospective & Clean `specs/` Placement (`Node 3`)

1. **Zero `_process/` Clutter in `specs/` (`G-ARTIFACT-PLACEMENT`):**
   - Epic readiness reports live at `.iwish/state/epics/<epic_id>/readiness-report.md`.
   - Closed-loop Epic retrospectives live at `.iwish/state/epics/<epic_id>/retrospective.md`.
   - Inside `specs/epics/<vs>/<epic>/`, only canonical `epic.md` (and Story slices) reside.
2. **Retrospective Minimum Baseline (`>= 5` Structured Sections):**
   - Sprint Execution Telemetry (planned vs. actual sub-waves, 4-point pre-check fallbacks, merge cleanliness).
   - Cross-Story Seam & Drift Findings (issues caught in Node 2a / Node 2 Mode A).
   - FMEA Risk Closure Ledger & Residual Debt Carried Forward.
   - Distilled Reusable Heuristics routed to `reflect` (`.iwish/memory/`).
   - Downstream Wave Readiness & Unblocked Epics Summary.
3. **Delivery & Unblock Sequence:**
   - Invoke `devops-ci` (`subflow_ref: devops-ci`) to execute Epic-level `pr_github_gate` (`per_epic` / `per_epic_sprint` with `draft_pr_by_default: true`, `require_hitl_confirm_before_pr: true`, and Tier-Major `2-Strike watch-pr`) and archive/prune Sprint worktrees (`archive_patch_then_prune`).
   - Update `epic.md` frontmatter `status: completed`, emit consolidated `.iwish/receipts/<epic_id>.receipt.json`, and invoke `RoadmapSchedulerEngine.complete_epic_and_unblock()` to unlock downstream Epics in `.iwish/state/roadmap-lock.json` and `specs/ROADMAP.md`.
