# Hypothesis Isolation, 8-State Loop & Circuit Breaker Rubric

This reference preserves the deterministic rules from I-Wish 1.0 (`autoresearch`, `tdd-red-green-refactor`, `pivot-guardian`, `loop-budget`, `loop-triage`, `loop-verifier`, `reset-circuit-breaker-skill`) and binds them into `optimize-loop` (`iwish_loop`).

## 1. Eight-State Autonomous Loop Contract
| State | Required Action | Failure / Rollback Behavior |
| :--- | :--- | :--- |
| **`BASELINE`** | Measure `baseline_metric` and noise floor on unmodified target (`>= 1` clean run; `>= 2` runs if variance is noisy). | Abort before mutating if baseline command cannot execute cleanly (`degraded_inputs` logged). |
| **`PLAN_HYPOTHESIS`** | Formulate one falsifiable single-variable hypothesis linked to a target file/symbol or `unknowns-ledger.yaml` entry. | Reject multi-variable bundled changes before touching code. |
| **`MUTATE`** | Apply surgical single-variable diff inside isolated Git worktree (`workspace:"share"` or `iwish loop init`). | Never mutate sealed tests (`tests/eval/sealed/`) or inject exception-swallowers. |
| **`EVAL`** | Execute the deterministic metric/test suite via `run-eval-suite` / `iwish test` and capture exact stdout/metrics. | Treat timeout or crashed test runner as regression (`discard`). |
| **`GUARD`** | Run `iwish_verify_static` (`iwish verify static --changed`) and `iwish_verify_gates` (`iwish gate`) non-regression checks. | Even if primary metric improves, a `GUARD` failure forces rollback (`discard`). |
| **`DECIDE`** | Compare `candidate_metric` vs `baseline_metric` accounting for noise delta; verify diff scope stays strictly on-hypothesis. | Keep ONLY on verified real improvement + clean `GUARD`; otherwise rollback worktree. |
| **`LOG`** | Append structured entry to `.iwish/state/scratch/loops/<id>-experiments.md` (status `keep | discard | escalate`). | Every attempted iteration MUST leave an immutable ledger row. |
| **`REPEAT_OR_EXIT`** | Continue if budget < `100%` and streak < breaker floor; otherwise fire `loop.on_loop_stalled` `Unified Inline Ask`. | Clean up scratch worktree via `iwish loop cleanup` on user-approved stop. |

## 2. Preset Bindings (`.iwish/runtime-governance.yaml`)
- **`tdd_red_green_refactor`:**
  1. **RED:** Write or select a focused test expressing the desired behavior and run it to prove it fails for the right reason (capture assertion failure output; never skip this check).
  2. **GREEN:** Write the minimal production change required to pass the failing test without editing sealed assertions.
  3. **REFACTOR:** Clean up duplication/structure while re-running the full relevant test command to prove `GREEN` persists.
- **`autoresearch_metric_hillclimb`:**
  - Optimize a measurable scalar objective (coverage %, latency ms, bundle KB, error count, rubric score) using mechanical evaluation + noise-threshold filtering + TSV/Markdown Experiment Ledger logging.
  - Reject changes that achieve metric gains through complexity explosion or test-harness gaming.

## 3. Pivot Guardian, Triage, Budget & Independent Verifier Checklist
1. **Loop Triage (`unknowns-ledger.yaml`):** Before starting a loop, ingest recent CI failures, `unknowns-ledger.yaml` risks, and static findings to rank `>= 1` high-leverage single-variable targets instead of guessing blindly.
2. **Pivot Guardian (3-Strike Zoom-Out):**
   - Trigger when `>= 3` consecutive mutations touch the same file/symbol without advancing `DECIDE = keep`, OR identical failure signatures repeat.
   - Execute **Zoom-Out Diagnosis**: inspect upstream callers, contract schemas, runtime state, and `specs/` hubs; document root cause in the ledger; pivot architecture or escalate via `Unified Inline Ask` to `/diverge-idea`.
3. **Loop Budget Accounting:**
   - Track accumulated turns/tokens/iterations against configured loop budget.
   - Emit explicit warning at `80%` spend; halt new speculative mutations at `100%` and trigger `Unified Inline Ask`.
4. **Independent Verifier Protocol:**
   - Never rely solely on the mutating builder's happy-path summary.
   - Run an independent verifier pass in an isolated clean worktree/checkout: confirm diff scope matches the hypothesis (`no unrelated edits`), run full relevant test + static checks, and reject any mock/tautology leakage.
5. **Circuit Breaker Reset Protocol:**
   - After `>= 3` consecutive pipeline/eval gate failures, the Circuit Breaker locks further automatic mutations.
   - Diagnose and fix the underlying root cause first, confirm user choice via `Unified Inline Ask`, and then reset explicitly via `iwish loop reset-breaker` (never force-clear a breaker without root-cause remediation evidence).

---

## 4. Anti-Goodhart Hold-Out Replay, Failure Redaction & Stale-Source Auto-Disable (`[@lib:dna-el4cteo-fast-anything]`)

Whenever `optimize-loop` (or a candidate FFI/native optimization arm) records real execution inputs/outputs to validate behavioral equivalence:

1. **20% Out-of-Workspace Hold-Out Split (`k % 5 == 4`):**
   - Move every 5th recorded real call into a private holdout set stored outside the builder's editable crate/module workspace (`recordings` vs `holdout`), leaving derived boundary cases intact.
   - If `< 5` real calls were captured, emit an explicit **`no_holdout_warning`** disclosing that zero held-out cross-validation cases exist.
2. **Held-Out Failure Redaction (Zero Overfit Leakage):**
   - Never inject raw held-out failing argument values or expected outputs back into the builder's next prompt. Return pass/fail counts plus sanitized type/schema diagnostics only so the builder must fix the underlying logic rather than special-casing hidden test inputs.
3. **Derived Boundary Cases & Crash-Isolated Child Replay:**
   - Append synthetic edge cases alongside recorded calls (`NaN`, `±Infinity`, `-0.0`, empty collections/strings, non-ASCII Unicode, and scaled-size inputs) answered by the baseline implementation.
   - Execute native/FFI equivalence replays inside a **crash-isolated child process** so a segfault or panic fails verification cleanly without taking down the orchestrator.
4. **Stale-Source Drift Auto-Disable & PII Redaction Guard:**
   - Snapshot original baseline function source + candidate `source_hash`; if baseline source drifts or re-verification fails, automatically disable/revert the optimized path (`switched_off = true`) rather than serving stale native code.
   - Strictly forbid recording production PII, credentials, or secrets into replay JSONL/prompt files — require synthetic or scrubbed representative workloads before recording calls.
