---
name: run-eval-suite
version: "2.9.0"
category: verification
aliases:
  - eval-architect
  - eval
description: "Runs sandboxed eval suites, golden datasets, and mutation probes into eval-report.json. Use when grading regressions. For bake-offs use arena."
standalone_parity: true
triggers:
  - /run-eval-suite
  - /eval
  - run sealed eval suite and argv sandbox verification
use_when:
  - "Executing 3-Tier argv-sandboxed evaluation metrics (`fast_in_turn`, `stage_gate`, `benchmark_tournament`) via `iwish_verify` / `iwish eval run`"
  - "Verifying or sealing `tests/eval/sealed/` (`chmod 444` + SHA-256 locks) and auditing negative-test and anti-mocking behavioral coverage"
  - "Enforcing Hermetic TDD (`--tdd-red` / `--tdd-green`), `[EDGE-CASE]` negative tests, PII-free typed synthetic fixtures, and fair multi-worktree `--tournament` scoring"
reads_hubs:
  - iwish.config.yaml
  - specs/QUALITY_AND_RELEASE.md
mutates_hubs: []
default_tools:
  - "Native workspace read, search, and verification tools (to inspect eval definitions, SHA-256 locks, negative tests, and behavioral assertions)"
  - "Dual-Surface Plane B tools: `iwish_verify`, `iwish_verify_gates_run`, `iwish_verify_static_check`, `iwish_eval_rubric_run`, `iwish_context_index` (Interactive MCP first) or `iwish eval seal|verify|run`, `iwish consult`, `iwish test`, `iwish gate` (Headless CLI parity)"
provides_contracts:
  - "file:.iwish/state/eval-report.json"
  - "anchor:[@eval-result:*]"
outputs:
  - .iwish/state/eval-report.json
consumes_contracts:
  - "file:.iwish/runtime-governance.yaml"
  - "file:tests/eval/sealed/"
do_not_use_when:
  - Iteratively mutating code across hypotheses to improve a metric or fix a bug (use `optimize-loop`)
  - Performing human UX/UI journey simulation across portals (use `simulate-user`)
  - Static cross-layer spec/code drift scanning unrelated to sandboxed evaluation execution (use `audit-codebase-drift`)
---

# Run Eval Suite (`run-eval-suite`) — 3-Tier Argv Sandbox & Sealed Anti-Goodhart Verification

`run-eval-suite` provides objective, tamper-resistant verification across three execution tiers using `shell=False` argv allowlists and cryptographically sealed evaluation suites (`tests/eval/sealed/`). It prevents confirmation bias, Goodhart metric gaming, and silent mock leakage across both flow-orchestrated runs and standalone checks.

## Core Execution & Standalone-First Parity
- **Standalone-First Parity:** Works on any repository test/eval target without requiring an active `optimize-loop` or multi-stage flow. When `.iwish/runtime-governance.yaml` or `tests/eval/sealed/` is absent, fall back to running discovered local test commands under strict `shell=False` argv allowlisting, enforce the negative-test and behavioral-coverage anti-mocking checks on modified tests, and record missing governance assets under `degraded_inputs`.
- **3-Tier Argv-Sandboxed Execution (`eval_policy.metrics`):**
  1. `fast_in_turn` (`<= 2s`): Focused unit/contract checks safe for rapid per-edit verification.
  2. `stage_gate` (`<= 30s`): Integration, behavioral, and negative-path checks required before stage/story promotion.
  3. `benchmark_tournament` (`<= 300s`): Full regression, performance, or comparative benchmark evaluation.
  All commands MUST execute with `shell=False` and executables restricted to `allowed_executables` (including `promptfoo`, `pytest`, `vitest`, `jest`, `cargo`, `go`, `pnpm`, with binary-scoped `-p`/`-r`/`-e`/`-c` checks and a strict 9-module `python* -m` allowlist — auto-substituting stack-native runners in non-unittest repos and wrapping OS kernel isolation via `iwish sandbox exec -- <cmd>` when enabled), falling back cleanly to `iwish.config.yaml` `commands.test` and parsing structured telemetry via `parse_structured_eval_output()`.
