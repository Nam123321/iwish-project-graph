---
name: code-review
version: "2.9.0"
category: verification
aliases:
  - review
  - codex-auto-review
description: "Audits changed codebase files with 100% coverage, Dual-Truth specs, ADP-01..14 pathologies, and multi-model adjudication into review reports. Use when reviewing diffs or PRs. For full 4-wave auto-fix audits use audit-360."
do_not_use_when:
  - "Orchestrating the full 4-wave audit-360 pipeline with automated RCP v1 multi-cycle patching (use audit-360)"
  - "Tracing 2-3 hop impacts strictly outside the changed diff (use blast-radius)"
  - "Running isolated empirical repro attacks without full diff coverage (use interrogate)"
provides_contracts:
  - file:.iwish/state/scratch/code-review-report.json
outputs:
  - .iwish/state/scratch/code-review-report.json
references:
  - references/dual-truth-adp14-and-ocr-coverage-rubric.md
---

# Independent Dual-Truth & 100% Coverage Code Review (`code-review` / `/review`)

## 1. Primary Goal & Standalone-First Parity
Deliver an independent, zero-corner-cutting code review across **`100%` of changed files** (`staged + unstaged + untracked`) by pairing Plane B's deterministic `(path, status)` inventory and `1-line stack context` with deep Plane A adversarial reasoning primed explicitly on **`ADP-01..14` + `.iwish/adversarial-profile.yaml` (3 Layers)** and **Dual-Truth (`SSOT` $\oplus$ `Approved Plan`)**.
- **Auto-Detected 3 Review Modes:** (1) `Story SDLC` (active `story.md` + `data-spec`/`ui-spec` + `.impl-plan.json`), (2) `Standalone Plan` (user plan/ADR + diff), (3) `Ad-Hoc Fix` (any standalone git diff/PR/commit via `/code-review` or `/review`, logging missing hubs cleanly in `degraded_inputs`).
- **Read-Only Consent Gate:** Never mutate production source code when the user asked only to review; require explicit approval or `--fix` delegation via `audit-360`.

## 2. Deterministic Inventory -> 100% Coverage Review -> Multi-Model Tournament
1. **Step 1 — Cheapest-First Sieve & Deterministic Preview (`verify static` -> `test --changed` -> `review preview`):**
   - Run `iwish verify static --changed --summary` and `iwish test --changed --workers auto --summary` BEFORE spending LLM tokens, then run `iwish review preview --summary` (supports `--mode workspace|range|commit`, `--from`, `--to`, `--commit`) to obtain `(path, status)` checklist, `SIMPLICITY_DIFF_LENS` (`net_loc_delta`, new abstractions, `moving_parts_warning`), Wave 0.5 **Decision-1 Diff Pre-Sieve** (`iwish eval-rubric diff-sieve --shadow`, Shadow Mode), `rule_groups`, `risk_prepass_required`, `one_line_stack_context`, 3-layer `.iwish/adversarial-profile.yaml` summary, and Wave-0 sensors. Also verify `AC_TO_BEHAVIORAL_TEST` (`Given`/`When`/`Then` coverage) and optional `TARGETED_MUTATION_PROBE` (`iwish verify static --changed --mutate` / `mutation_score`) for non-trivial diffs.
   - Run `iwish review pack --mode r1 --summary` (or `--mode pointer` for external agent CLIs; `--mode r2` for Delta + 1-Hop rounds `>= 2` with fail-closed `guard_round2_stateless_review` and `<= 8000` char sanitized background cap).
2. **Step 2 — Vertical Diff Reasoning (`100%` File Accountability, Zero Corner-Cutting):**
   - Inspect EVERY `(path, status)` entry grouped by `rule_groups` (if `risk_prepass_required == true`, draft a brief risk-ranked reading plan first).
   - Audit every file against: (a) **Dual-Truth** (`story.md` EARS ACs + Hub contracts + approved plan milestones), (b) **scoped Pathology Classes (`required_in_scope_adps` vs `auto_exempt_candidates` emitted by `iwish review preview`) + Micro Edge-Case Classes `P1..P8`**, (c) **Layer 2 `stack_overlays`**, and (d) **Layer 3 `project_custom_rules`**.
   - **Auditor-Only `adp_14_attestation` Provenance:** ONLY the independent auditor authors `adp_14_attestation` entries (builders MUST NOT fabricate boilerplate JSON). Every `required_in_scope_adps` entry marked `CLEAN`/`PROVEN_ACT_ON` requires concrete `file:line`/symbol/command evidence; self-exempting a `required_in_scope` ADP as `NOT_APPLICABLE` requires a concise 1-line rationale; boilerplate copy-paste (`>= 4` identical `CLEAN` strings) is fail-closed rejected by `iwish review adjudicate`.
   - Re-anchor any mispositioned `(start_line == 0, end_line == 0)` findings by reading the target file directly; never fabricate line numbers.
