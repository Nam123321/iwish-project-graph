---
name: benchmark-check
version: "2.9.0"
category: verification
aliases: []
description: "Evaluates performance benchmark suites and latency claims via seven empirical checks into report artifacts. Use when verifying speedups. For optimization loops use optimize-loop."
do_not_use_when:
  - "Running iterative metric hill-climbing mutations on code (use optimize-loop)"
  - "Running sealed golden-dataset app accuracy evaluations (use run-eval-suite)"
provides_contracts:
  - file:.iwish/state/scratch/benchmark-check-report.md
outputs:
  - .iwish/state/scratch/benchmark-check-report.md
references:
  - references/7-question-benchmark-rubric.md
---

# Empirical Performance & Latency Verification (`benchmark-check`)

## 1. Primary Goal & Standalone-First Parity
Audit any performance claim, latency speedup, throughput benchmark, or profiling report with **7 mandatory empirical checks** and **`explain-the-number`** reasoning before accepting the result as real engineering evidence.
- **Standalone-First Parity:** Works on any standalone benchmark script, profiler trace, or PR claim (`/benchmark-check <script_or_claim>`), and triggers automatically inside `optimize-loop` (before keeping a winning commit), `arena` (for performance arms), and `audit-360` when a diff claims latency/throughput gains.
- **Read-Only Discipline on Product Code:** Writes exclusively to `.iwish/state/scratch/benchmark-check-report.md` (`0` edits to `src/**`).

## 2. Seven Mandatory Empirical Checks (`7-Question Benchmark Gate`)
1. **Real Bottleneck & Amdahl Bound:** Inspect the actual call path and profiler data — target outermost pure callers (`>= 2%` share, `covered_by` inner callees), propagate purity blockers transitively, and pivot to I/O/query/cache tuning when top pure share `< 10%` (see `references/7-question-benchmark-rubric.md`).
2. **Production Config Parity:** Verify both baseline (`A`) and candidate (`B`) run with identical production flags (release builds `--release`, JIT warmup, connection pooling, realistic payload sizes, no debug logging on one arm).
3. **Zero Fast-Error Illusion (`error_count == 0`):** Confirm every timed iteration succeeded (`HTTP 2xx`, valid parsed output) with `output_diff == None`; fast failures returning errors in `1ms` masquerade as huge speedups!
4. **Rotated A/A Noise Control & Interleaved Execution (`A1,A2,B >= 5` rounds):** Reject sequential `AAAAA` then `BBBBB` runs and uncalibrated variance — measure `(A1, A2, B)` rotated rounds, enforce `band = max(|aa.q1|, |aa.q3|)` (`Faster` requires `change.q3 < -band`), log hardware `Scope` + wall/CPU time, and pair with `EvalBenchmarkEngine.vet_benchmark_checklist()`.
5. **Real Work Inside Timing Window:** Inspect the benchmark harness source to catch missing `await`, dead-code elimination by the compiler, lazy iterators never materialized, or load-generator saturation (`work_done_count > 0`).
6. **End-to-End Share & Tail Percentiles (`p50 / p95 / p99`):** Report distribution spread and tail regression, never a cherry-picked best single run.
7. **`Explain-the-Number` Causal Model:** State the physical mechanism explaining *why* the delta equals the measured magnitude (CPU cycles, allocations, syscalls, I/O round-trips); reject unexplained "magic" speedups.

## 3. Output Artifact & Verdict
Write `.iwish/state/scratch/benchmark-check-report.md` containing the 7-check table (`PASS | FAIL | UNVERIFIED`), raw command outputs, causal explanation, and final verdict (`VERIFIED | REJECTED_CONFOUNDED | NEEDS_RERUN`).

## 4. Point-of-Need References
- [7-Question Benchmark Checklist & Explain-the-Number Rubric](references/7-question-benchmark-rubric.md)
