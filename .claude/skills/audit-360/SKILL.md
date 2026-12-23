---
name: audit-360
version: "2.9.0"
category: verification
binds_flow: audit-360
control_mode: outer_wall_free_loop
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
- **Option 5 Thin-Kernel Flow & `Explain-or-Run`:** Start with `iwish preflight --skill audit-360 --story <ID>` (`<= 1,024B`, `0` `.cursor.json` writes), run `iwish verify all --story <ID>` (static + `SENT-09..11` coherence + stack-native tests, stamping `verify.<git_tree_sha>.json`), require concise `mode:return-to-caller` worker receipts (record 1-line `skip_rationale` in `skipped_skills` for any skipped skill), and seal via `iwish closeout --story <ID>` (Dual-Arm HMAC or structured transcript proof). Legacy `iwish brief audit-360 --track-cursor` / `--wave next` (`--close`) remains supported.

## 2. Four-Wave Execution Spine (`.iwish/flows/audit-360.yaml`)

1. **Wave 0 (`scope_and_1hop_closure_resolution` — `0`-Token Plane B Scoped Sieve):**
   - **Cheapest-First Funnel (`verify static` -> `test --changed` -> `review preview` -> LLM -> `test --workers auto`):**
   - Run `iwish verify static --changed --summary` (add `--mutate` for `TARGETED_MUTATION_PROBE` `mutation_score` on `.py` units; auto-persists `.iwish/state/static-verification-report.json`, separating `in_scope_findings` from `baseline_debt_warnings`, 2-way 1-hop closure, `REACH-NEW-EXPORT-NO-PROD-CALLER`, `SQL-RAW-COLUMN-PARITY`, `AUTH-HOOK-PRECEDENCE`, 4 `ContractCompilerSuite` checks, multi-stack SAST, and `InlineSuppressionAndWorkaroundHunter`), then **`iwish test --changed --workers auto --summary`**, plus `iwish review preview --summary` (`(path, status)` inventory, `ADP-14` scope partition `required_in_scope_adps` vs `auto_exempt_candidates`, `SIMPLICITY_DIFF_LENS`, Wave 0.5 **Decision-1 Diff Pre-Sieve**, 3-layer `.iwish/adversarial-profile.yaml`, and Wave-0 sensors). Also calibrate rubrics periodically via `iwish eval calibrate-rubrics`.
   - **Fast-Fail Short-Circuit:** If Wave 0 reports deterministic syntax/import/reachability/SQL-column/auth-hook/RLS/suppression or changed-test errors and `--fix` is active, jump straight to `code-tdd` before spending LLM review tokens.

2. **Wave 1 (`deterministic_7pillar_static_wave` — Single Merged Parallel Audit Fan-Out, Same Turn):**
   - **Dispatch ALL applicable independent read-only arms IN PARALLEL in 1 turn** BEFORE starting any fix loop:
     - **`code-review` (Always, Fresh Plan-Blind `iw-auditor`):** Audits `100%` of `(path, status)` files against Dual-Truth + AC-to-behavioral Given/When/Then tests + `required_in_scope_adps` (`file:line`/symbol citations) + `stack_overlays` + `project_custom_rules` (target `100%` from `iwish review coverage --summary`). **Auditor-Only `adp_14_attestation`:** ONLY independent auditors author `adp_14_attestation` entries (never builder-synthesized boilerplate); self-exemptions of `required_in_scope_adps` require a concrete 1-line rationale.
     - **`party-mode` (`risk_tier >= 2` or `--epic`; `0ms` skip on Tier 1 — Independent 3-Lens Council):** Runs concurrently with `code-review` on the same changed files + `.iwish/adversarial-profile.yaml` (`iwish party dispatch --summary`) to catch cross-module / security / runtime realism blind spots without waiting 40m for `code-review` convergence first.
     - **Configured External CLI & Active Parallel Challengers:** Whenever `cli_stage_bindings.post_code_review` or Console `step_overrides` configures an external CLI (or `parallel_review_when_installed` active tools like `fast-anything` / `iwish-bughunter`), invoke `iwish cli stage-run --stage post_code_review --prompt "..."` in the SAME parallel wave and retain `.iwish/receipts/delegated-*.receipt.json`.
     - **`audit-codebase-drift` & `run-eval-suite` & Conditional Leaves:** `blast-radius` (`risk_tier >= 2` or shared seams), `no-comments` (`NO_COMMENTS_REQUIRED`), `unslop` (`UNSLOP_REQUIRED`), `formal-verify` (`risk_tier == 3`), and read-only Derived Visual Workbenches parity (`viz-spec`, `preview-fe`, `specs/design/mounted-stories.json`, `iwish viz verify --all --strict-browser`).

3. **Wave 2 (`empirical_falsification_and_adjudication` — Selective `M4` Repro + Unified Defect Ledger):**
  - **`interrogate` (`M4` — Selective Empirical Proof Court):** Runs real repro probes ONLY on unproven `HIGH`/`CRITICAL` or cross-arm contested (`Contradictions`) findings (`exit != 0` -> `PROVEN_ACT_ON`; unproven prose -> `DISMISSED`).
  - **Unified Adjudication (`iwish review adjudicate --inputs ... --write-report --summary`):** Deduplicates Wave 0 + ALL Wave 1 parallel arms into ONE unified `.iwish/state/audit-360-report.json` BEFORE fixing code (`ACT_ON > 0` forces `REJECTED`; inspects `patch_execution_plan` to dispatch disjoint patches in parallel or fail-closed to single-writer; use `iwish arena judge` / `iwish arena graft` for multi-arm outputs).

4. **Wave 3 (`bounded_convergence_fix_loop` & `audit_report_and_ssot_closeout` — Root-Cause Batch + Fresh-Auditor Cap):**
  - When `--fix` is enabled and `ACT_ON > 0`, run **`iwish review converge --report-file .iwish/state/audit-360-report.json --round <N> --max-rounds 4 --summary`** (honoring `patch_execution_plan` parallel vs single-writer batches and branch-scoped `same_area_churn` + `attack_the_premise_required` escalation):
     1. **Root-Cause Clustering + Regression Lock:** Group sibling findings (`cluster_findings_by_root_cause`) and write failing regression tests for EVERY `CRITICAL`/`HIGH` finding in `code-tdd` before re-submitting for R2.
     2. **Fresh-Auditor Cap (`<= 2` rounds per auditor):** Never reuse the same auditor conversation >2 rounds (prevents delta tunnel vision). Round 3 MUST spawn a **fresh auditor under Hard Triage Freeze** (verify R1/R2 fixes & direct regressions only; >3 rounds triggers mandatory `Unified Inline Ask` `attack_the_premise_required` escalation).
     3. **4-Condition Mechanical Auto-Fix Bar** (`evaluate_mechanical_autofix_eligibility`) & **Delta + 1-Hop Re-Audit (`iwish review pack --mode r2`)** via `iwish cli stage-run` when external CLI is configured.
   - On `ACT_ON == 0`, run **`iwish test --workers auto --summary`** once at closeout, persist falsified lessons (`deterministic_candidate: true` when repeating defect classes are statically inducible via self-evolve), run `iwish sync --from-code --dry-run`, and emit `.iwish/receipts/latest.audit-360.receipt.json` (`[@pattern:PLANE-B-STATIC-VERIFICATION]`).

## 3. Point-of-Need References
- [Seven-Pillar 360° Audit Rubric, Rule IDs & Evidence Schema](references/seven-pillar-360-audit-rubric.md)
