# 3-Tier Argv Sandbox, Sealed SHA-256 Locks & Anti-Goodhart Rubric

This reference codifies Plane B evaluation security rules from `.iwish/runtime-governance.yaml` (`eval_policy`) alongside deterministic quality checks preserved from I-Wish 1.0 (`negative-test-generator`, `behavioral-coverage-guardian`, `integration-fidelity-guardian`).

## 1. Three-Tier Argv-Sandboxed Execution Rules
| Tier | Latency Budget | Execution Constraints | Typical Target Scope |
| :--- | :--- | :--- | :--- |
| **`fast_in_turn`** | `<= 2s` | `shell=False`; argv array only; executable in `allowed_executables` | Targeted unit tests, schema/contract validators, AST checks |
| **`stage_gate`** | `<= 30s` | `shell=False`; isolated temp/worktree env; deterministic seed | Story/flow integration tests, negative-path suites, gate verification |
| **`benchmark_tournament`** | `<= 300s` | `shell=False`; read-only repo snapshot or isolated clone | Full regression suite, performance/token benchmarks, A/B comparison |

### Argv & Environment Hygiene
- Reject shell metacharacters, `bash -c`, `sh -c`, pipes, or unvalidated `eval` wrappers.
- Resolve `PYTHONPATH` or runtime binary paths explicitly from `allowed_executables` without inheriting arbitrary user-writable temp hooks.
- Never allow an evaluation runner to mutate repository source files outside its isolated scratch directory.

## 2. Immutable Sealed Suite (`tests/eval/sealed/`) Protocol
1. **Zero-Trust Sealing (`iwish eval seal`):**
   - Hash every file under `tests/eval/sealed/` with SHA-256 into the sealed manifest.
   - Apply read-only OS permissions (`chmod 444`) to sealed suite files.
2. **Pre-Run Integrity Check (`iwish eval verify` / `G-TEST-SANDBOX-PURITY`):**
   - Re-compute SHA-256 digests and verify file mode bits (`444`) before trusting any score.
   - Flag any extra writable test override, environment flag disabling assertions, or hash drift as `sealed_lock_status: VIOLATED`.
3. **Controlled Resealing Policy:**
   - An autonomous coding or loop agent MUST NEVER unilaterally unlock, edit, or reseal `tests/eval/sealed/`.
   - Legitimate requirement updates require `Unified Inline Ask` authorization from the user prior to `iwish eval seal`.

## 3. Anti-Goodhart, Negative Testing & Integration Fidelity Checklists
- **Negative Test Generator Checklist (Defeat Confirmation Bias):**
  - Verify `>= 1` negative or adversarial case exists per altered public contract/API/parser: null/empty inputs, malformed payloads, unauthorized roles/tenants, boundary off-by-one values, and upstream timeout/error propagation.
  - Ensure negative assertions check specific error codes/exceptions rather than catching broad `Exception`.
- **Behavioral Coverage Guardian Checklist (Defeat Tautologies):**
  - Confirm physical test execution occurred after the latest code edit (never accept stale cached pass logs).
  - Scan test diffs for banned shortcuts: empty tests, `assert True`, skipped/xfailed tests introduced to hide regressions, or mocks stubbing out the very unit under test.
- **Integration Fidelity Guardian Checklist (Defeat Mock Leakage):**
  - Verify production code paths and stage-gate integration tests do NOT import `mock_*` settings, fake in-memory DB bypasses, or hardcoded `if test_mode:` branches that mask real schema/API contracts.