3. **Step 3 — Mandatory `100%` Coverage Verification (`iwish review coverage`):**
   - Run `iwish review schema --summary` whenever inspecting live project-derived JSON schemas for `coverage`/`adjudicate`/`converge` (zero source-code guesswork).
   - Account for EVERY `(path, status)` item as `reviewed` or `skipped` (with mandatory concrete `skip_reason`), then run `iwish review coverage --report-file .iwish/state/scratch/code-review-report.json` until `coverage_rate == 100.0` (`PASS`).
4. **Step 4 — Cross-Family / Multi-Model Arena Tournament (`--tournament` / `--hybrid` / `risk_tier == 3` / Console `arena_arms`):**
   - Dispatch external CLI arms strictly via I-Wish 2.0 **`iwish cli stage-run --stage post_code_review --prompt "..."`** (honoring `cli_stage_bindings.post_code_review` and Console `step_overrides.arena_arms` — never raw ad-hoc `codex exec`) alongside independent native reviewers, then merge all arm JSON reports via **`iwish review adjudicate --inputs <arm1.json> <arm2.json> --summary`** (`Consensus / Complementary / Contradictions`, merged `reviewed_files`, and dependency-aware `patch_execution_plan`; or run `iwish arena judge` / `iwish arena graft` for cross-arm ranking and surgical grafts). Escalate contested `HIGH/CRITICAL` claims to `interrogate` (`M4`).
   - **Opt-In Parallel Upstream Profiler Perspective (`EL4CTEO/fast-anything`):** ONLY when the user has installed `fast-anything` (via Control Plane Optional Ecosystem & MCP Repos) and the diff modifies hot-path, algorithmic, or compute-heavy functions, run untouched `fast-anything` read-only (`fast_scan --explain` / `fast_scan` / `fast_status` / `fast_bench` on a sanitized workload) in parallel to contribute an independent empirical profiler/hotspot perspective alongside `code-review`; strictly skip (`0ms`, zero errors) whenever not installed.
5. **Step 5 — Bounded `RCP v1` Remediation Loop (`--fix`, 4 Fix Principles & Circuit Breaker):**
   - Strictly gated behind explicit `--fix` or user approval (preserving Read-Only Consent Gate when review-only was requested). When fixing `ACT_ON > 0` adjudicated findings, execute **`iwish review converge --report-file .iwish/state/scratch/code-review-report.json --round <N> --max-rounds 4 --run-id <run_id> --node-id <node_id> --summary`**:
     1. **Cluster Root Causes & Safe Parallel Patch Batches (`cluster_findings_by_root_cause` + `patch_execution_plan`):** Group sibling same-pattern defects into 1 surgical batch via `code-tdd`; parallelize ONLY disjoint `PARALLEL_DISJOINT_BATCHES` and serialize `SINGLE_WRITER_BATCHED` targets (coupled God-files, shared schemas/configs, wildcard `*` findings).
     2. **4-Condition Mechanical Auto-Fix Bar (`evaluate_mechanical_autofix_eligibility`):** Auto-patch directly iff localized (`<= 2` files, `<= 30` lines), zero schema/API/sealed-eval mutation, deterministically testable, and non-security/non-1-way-door; otherwise escalate via `Unified Inline Ask`.
     3. **Delta + 1-Hop Re-Audit (`iwish review pack --mode r2`):** Re-audit ONLY the patch delta + 1-hop callers + Fix-Induced Shims via `iwish cli stage-run --stage post_code_review --prompt "..."` (deferring out-of-scope nitpicks), then finish with `iwish test --workers auto --summary` once before closeout.
     4. **Hard Circuit Breaker & Structural Pivot:** Halt immediately with `Unified Inline Ask` on **`same_area_churn`** (or branch-scoped `cross_review_churn` / `attack_the_premise_required` -> `PIVOT_TO_STRUCTURAL_BOUNDARY`) or after **Cycle 4** (global cap `<= 6`).
   - **Threshold-Gated Visual PR Outline & Provenance Footer (`>= 5` Changed Files or Cross-Layer/API/Schema Diffs):** When preparing a PR summary or reviewing non-trivial changes (`>= 5` files, public API, or DB schema deltas), emit a compact `5–12` line grounded outline (*1-sentence Why*, `1–3` *Reviewer Warnings* or `- None.`, and a minimal ASCII/Mermaid diff shape of changed layers only) plus a Squash-safe **PR-Body Provenance Footer** (`<!-- iwish-provenance -->` with `Spec-Anchor: [@fr:...] / [@adr:...]` and `Decision-Summary: <1-3 line rationale>`).

## 3. Point-of-Need References
- [Dual-Truth, ADP-01..14, OCR 100% Coverage & Multi-Model Tournament Rubric](references/dual-truth-adp14-and-ocr-coverage-rubric.md)
