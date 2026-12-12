# Hermetic TDD (`--tdd-red` / `--tdd-green`), Negative `[EDGE-CASE]` Coverage, PII-Free Synthetic Factories & `--tournament` Rubric

> **Canonical Reference:** Supports `skills/run-eval-suite/SKILL.md` (`aliases: [eval-architect, eval, tournament]`) across standalone `/eval` runs, `build-story` Node 2/3, `plan-safe`, and `ship-verify`.

---

## 1. Hermetic TDD Modes (`--tdd-red` & `--tdd-green`)

To prevent retroactive test rubber-stamping and tautological assertions during `build-story` Stage 3B (`hermetic_tdd_and_code_implementation`):

| Mode | Expected Exit Outcome | Verification Contract (`shell=False` Argv Sandbox) | Failure / Violation Condition |
| :--- | :--- | :--- | :--- |
| **`--tdd-red`** | New story test assertions **FAIL** (`fail_count >= 1` on unimplemented contract, zero syntax/import crashes) | Confirms newly authored `Arrange-Act-Assert` (`AAA`) tests genuinely exercise missing behavior before production code is written | **VIOLATION** if new tests pass immediately against empty/stubbed logic (`assert True`, mocked target-under-test) or fail on `SyntaxError`/`ImportError` |
| **`--tdd-green`** | `fail_count == 0`, `pass_count >= baseline + new_tests`, `guard_regressions == 0` | Runs `fast_in_turn` (`<= 2s`) per hunk and `stage_gate` (`<= 30s`) at Stage 3B completion with `negative_coverage_ok: true` and `anti_mock_ok: true` | **VIOLATION** if any test uses `.skip`, `.only`, `unittest.skip` to hide failures, lowers existing test counts, or mutates `tests/eval/sealed/` |

---

## 2. Negative `[EDGE-CASE]` Test Rubric (Defeating Happy-Path Confirmation Bias)

Every modified public contract, API route, schema validator, CLI command, or state transition MUST include **`>= 1` explicit `[EDGE-CASE]` negative test** following strict `Arrange-Act-Assert` (`AAA`) structure:

1. **Boundary & Malformed Input Matrix:**
   - Null, empty string, whitespace-only, over-length, and multi-byte UTF-8 boundary payloads.
   - Numeric zero, negative, overflow, NaN/Infinity, and off-by-one pagination/window bounds.
2. **Authorization & Multi-Tenant Isolation (`R-AUTH-01` / `R-TENANT-01`):**
   - Cross-tenant resource ID access (`tenant_a` token querying `tenant_b` record) asserting explicit `403` / `404` / `PermissionError` denial and zero row leakage.
   - Missing, expired, or tampered credentials/HMAC signatures.
3. **Concurrency, Idempotency & Failure Propagation (`R-IDEM-01` / `R-TX-01`):**
   - Duplicate idempotency-key replay asserting zero double-write / double-charge.
   - Downstream timeout or partial failure asserting clean rollback without silent `except Exception: pass` swallowing.
4. **Specific Error Assertion Rule:**
   - Assert specific exception classes, error codes, or structured rejection statuses — never wrap negative calls in bare `try/except Exception` blocks.

---

## 3. Typed, PII-Free Synthetic Data Factory Rubric

All test fixtures and benchmark datasets generated for unit, integration, or Stage 5A QA runs MUST obey four Zero-Leak Synthetic Factory rules:

1. **Zero Real PII or Live Credentials:**
   - Use reserved non-routable domains (`@example.com`, `@example.org`, `.invalid` per RFC 2606), synthetic UUIDv4/ULID identifiers, and placeholder tokens clearly prefixed as test fixtures (never real customer emails, phone numbers, JWTs, or live API keys).
2. **Schema-Typed Factory Builders:**
   - Construct fixtures through typed factory functions/builders aligned 1:1 with canonical DTO/entity schemas (`specs/data/entities-and-ddr.md`), providing deterministic default seeds (`random.Random(42)`) with explicit per-test overrides.
3. **Ephemeral Isolation (`G-TEST-SANDBOX-PURITY`):**
   - Write temporary SQLite/JSONL/filesystem fixtures strictly inside `tempfile.TemporaryDirectory()` or isolated test schemas — never pollute `.iwish/memory/`, `.iwish/receipts/`, or workspace root files during test runs.
4. **Realistic Edge Distributions:**
   - Include Unicode/Vietnamese diacritics, empty collections, multi-item collections, and clock-boundary timestamps (`UTC` timezone-aware) in factory presets.

---

## 4. Fair A/B `--tournament` Evaluation Protocol (`benchmark_tournament`)

When comparing competing candidate implementations (`build-story --tournament` or standalone `/eval --tournament` on isolated worktrees):

1. **Identical Immutable Rubric Hash:**
   - Compute and lock the SHA-256 digest of the evaluation suite (`tests/eval/sealed/` + Story `AC` test file) BEFORE scoring Candidate Arm A and Candidate Arm B. Any test diff inside a candidate worktree invalidates that arm unless evaluated against the clean canonical test checkout.
2. **Hermetic Per-Arm Execution (`<= 300s`):**
   - Execute identical `shell=False` argv commands against each isolated worktree with identical deterministic seeds and clean temp directories.
3. **Objective Tie-Breaking & Report Output:**
   - Rank arms by: *(1) Sealed + Story AC pass rate (`100%` floor), (2) `negative_coverage_ok` & `anti_mock_ok`, (3) `iwish verify static` zero-error cleanliness, (4) wall-clock latency & idiomatic domain cohesion*.
   - Emit comparative scores and `test_suite_sha256` into `.iwish/state/eval-report.json`.
