---
name: refactor-code
version: "2.10.0"
category: implementation
aliases:
  - refactor-story
description: "Executes behavior-preserving code and story refactors via Feathers tests, Safeguard E4, and Zero-Clone Decommission into ledger artifacts. Use when cleaning structure. For bugs use fix-bug."
use_when:
  - "Improving readability, modularity, or architecture of existing code without altering external behavior (`GREEN -> REFACTOR -> GREEN`)"
  - "Refactoring a `completed`, `in_review`, or `qa_rejected` Story using Macro Hub living baselines (`Safeguard E4`), Feathers characterization tests, and Zero-Clone Decommission"
do_not_use_when:
  - "Fixing functional defects that change broken runtime behavior (use fix-bug)"
  - "Editing unimplemented `draft` or `ready` backlog stories (use epic-sync)"
  - "Changing product requirements, FRs, or architecture topology mid-flight (use pivot-scope)"
provides_contracts:
  - file:.iwish/state/decommission-ledger.json
  - file:.iwish/state/static-verification-report.json
outputs:
  - .iwish/state/decommission-ledger.json
  - .iwish/state/static-verification-report.json
consumes_contracts:
  - file:iwish.config.yaml
  - file:specs/index.yaml
default_tools:
  - "Dual-Surface Plane B tools: `iwish_ops_qa_doctor(sub_action=\"verify_decommission\")`, `iwish_verify_static_check`, `iwish_sync_ssot`, `iwish_verify` (Interactive V10 MCP) or `iwish ops verify-decommission --ledger <path>`, `iwish test`, `iwish verify static --changed`, `iwish sync --from-code`, `iwish gate` (Headless CLI)"
  - "Native workspace search (`rg`), surgical `edit_file`, and test runner"
references:
  - references/feathers-subtract-and-decommission-rubric.md
---

# `refactor-code` — Behavior-Preserving Refactoring, `Safeguard E4` & Zero-Clone Decommission

## 1. Primary Goal & Standalone-First Parity
Reduce cognitive complexity and structural debt while preserving **`100%` of externally observable behavior** (`GREEN -> REFACTOR -> GREEN`), eliminating legacy clones and split-brain shims in a single clean wave. Works standalone on any module or completed Story (`degraded_inputs` logged cleanly when optional Hubs are absent).

## 2. Five-Step Behavior-Preserving Protocol
1. **Backlog Guard & `Safeguard E4` Living Baseline (When Targeting a Story):** Refuse `draft`/`ready` stories (route to `/epic-sync`). Pull living Macro Hub baselines (`specs/DATA_AND_API.md`, `specs/DESIGN.md`, `specs/ARCHITECTURE.md`), demote stale assumptions (`FACT -> HYPOTHESIS`), apply surgical `edit_file` hunks only, and set status `completed -> refactored`.
2. **Feathers Characterization Tests (`GREEN` Lock):** Before changing structure, author and pass `>= 1` characterization test pinning current externally observable outputs, errors, and edge behaviors.
3. **Subtract Before You Add (`pstack/refactoring` & Law 10: `The One`):** Remove dead code, redundant wrappers, and unused branches FIRST before introducing new abstractions. When a verified `specs/formal/ledger.tsv` rule (`holds`) + `CORRESPONDENCE.md` exists (`W4` Proof-Guided Simplification), audit each assumption along 3 paths: **Remove** when enforced internally by types/DB constraints, **Downgrade to alert/assert** when conventional, or **Keep** on trust boundaries (external input, auth/RLS, wire validation). Verify `< 30s` readability or revert cleanly.
4. **Migrate Callers & Zero-Clone Decommission (1-Wave Cutover):** Migrate `100%` of callers to the canonical symbol/module and delete superseded `v1`/`*_v2`/`*-legacy` files immediately — never leave compatibility shim shells that create Split-Brain. Record removed files/symbols in `.iwish/state/decommission-ledger.json` and verify `0` orphaned references via `iwish_ops_qa_doctor(sub_action="verify_decommission")` (`iwish ops verify-decommission --ledger .iwish/state/decommission-ledger.json`).
5. **Static, Test & SSOT Verification:** Re-run full characterization + unit tests (`GREEN`), `iwish_verify_static_check`, `iwish_sync_ssot(from_code=True)`, and `iwish_verify` (`iwish gate`).

## 3. References (Progressive Disclosure)
- [Feathers Characterization, Subtract-Before-Add & Zero-Clone Decommission Rubric](references/feathers-subtract-and-decommission-rubric.md)
