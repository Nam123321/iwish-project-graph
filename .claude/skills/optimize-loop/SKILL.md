---
name: optimize-loop
version: "2.9.0"
category: verification
aliases:
  - loop-architect
  - autoresearch
description: "Runs profiling, quantitative benchmarks, and bounded hill-climbing into experiment log artifacts. Use when optimizing metrics. For code fixes use fast-patch."
standalone_parity: true
triggers:
  - /optimize-loop
  - /autoresearch
  - /loop
  - iterative metric hillclimb and tdd red green refactor loop
use_when:
  - "Running iterative single-variable hypothesis optimization (`autoresearch_metric_hillclimb`) or strict `RED -> GREEN -> REFACTOR` bug fixing (`tdd_red_green_refactor`) over `iwish_loop_run`"
  - "Guarding iterative edits with isolated Git worktree rollback, Pivot Guardian 3-retry oscillation detection, budget tracking, and independent verification"
reads_hubs:
  - iwish.config.yaml
  - specs/QUALITY_AND_RELEASE.md
mutates_hubs: []
default_tools:
  - "Native workspace read, search, edit, and Git worktree / subagent verification tools"
  - "Dual-Surface Plane B tools: `iwish_loop_run`, `iwish_verify_static_check`, `iwish_verify` (`iwish_verify_gates_run`), `iwish_context_index` (Interactive MCP first) or `iwish loop init|step|cleanup|run|status|reset-breaker`, `iwish verify static`, `iwish consult`, `iwish test` (Headless CLI parity)"
provides_contracts:
  - "file:.iwish/state/scratch/loops/<id>-experiments.md"
  - "anchor:[@loop-decision:*]"
outputs:
  - .iwish/state/scratch/loops/<id>-experiments.md
consumes_contracts:
  - "file:.iwish/runtime-governance.yaml"
  - "file:.iwish/state/unknowns-ledger.yaml"
do_not_use_when:
  - Static codebase drift, dead code, or contract violation scanning without iterative mutation (use `audit-codebase-drift`)
  - Managing sealed evaluation suites, SHA-256 chmod 444 locks, or 3-tier argv sandbox policies (use `run-eval-suite`)
  - Lateral uncoupled idea generation outside a failing/optimizable metric loop (use `diverge-idea` directly)
---

# Optimize Loop (`optimize-loop`) — Standalone Atomic Iterative Optimization & TDD Loop

`optimize-loop` executes deterministic, reversible iterative improvements as a **Standalone Atomic Skill (`is_composite: false`)** over `iwish_loop_run` (`iwish loop`). It unifies autonomous metric hill-climbing (`autoresearch`), strict `RED -> GREEN -> REFACTOR` engineering, budget & triage discipline, anti-oscillation Pivot Guardian triggers, and independent clean-worktree verification into one atomic state machine.

## Core Execution & Standalone-First Parity
- **Standalone-First Parity:** Executable directly on any target metric, failing test, or codebase issue without requiring an enclosing Flow or `plan-proven-safe.yaml` pipeline. When `.iwish/runtime-governance.yaml` or `.iwish/state/unknowns-ledger.yaml` is absent, fall back to a local baseline test/benchmark command in an isolated worktree, use default governance floors (`>= 3` identical-file retries before circuit-breaker trigger, `80%` soft budget warning / `100%` hard escalation), and record missing inputs under `degraded_inputs`.
- **8-State Autonomous Machine (`iwish_loop_run`):** Transitions strictly through `BASELINE` -> `PLAN_HYPOTHESIS` -> `MUTATE` -> `EVAL` -> `GUARD` -> `DECIDE` -> `LOG` -> `REPEAT_OR_EXIT` with mandatory isolated Git worktree rollback (`keep` on verified improvement, `discard` / worktree restore on regression or guard failure).
- **One-Variable Hypothesis Isolation:** Every loop iteration MUST mutate a single cohesive hypothesis/variable (never bundle unrelated refactors alongside a metric or bug fix) so cause-and-effect remains falsifiable in the Experiment Ledger.
- **Mandatory `RED -> GREEN -> REFACTOR` Proof:** For bug fixes and feature behaviors, execute and log the failing `RED` output (capturing concrete `AssertionError` / failing exit signal) BEFORE authoring production edits, reach verified `GREEN` on minimal code, then optionally `REFACTOR` under re-verified `GREEN`.
- **Anti-Goodhart & Test-Tampering Ban:** Agents MUST NEVER edit sealed evaluations (`tests/eval/sealed/`), weaken assertions, inject `except Exception: pass` swallowers, mock internal systems under test, or bypass `run-eval-suite` guards to fabricate a `GREEN` or higher-score metric.
- **Hold-Out Replay, Failure Redaction & Stale-Source Auto-Disable:** When recording behavioral equivalence calls, split every 5th real call (`20%`) out of the builder's workspace (warn `no_holdout_warning` if `< 5`), redact held-out failure payloads from retry prompts, pair with derived boundary cases (`NaN`/`±Inf`/empty/non-ASCII) in a crash-isolated child process, auto-disable stale candidates on source drift, and never record production PII/secrets — follow `references/hypothesis-isolation-and-circuit-breaker-rubric.md`.
- **Experiment Ledger & Audit Trail (Minimum Floor):** Respect `dev_execution_bindings.optimize_loop_policy` (`on_demand_flag | auto_milestone | disabled`), record `>= 1` structured row per iteration inside `.iwish/state/scratch/loops/<id>-experiments.md` (with `iteration_id`, `hypothesis`, `changed_files`, `baseline_metric`, `candidate_metric`, `noise_delta`, `guard_status`, `verdict: keep|discard|escalate`, and `degraded_inputs`), and log decisive `keep`/`discard` checkpoints via `iwish trail append`.
- **Minimum Floor, Zero Upper Ceilings:** Loops define minimum verification baselines (`>= 1` independent baseline measurement, `>= 2` consecutive confirming runs when variance exceeds noise threshold, `>= 3` triage checks before pivoting) without artificial upper ceilings on valid exploration depth when budget and signal remain healthy.

