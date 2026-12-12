---
name: audit-360
version: "2.9.0"
category: verification
binds_flow: audit-360
default_hitl_profile: milestone
aliases:
  - audit
composes_skills:
  - code-review
  - blast-radius
  - no-comments
  - unslop
  - audit-codebase-drift
  - run-eval-suite
  - formal-verify
  - party-mode
  - interrogate
  - code-tdd
description: "Orchestrates 4-wave contract, code-review, party-mode, interrogate, and RCP v1 auto-fix audits into reports. Use when auditing a story or diff. For quick review use code-review."
do_not_use_when:
  - "Executing live localhost browser QA capture or /approve-qa sign-off (use ship-verify)"
  - "Running a quick single-pass read-only diff review without multi-wave convergence (use code-review)"
outputs:
  - .iwish/state/audit-360-report.json
  - .iwish/receipts/latest.audit-360.receipt.json
references:
  - references/seven-pillar-360-audit-rubric.md
---

# Independent 4-Wave 360° Contract, Adversarial Reasoning & `RCP v1` Audit (`/audit-360`)

## 1. Primary Goal
Serve as the **single unified 4-Wave independent audit and bounded convergence gate** (`--story`, `--epic`, `--ci-diff`, `--all`, `--fix`, `--tournament`) combining **Plane B deterministic scoped sieves**, **Plane A vertical + horizontal adversarial reasoning primed on `ADP-01..14` + `.iwish/adversarial-profile.yaml` (3 Layers)**, **empirical `M4` repro filtering**, and **4-Principle `RCP v1` auto-fix convergence (`<= 4` cycles)** — automating end-to-end what previously required manual multi-round `/audit-360 & /party-mode` prompts.
- **Honest `TOOL_MISSING` Disclosure:** Record unavailable external analyzers (`ast-grep`, `tsc`, `mypy`, `ruff`, `trivy`) explicitly under `degraded_inputs`.
- **Wave-Stepped Dispatch (`Pattern 5.3`) & `Explain-or-Run`:** Run `iwish brief audit-360` to load the active wave into the Turn-Tail Recency Zone, require concise `mode:return-to-caller` worker receipts (record 1-line `skip_rationale` in `skipped_skills` if any composed skill is skipped), and advance fail-closed via `iwish brief audit-360 --wave next` (`--close` when finished).

## 2. Four-Wave Execution Spine (`.iwish/flows/audit-360.yaml`)

1. **Wave 0 (`scope_and_1hop_closure_resolution` — `0`-Token Plane B Scoped Sieve):**
   - Run `iwish verify static --changed --summary` (add `--mutate` for `TARGETED_MUTATION_PROBE` `mutation_score` on `.py` units; auto-persists `.iwish/state/static-verification-report.json`, separating `in_scope_findings` from `baseline_debt_warnings`, 2-way 1-hop closure, 4 `ContractCompilerSuite` checks, multi-stack SAST, and `InlineSuppressionAndWorkaroundHunter`) plus `iwish review preview --summary` (`(path, status)` inventory, `SIMPLICITY_DIFF_LENS` `moving_parts` churn delta, Wave 0.5 **Decision-1 Diff Pre-Sieve** Shadow Mode via `iwish eval-rubric diff-sieve`, 3-layer `.iwish/adversarial-profile.yaml`, and Wave-0 sensors). Also calibrate rubrics periodically via `iwish eval calibrate-rubrics`.
   - **Fast-Fail Short-Circuit:** If Wave 0 reports deterministic syntax/import/compiler/RLS/suppression errors and `--fix` is active, jump straight to `code-tdd` before spending LLM review tokens.

