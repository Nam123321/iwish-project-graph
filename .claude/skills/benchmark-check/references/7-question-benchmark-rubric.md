# Reference: 7-Question Benchmark Checklist & `explain-the-number` (`benchmark-check`)

## 1. Seven Mandatory Verification Questions
| # | Question | Failure Mode Caught | Required Proof |
| :-: | :--- | :--- | :--- |
| 1 | **Is this the real bottleneck (Amdahl bound)?** | Micro-optimizing a 2% cold path while ignoring 90% I/O wait | Profiler breakdown showing target share of total wall time |
| 2 | **Are A and B on identical production configs?** | Comparing debug build vs release build or cold vs warm JIT | Exact identical flags (`--release`, pool sizes, payload fixtures) |
| 3 | **Is `error_count == 0` on every timed iteration?** | Fast `400`/`500` error responses clocking 10x faster than real work | Verified status codes & non-empty parsed responses (`error_count == 0`) |
| 4 | **Were runs interleaved `A,B,A,B` (`>= 5` pairs)?** | Thermal throttling, GC drift, or OS page-cache bias on sequential runs | Interleaved run log (`EvalBenchmarkEngine.vet_benchmark_checklist()`) |
| 5 | **Did real work happen inside the timed window?** | Missing `await`, compiler DCE, unconsumed iterator, load-gen cap | Source inspection of benchmark loop + `work_done_count > 0` |
| 6 | **What do `p50`, `p95`, `p99`, and variance show?** | Cherry-picking best run while tail latency regressed | Full percentile summary across all interleaved iterations |
| 7 | **Can you `explain-the-number` physically?** | Unexplained 50x speedup usually caused by broken measurement | Mechanism tying cycles/allocs/syscalls/RTTs to observed delta |

## 2. Plane B Integration
Pair cognitive inspection with `EvalBenchmarkEngine.vet_benchmark_checklist()` (`src/iwish/runtime/devops_ops_engine.py`) and observer-effect-blinded temp workspaces via `run-eval-suite`.

---

## 3. Rotated A/A Noise Control, Exclusive-Quartile IQR Banding & Outermost-Caller Attribution (`[@lib:dna-el4cteo-fast-anything]`)

Apply these deterministic statistical & profiling guards whenever evaluating runtime performance speedups or whole-app optimization claims:

1. **Rotated `(A1, A2, B)` A/A Control (`>= 5` rounds):**
   - Within each round, rotate two unmodified baseline runs (`A1`, `A2`) alongside the candidate (`B`) so thermal throttling, background VM jitter, GC pressure, and OS page-cache effects hit baseline and candidate equally.
2. **Exclusive-Quartile IQR Noise Band:**
   - Compute per-round A/A percentage deltas `(A2 - A1) / A1` and candidate percentage deltas `(B - A1) / A1`, then compute exclusive quartiles `(q1, q3)` of both distributions.
   - Define the empirical noise floor `band = max(|aa.q1|, |aa.q3|)`.
   - Declare verdict **`Faster`** ONLY when `change.q3 < -band`; declare **`Slower`** when `change.q1 > band`; otherwise classify as **`Noise`** and reject the claimed speedup (preventing false positives inside CI/shared-VM jitter).
3. **Hardware Scope, CPU Cost & Output Equivalence (`output_diff`):**
   - Always log execution `Scope` (`os`, `arch`, `logical_cpus`, `cpu_model`, `date`), report both **wall time** and **CPU time (user + system)** so multi-core fan-out is distinguished from single-core algorithmic gain, and verify exact `output_diff == None` across benchmarked runs.
4. **Outermost-Caller & I/O-Bound Pre-Check (`WORTH_IT` & `PASSED_ON`):**
   - Enforce a `>= 2%` (`0.02`) minimum runtime share floor before optimizing/porting a single function.
   - Prefer the **outermost pure caller** (`covered_by` inner callees suppressed) to eliminate repeated FFI/bridge boundary crossings, while transitively propagating side-effect blockers (`PASSED_ON`: I/O, non-determinism, global/static mutation) through helper calls.
   - When the largest pure-function share is `< 10%` of total wall time, halt micro-optimization and pivot to an **I/O-bound tuning strategy** (query/index tuning, caching, batching, or cutting RPC round-trips).
