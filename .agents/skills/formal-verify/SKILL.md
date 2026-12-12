---
name: formal-verify
version: "2.9.0"
category: quality-and-verification
aliases:
  - formal-verification
  - statechart
  - tla-check
description: "Authors and runs formal TLA+, Alloy, or property-based invariant checks into verifiable proof artifacts for critical state machines. Use when validating billing or RLS invariants. For unit tests use code-tdd; for audits use audit-360."
do_not_use_when:
  - "Testing ordinary stateless CRUD endpoints, UI components, or standard integration pipelines (use run-eval-suite or code-tdd)"
  - "Auditing repository code structure, AST rules, or schema-to-code alignment (use audit-codebase-drift or audit-360)"
provides_contracts:
  - file:specs/QUALITY_AND_RELEASE.md
  - file:specs/formal/README.md
outputs:
  - specs/QUALITY_AND_RELEASE.md
  - specs/formal/README.md
references:
  - references/tla-tlc-statechart-and-mutation-rubric.md
  - references/compositional-ledger-and-proof-ladder.md
---

# Formal Verification, Non-Vacuity Mutation & Statechart Proof (`formal-verify`)

## 1. Primary Goal & Risk-Tier Triggering
Prove mathematical safety and liveness invariants via our **4-Tier Verification Ladder** (`Tier 1 0s` -> `Tier 2A Compositional Blocks/Seams BFS, CrossHair, Hypothesis, fast-check, Schemathesis` -> `Tier 3A Quint/TLA+ 3-config` -> `Tier 3B Lean 4 + Trust Audit`) for critical business logic, state machines, and concurrency protocols.

## 2. Git-Tracked Ledger, Compositional Modeling & Real-Code Repro Gate
1. **Coverage & Ledger (`iwish formal` / `iwish_verify`):** Check `iwish formal cover --paths <files>` (`NO RULE` triggers verification or explicit `waive`). Track properties in `specs/formal/ledger.tsv` (`iwish formal add|run|sync|amend|retire`) with SHA-256 `covers_hash`, mandatory seeded-defect evidence (`specs/formal/red/<id>.txt` matching `^FAIL\s+\S`), and strict honesty (`BOUNDED` truncations forbid `exhaustive` and liveness pass claims).
2. **`create` Mode (Pre-Code Proof & 3-Config Non-Vacuity):**
   - For Tier 2A, run `FormalModelVerifier.explore_compositional_blocks()` + `verify_block_seam()` directly over pure domain functions (`!action` guard probe + Tarjan SCC strong fairness).
   - For Tier 3A/3B, freeze `Properties.tla`/`Properties.lean`, author 3 configs (`MC.cfg` pass, `MC_bug.cfg` fail, `MC_sanity.cfg` reachability witness), tag actions `src: path:start-end` in `CORRESPONDENCE.md`, verify `iwish formal correspondence`, and audit Lean 4 via `iwish formal trust-audit`.
3. **`check` Mode & Real-Code Repro Gate:**
   - Never promote a model-checker counterexample to `CODE_BUG` until a deterministic reproduction fails against unmodified real code; log unreproduced traces as `SUSPECTED`.
4. **`maintain` Mode (4-State Drift & Proof-Guided Subtraction):**
   - Run `iwish formal status --summary` + `iwish gate` (`G-FORMAL-LEDGER-INTEGRITY`); classify drift (`SYNCED | MODEL_DRIFT | CODE_BUG | SPEC_SUPERSEDED`), and feed verified invariants into `/refactor-code` Proof-Backed Simplification (`W4`).

## 3. Point-of-Need Reference
- [TLA+ Formal Verification, TLC Statechart, Non-Vacuity Mutation & 4-State Drift Rubric](references/tla-tlc-statechart-and-mutation-rubric.md)
- [Compositional Verification Ladder, Git-Tracked Property Ledger & Lean Trust Audit](references/compositional-ledger-and-proof-ladder.md)
