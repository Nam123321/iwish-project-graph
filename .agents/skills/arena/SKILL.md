---
name: arena
version: "3.0.0"
category: consensus-council
aliases:
  - tournament
  - multi-solution-arena
description: "Runs parallel multi-solution worktree competitions, blind cross-family judging, and gem grafting into arena-verdict.md artifacts. Use when resolving competing designs. For eval suites use run-eval-suite; for debate use party-mode."
do_not_use_when:
  - "Running deterministic regression tests, golden datasets, or sealed eval scorecards (use run-eval-suite)"
  - "Debating ideas or reviewing an existing plan/diff without generating parallel implementations (use party-mode)"
  - "Routine single-path Tier 1 CRUD or localized styling changes (use code-tdd directly)"
provides_contracts:
  - file:.iwish/state/scratch/arena-verdict.md
outputs:
  - .iwish/state/scratch/arena-verdict.md
references:
  - references/arena-6step-graft-rubric.md
---

# Parallel Multi-Solution Arena & Surgical Graft (`arena` / `/tournament`)

## 1. Primary Goal & Standalone-First Parity
When an architectural design, algorithm, or UI/UX interaction has `>= 2` genuinely competing approaches and paper debate alone cannot settle which implementation is cleanest and fastest, dispatch $N \ge 2$ isolated candidates in parallel, judge them blind with an independent cross-family evaluator, pick **one most maintainable base**, and **surgically graft 1–2 superior gems** from losing arms rather than discarding their breakthroughs.
- **Zero Hardcoded Vendor Models:** Resolve candidate and judge models dynamically from `.iwish/bindings.yaml` and the active harness session (`allow_weaker_fallback: false` on the judge).
- **Standalone-First Parity:** Works on any standalone problem (`/arena <problem>`) or conditionally inside `plan-safe` / `architect` when `risk_tier >= 2` and competing designs remain deadlocked.

## 2. Three Standardized Arena Modes (`Type A / B / C`)
- **Type A — Multi-Approach (`pstack` Uncertainty Trigger):** When `confidence < 0.75` or `risk_tier >= 2` reveals `>= 2` viable technical/architectural options (`auto_arena_on_uncertainty: true`), propose `/arena` for production code or `/prototype-spike` for throwaway UX spikes via `Unified Inline Ask`.
- **Type B — Cross-CLI Arena (Zero Pre-Registration):** Combine Native Harness (`Arm A`) with any ready External CLI (`claude`, `codex`, `omp`, `pi`, `grok`) configured per Composite step or invoked ad-hoc (`/arena use codex to review alongside native and graft`; prefers native `review_subcommand` in review stages and headless mode otherwise).
- **Type C — Plugin / Opt-In Global Skill Arena:** Pair canonical I-Wish skill (`Arm A`) against an active Harness Plugin or user-opted-in Global Repo Skill (`Arm B`, `companion_role: arena_arm`) in isolated worktrees.

## 3. Six-Step Execution Protocol (`Frame -> Fan-out -> Judge -> Pick Base -> Graft -> Verify`)

1. **Frame (Lock Identical Spec & Rubric First):**
   - Define the exact goal, hard invariants, `target_files` boundary, non-functional metrics (latency, memory, readability, edge-case handling), and verifiable pass/fail checks before spawning any candidate.
2. **Parallel Isolated Fan-out ($N \ge 2$):**
   - Dispatch candidates into isolated workspaces (`Native Harness First`: Antigravity `/swarm` `workspace:"share"`, Claude `Task(worktree)`, Codex `spawn_agent`, or Plane B `iwish worktree` fallback). Every arm starts from the identical base SHA and identical framed spec.
3. **Blind Cross-Family Judge:**
   - Strip arm/model identities (`Arm A`, `Arm B`, `Arm C`) and invoke an independent judge (`iw-auditor`, cross-family model preferred) to run the verification checks and score each arm across correctness, simplicity/maintainability, failure handling, and performance.
4. **Pick One Maintainable Base (Never Frankenstein-Merge):**
   - Select the single arm with the cleanest structure and strongest correctness as the **Base Branch** — never merge two incompatible architectures blindly.
5. **Surgical Graft (`1–2` Gems Max):**
   - Identify concrete superior techniques from losing arms (e.g., a tighter edge-case guard, clearer data structure, or faster hot-path helper) and cherry-pick/graft them surgically onto the Base Branch while preserving architectural coherence.
6. **Unified Verification & Cleanup:**
   - Run full verification on the final grafted solution (`iwish test`, `iwish verify static --changed`, `iwish gate`), record the concise verdict & graft ledger in `.iwish/state/scratch/arena-verdict.md`, and clean up discarded candidate worktrees (`iwish worktree release` / `prune`).

## 4. Opt-In 3-Arm Formal Verification Arena (When Verifying `risk_tier >= 2` Protocols)
- **Zero-Install Default:** By default, run **Arm A** (native I-Wish `formal-verify` + host harness). Before dispatching external challengers, query `ToolingAndPortRegistry.build_formal_arena_consent_prompt()` (`Unified Inline Ask`, honoring `DEFERRED` Zero-Nag).
- **Opt-In 3-Arm Specialization (Isolated Worktrees Only):**
  - **Arm A (Canonical SSOT Baseline):** 8 Hubs + `specs/formal/ledger.tsv` + `CORRESPONDENCE.md`.
  - **Arm B (`100x-engineer-skill` Tier 2A):** Explicit-state BFS over pure functions + `verify gaps` + seeded red proof.
  - **Arm C (`opum-ai/proof-skills` Tier 3):** Frozen TLA+/Lean 4 + `MC_bug`/`MC_sanity` + deterministic real-code repro.
- **Empirical Adjudication & Graft:** Award base victory only to the arm with verified real-code repros or non-vacuous zero-`sorry` proof coverage, then graft winning invariants/repros back into `specs/formal/ledger.tsv`.

## 5. Trigger Points & Point-of-Need Reference
- **Auto-Suggested In:** `plan-safe` Node 3/4 and `architect` ONLY when `risk_tier >= 2` and `>= 2` competing implementations remain unresolved (never run by default on straightforward Tier 1 stories).
- [6-Step Arena Framing, Blind Rubric, Surgical Graft Discipline & Worktree Cleanup](references/arena-6step-graft-rubric.md)