## Pivot Guardian, Circuit Breaker & Verification Discipline
- **Pivot Guardian, `Attack the Premise`, Boundary Hooks & Constitutional `<= 6` Round Ceiling:** When `>= 2` consecutive mutations stall (`stall_streak >= 2`) or `A -> B -> A` oscillation occurs, `LoopEngine` sets `attack_the_premise_required: true`: state your shared implicit premise in 1 sentence and test if it is false (`figure-it-out`) before mutating again. Optional executable `.iwish/hooks/loop/[<id>/]{before,after}.sh` hooks (workspace-jailed, `15s` timeout) emit anti-thrash / idea-rotation `steer_message` JSON across iterations. Furthermore, `LoopEngine` enforces `MAX_GLOBAL_LOOP_ITERATIONS = 6` (`HARD_HALT_ESCALATE_USER`): no autonomous loop may run past 6 rounds without pausing to consult the user.
- **Independent Verifier Isolation:** After candidate stabilization, run verification from an independent auditor/verifier perspective (never self-certify only the implementer's own filtered test run): inspect exact diff scope against the stated hypothesis and verify non-regression guards pass in a clean checkout.
- **Loop Budget & Circuit Breaker Governance:** Check token/iteration budget before spawning waves; warn at `80%` utilization and pause/escalate at `100%` or when the Circuit Breaker trips after `>= 3` consecutive integrity/evaluation failures. Never silently bypass a tripped Circuit Breaker.

## Unified Inline Ask (`conversational_co_creation` on `loop.on_loop_stalled` & Breaker Trips)
Whenever `loop.on_loop_stalled` triggers (Pivot Guardian 3-retry stall, Circuit Breaker tripped, `100%` budget reached, or conflicting metric vs. guard trade-offs), pause autonomous mutation and present `Unified Inline Ask` via native `ask_question` (`iwish consult`):
1. **(Recommended)** Escalate to `/diverge-idea` (`diverge-idea`) to synthesize orthogonal hypotheses in the Idea Survivors Ledger, then resume `optimize-loop` on the top survivor.
2. **Reset & Pivot Manually** — Inspect `.iwish/state/scratch/loops/<id>-experiments.md`, run `iwish loop reset-breaker`, and constrain scope to an alternate single variable.
3. **"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt" / "Pause so I can read the detailed file first"** — Hold loop state safely in the worktree while the user inspects `.iwish/state/scratch/loops/<id>-experiments.md`.
4. **Manual Input** — Provide custom hypothesis, adjusted budget/metric target, or stop command.

## Dual-Surface PA4+ Execution (Prefer `iwish-mcp` -> CLI Fallback)
- **Interactive IDE/CLI (`iwish-mcp` first):** Step loops via `iwish_loop_run`, inspect `runtime-governance.yaml` via `iwish_context_index` / `iwish_discover`, run `iwish_verify_static_check` + `iwish_verify` as non-regression `GUARD` checks, and escalate stalled loops via native `ask_question` (`iwish consult`).
- **Headless CI / Shell Hooks (CLI parity):** Use `iwish loop init`, `iwish loop step`, `iwish loop status`, `iwish loop run`, `iwish loop cleanup`, `iwish loop reset-breaker`, `iwish verify static --changed`, and `iwish test` without duplicating MCP calls already executed in-turn.

## References
- [Hypothesis Isolation, 8-State Autoresearch, TDD Red-Green-Refactor, Pivot Guardian, Budget & Circuit Breaker Rubric](references/hypothesis-isolation-and-circuit-breaker-rubric.md)
- [Iteration Boundary Hooks (`before.sh` & `after.sh`) & Anti-Thrash Steering](references/boundary-hooks-and-anti-thrash.md)