2. **Wave 1 (`deterministic_7pillar_static_wave` — Parallel Vertical Inspection, Risk-Adaptive):**
   - **`code-review` (Always):** Audits `100%` of `(path, status)` files against Dual-Truth (`SSOT` + Plan) + `ADP-01..14` + Layer 2 `stack_overlays` + Layer 3 `project_custom_rules`, verifying `iwish review coverage --summary` reaches `100%` (Native cross-family for Tier 1–2; Multi-Model `--tournament` for Tier 3; when `arena_arms` or `cli_stage_bindings.post_code_review` configures an external CLI such as `codex`, run `iwish cli stage-run --stage post_code_review --verifier <cli> --prompt "..."` in parallel and retain `.iwish/receipts/delegated-*.receipt.json`).
   - **`audit-codebase-drift` & `run-eval-suite`:** (`M1..M3` oracles, `AC_TO_BEHAVIORAL_TEST` AC-to-behavioral `Given`/`When`/`Then` coverage check, and FE truthfulness rules).
   - **Conditional Parallel Leaves (`0ms` skip when inapplicable):** `blast-radius` (when touching shared modules/APIs/schemas or `risk_tier >= 2`), `no-comments` (strictly when Wave 0 emits `NO_COMMENTS_REQUIRED`), `unslop` (strictly when Wave 0 emits `UNSLOP_REQUIRED`), `formal-verify` (`risk_tier == 3`), **opt-in `EL4CTEO/fast-anything`** (strictly ONLY when installed by the user and the diff touches performance/hot-path code -> read-only profiling/bench on sanitized workload in parallel as an independent performance perspective; `0ms` skip when not installed, `0` source mutations during audit), and **opt-in `/bughunter` (`Nam123321/iwish-bughunter`)** (ONLY when user-installed/enabled -> read-only `defensive` `bh_detect_project` + `bh_surface_map` + `bh_scan_agent_and_leaks` + `bh_closure_audit` in parallel with `code-review`, feeding Wave 2 `interrogate` + `iwish review adjudicate`; `0ms` skip when uninstalled).
   - Verify Derived Visual Workbenches (`viz-spec` & `preview-fe`, `specs/design/mounted-stories.json`) strictly read-only via `iwish viz verify --all --strict-browser` + `src_merkle_sha256` (`0` HTML mutations by `auditor`/`scout`).

3. **Wave 2 (`adversarial_synthesis_and_remediation_gate` & `empirical_falsification_and_adjudication`):**
   - **`party-mode` (`risk_tier >= 2` or `--epic`; `0ms` skip on Tier 1):** Receives Wave 1 digest + `blast-radius` + 3-layer `.iwish/adversarial-profile.yaml` (`iwish party dispatch --summary`) to debate cross-module / cross-story blind spots and Fix-Induced Shims without duplicating line-by-line diff reading.
   - **`interrogate` (`M4` — Selective Empirical Proof Court):** Runs real repro probes ONLY on unproven `HIGH`/`CRITICAL` or cross-model contested (`Contradictions`) findings (`exit != 0` -> `PROVEN_ACT_ON`; unproven prose -> `DISMISSED`).
   - **Unified Adjudication (`iwish review adjudicate --inputs ... --write-report --summary`):** Merges Wave 0 + Wave 1 + Wave 2 into `.iwish/state/audit-360-report.json` with fail-closed verdict override (`ACT_ON > 0` forces `REJECTED`; use `iwish arena judge` / `iwish arena graft` when comparing multi-arm outputs).

4. **Wave 3 (`bounded_convergence_fix_loop` & `audit_report_and_ssot_closeout` — 4-Principle `RCP v1`):**
   - When `--fix` is enabled and `ACT_ON > 0`, run **`iwish review converge --report-file .iwish/state/audit-360-report.json --round <N> --max-rounds 4 --summary`**:
     1. **Root-Cause Clustering** (`cluster_findings_by_root_cause`) groups sibling issues into surgical batches.
     2. **4-Condition Mechanical Auto-Fix Bar** (`evaluate_mechanical_autofix_eligibility`) dispatches `code-tdd` directly when localized/non-contract/verifiable/non-security, or pauses via `Unified Inline Ask` for schema/API/security/1-way doors.
     3. **Delta + 1-Hop Re-Audit (`iwish review pack --mode r2`)** re-audits ONLY the patch delta + 1-hop callers + Fix-Induced Shims (deferring out-of-scope nitpicks).
     4. **Hard Convergence Brake:** Halts with `Unified Inline Ask` (`attack_the_premise_required`) on **`same_area_churn`** or after Cycle **4** (global cap `<= 6`).
   - On `ACT_ON == 0`, persist falsified lessons to `.iwish/memory/lessons-ledger.jsonl`, run `iwish sync --from-code --dry-run`, and emit `.iwish/receipts/latest.audit-360.receipt.json` (`[@pattern:PLANE-B-STATIC-VERIFICATION]`).

## 3. Point-of-Need References
- [Seven-Pillar 360° Audit Rubric, Rule IDs & Evidence Schema](references/seven-pillar-360-audit-rubric.md)
