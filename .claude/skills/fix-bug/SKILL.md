---
name: fix-bug
version: "2.10.0"
category: implementation
aliases: []
description: "Resolves root-cause defects via SBRP RPN triage, causal chain proof, RED-to-GREEN tests, and 3-hop sibling sweeps into patch reports. Use when fixing bugs. For cleanup use refactor-code."
use_when:
  - "Investigating and fixing any functional defect, regression, crash, or QA-rejected bug across UI, API, or CLI surfaces"
  - "Running FMEA RPN triage, 2x live repro, Causal Chain proof (`A -> B -> C -> Bug`), Convergent vs Divergent contract triage, and 3-Hop sibling pattern sweeps"
do_not_use_when:
  - "Refactoring healthy code while preserving 100% external behavior (use refactor-code)"
  - "Triaging active staging/production alert storms or DB rollback vetoes before patching (use incident-ops)"
  - "Investigating agent tracelog, ReAct drift, subagent bypasses, or hook denies without product code bugs (use trace-rca)"
  - "Implementing net-new greenfield features or multi-file stories (use build-story or fast-patch)"
provides_contracts:
  - file:.iwish/state/fast-patch-triage.json
  - file:.iwish/state/static-verification-report.json
outputs:
  - .iwish/state/fast-patch-triage.json
  - .iwish/state/static-verification-report.json
consumes_contracts:
  - file:iwish.config.yaml
  - file:specs/index.yaml
default_tools:
  - "Dual-Surface Plane B tools: `iwish_context_impact`, `iwish_verify_static_check`, `iwish_sync_ssot`, `iwish_memory_admit`, `iwish_verify` (Interactive V10 MCP) or `iwish impact <id>`, `iwish test`, `iwish verify static --changed`, `iwish sync --from-code`, `iwish evolve admit-lesson`, `iwish gate` (Headless CLI)"
  - "Native workspace search (`rg`), git log/branch checks, surgical `edit_file`, and `ask_question` (`Unified Inline Ask`)"
references:
  - references/sbrp-causal-chain-and-sibling-sweep.md
---

# `fix-bug` — Root-Cause Defect Investigation, SBRP & 3-Hop Sibling Sweep

## 1. Primary Goal & Standalone-First Parity
Eliminate reported software defects permanently at their verified root cause without speculative shotgun edits, contract regressions, or unpatched sibling copies. Operates `100%` standalone from any bug report, failing test, QA defect ledger entry, or `/incident-ops` Hotfix Brief (`degraded_inputs` logged cleanly if optional Hubs are uninitialized).

## 2. Six-Step Root-Cause Protocol
1. **Main-Branch & Open-PR Pre-Check (`pstack/bug-fix`):** Inspect `git log -n 20` and active branches/PRs first to confirm the bug was not already fixed upstream before investigating. Also accepts verified `PROVEN_ACT_ON` security findings handed off from `/audit-360` or `/bughunter` (`.iwish/receipts/bughunter-latest.receipt.json`) without forcing standalone full-repo scans.
2. **2x Surface Reproduction:** Reproduce the defect reliably (`>= 2` consecutive runs) on the true failing surface (UI, API, or CLI), capturing exact stack traces, inputs, and environment state.
3. **FMEA `RPN = S * O * D` & SBRP Triage:** Score Severity, Occurrence, and Detection (`Lite < 15`, `Standard 15..59`, `Full >= 60`) and log `.iwish/state/fast-patch-triage.json` (see [SBRP Triage, Causal Chain & 3-Hop Sibling Sweep Rubric](references/sbrp-causal-chain-and-sibling-sweep.md)).
4. **Bisect Hypothesis & Causal Chain Proof (`A -> B -> C -> Bug`):** Narrow hypotheses empirically using targeted probes/logs (reverting every disproven probe cleanly) until the exact `file:line` causal chain is verified. Classify **Convergent** (code violates existing spec -> fix code) vs. **Divergent** (spec/contract itself must change -> pause via **`Unified Inline Ask`** before mutating contracts).
5. **RED-First Regression Test, Anti-Compensation & `Attack the Premise`:** Write `>= 1` non-vacuous failing regression test BEFORE editing production code. Fix strictly at the root cause: NEVER add downstream compensation (silent fallback, retry, timeout, or flag masking an unfixed cause) and preserve frozen unrelated behavior. If a second fix fails the same gate or introduces a second bug in new code, pause edits and run **`Attack the Premise`** (state the shared wrong assumption + 1 falsifying probe) before round 3.
6. **3-Hop Sibling Pattern Sweep & Verification:** Traverse `1..3` hops via `iwish_context_impact` (`iwish impact <id>`) and `rg` across the repo to patch every sibling sharing the exact bug class. Between fix iterations use **Inner-Loop Light** (`iwish verify static --changed --summary`, `iwish test --changed` / `--since <base_ref>`, and `iwish gate --profile outcome --summary`); at final sign-off run **Exit Gate Heavy** (`iwish sync --from-code`, full `iwish gate`, full `iwish test --workers auto --summary`); optionally invoke `code-review` on high-RPN fixes and persist recurring RCAs via `reflect`.
   - **Parallelism & Scoping Reflex:** Fan out independent 3-hop sibling reads/probes in parallel, verify with `iwish test --changed` (or `iwish test --workers auto` for `>= 4` files), and patch multi-file siblings concurrently only when files and tests are strictly disjoint.

## 3. References (Progressive Disclosure)
- [SBRP Triage, Causal Chain & 3-Hop Sibling Sweep Rubric](references/sbrp-causal-chain-and-sibling-sweep.md)
- Canonical Epistemic & Causal Kernel Protocol: `iwish://protocol/causal-rca-protocol.md` (strict `[FACT]` vs `[HYPOTHESIS]` tagging)