- **PreToolUse & OS Kernel Lock on Sealed Evals:** Runtime hooks deny any `Write`/`Edit` targeting `tests/eval/sealed/**` (`fast_hook.py`), and `iwish sandbox exec -- <cmd>` enforces OS Seatbelt (`sandbox-exec`) or Linux `bwrap`/Landlock read-only confinement plus `~/.iwish/keys/<hash>/` vault isolation unless explicitly unlocked via `Unified Inline Ask`.
- **Hermetic TDD (`--tdd-red` / `--tdd-green`) & Fair `--tournament` Modes:**
  - `--tdd-red`: Executed in `build-story` Stage 3B before production logic is written; verifies newly authored `Arrange-Act-Assert` (`AAA`) tests fail cleanly on unimplemented contract behavior (`fail_count >= 1`, zero `SyntaxError`/`ImportError` or `assert True` pass-throughs).
  - `--tdd-green`: Verifies `fail_count == 0`, zero `.skip`/`.only` bypasses, non-decreasing test floor, `negative_coverage_ok: true`, and `anti_mock_ok: true` via `iwish eval run --tier fast_in_turn` / `iwish eval run --tier stage_gate`.
  - `--tournament`: Scores competing candidate worktrees against an identical, SHA-256-locked canonical test suite (`iwish eval run --tier benchmark_tournament`, using `EvalBenchmarkEngine.sanitize_observer_blinded_slug()` so temporary directory names strip `eval/judge/benchmark/arena` observer-effect cues, and `EvalBenchmarkEngine.vet_benchmark_checklist()` enforcing the 7-question interleaved `A,B,A,B` benchmark gate with `error_count == 0` and `work_done_count > 0`) so no candidate arm can win by weakening assertions or returning early no-ops.
- **Immutable Sealed Suites (`tests/eval/sealed/`):** Sealed acceptance tests carry `chmod 444` read-only permissions and SHA-256 lock manifests (`G-TEST-SANDBOX-PURITY`). Any unauthorized modification, permission relaxation, or hash mismatch immediately fails verification (`BLOCKED`).
- **Negative `[EDGE-CASE]` Testing, PII-Free Synthetic Factories & Anti-Mocking Discipline:** Enforce `>= 1` `[EDGE-CASE]` negative/adversarial test per modified contract (malformed payloads, cross-tenant `403`/`404` isolation, duplicate idempotency keys), typed PII-free synthetic fixtures (`@example.com`, deterministic seeds, `tempfile.TemporaryDirectory()` isolation), real assertion density (zero `assert True` tautologies), and integration fidelity (zero mock settings/DB bypasses replacing real integration targets).
- **Model Provenance & Composable Eval Spec (`Task / Dataset / Solver / Scorer / Sandbox`):** Cross-check requested reviewer/judge models against actual harness logs before citing cross-family results (flag mismatches transparently), and declare dataset, solver loop, deterministic scorer, and sandbox isolation bounds in `.iwish/state/eval-report.json`.
- **Structured Report Artifact (Minimum Floor):** Emit `.iwish/state/eval-report.json` with `tier`, `argv_executed`, `sealed_lock_status` (`VERIFIED | VIOLATED | DEGRADED`), `pass_count`, `fail_count`, `negative_coverage_ok`, `anti_mock_ok`, and `degraded_inputs`.

## Unified Inline Ask (`conversational_co_creation` on Lock Mutation or Sealed Failure)
Whenever an evaluation run encounters a sealed lock mismatch, a request to unlock/reseal `tests/eval/sealed/` (`chmod 444` + SHA-256 update), or a persistent sealed-suite failure where legitimate requirement changes are proposed, STOP and ask the user inline via native `ask_question` (`iwish consult`):
1. **(Recommended)** Keep `tests/eval/sealed/` locked and return failing diagnostics so production code is fixed instead of changing the evaluation target.
2. **Authorize Controlled Unlock & Reseal** — Explicitly approve updating sealed test expectations and re-computing SHA-256 + `chmod 444` via `iwish eval seal`.
3. **"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt" / "Pause so I can read the detailed file first"** — Inspect `.iwish/state/eval-report.json` and diff the affected sealed test before deciding.
4. **Manual Input** — Specify custom tier selection, argv allowlist adjustment, or remediation directive.

## Dual-Surface PA4+ Execution (Prefer `iwish-mcp` -> CLI Fallback)
- **Interactive IDE/CLI (`iwish-mcp` first):** Inspect governance/locks via `iwish_context_index` / `iwish_discover`, validate sealed gate integrity via `iwish_verify` + `iwish_verify_static_check`, score rubric outputs via `iwish_eval_rubric_run`, and consult the user on lock changes via native `ask_question` (`iwish consult`).
- **Headless CI / Shell Hooks (CLI parity):** Execute `iwish eval verify`, `iwish eval run`, `iwish eval seal` (only after explicit user authorization), `iwish test --workers auto`, `iwish test --changed`, and `iwish gate` without redundant double-calls.
- **Parallelism & Scoping Reflex:** Never run single-threaded full-repo suites during inner loops when `--changed` or `--workers auto` (`>= 4` test files) safely shards independent suites with automatic sequential flake verification.

## References
- [3-Tier Argv Sandbox, Sealed SHA-256 Locks, Negative Testing & Anti-Goodhart Rubric](references/sandbox-argv-and-anti-goodhart-rubric.md)
- [Hermetic TDD (`--tdd-red` / `--tdd-green`), Negative `[EDGE-CASE]` Coverage, PII-Free Synthetic Factories & `--tournament` Rubric](references/negative-and-synthetic-factory-rubric.md)
