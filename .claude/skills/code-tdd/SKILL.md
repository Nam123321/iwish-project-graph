---
name: code-tdd
version: "2.9.0"
category: core-sdlc
aliases:
  - tdd-impl
description: "Implements vertical-slice production code and RED-to-GREEN tests from approved Story contracts across DB, API, and UI/CLI surfaces. Use when executing Stage 3B coding or fixing defects. For planning use plan-safe; for audits use audit-360."
outputs:
  - .iwish/state/eval-report.json
references:
  - references/vertical-slice-tdd-and-outcome-capsule.md
---

# Vertical-Slice Behavior-First TDD Implementation (`code-tdd`)

## 1. Primary Goal
Deliver clean, working, end-to-end production code and real behavior-driven tests in the same vertical wave — satisfying the Story's EARS Acceptance Criteria and `.impl-plan.json` contract from persistence through API/service logic to the mounted UI or CLI Composition Root.

## 2. Domain Principles & Minimum Quality Floor

1. **Inspect-Before-Write & 3-Layer Adversarial Self-Defense:**
   - Read existing domain services, schemas, route constants, **`.iwish/adversarial-profile.yaml` (`ADP-01..14` + Stack Overlays + `project_custom_rules`)**, and Slot 4 `Reasoning Lessons` before creating any file or helper. When `confidence < 0.75` across `>= 2` competing implementation approaches (`auto_arena_on_uncertainty: true`), surface `/arena` or `/prototype-spike` via `Unified Inline Ask` rather than guessing blindly.
   - Reuse canonical `(verb, domain_noun)` owners (`OWNS/MUTATES`); never create parallel `_v2` / `*New` clone services or unmounted `*PageNew` components (`G-SPLIT-BRAIN-AND-REACHABILITY`).

2. **Behavior-First `RED -> GREEN` TDD (Test Behavior, Not Implementation):**
   - Sequence work into small verifiable units: write failing behavioral tests (`RED` via `iwish test` / `iwish eval run --tier fast_in_turn`) covering happy paths, `>= 1` `[EDGE-CASE]` negative/boundary/auth rejection per contract, and `M1` SHA-256 sealed black-box probes (`tests/eval/sealed/probes/`) without tampering with sealed files.
   - Mock ONLY true external third-party boundaries (remote HTTP gateways, SMTP, LLM APIs, wall-clock/RNG); run internal Producer -> Consumer seams, DB repositories, and DTO serializers unmocked (`ADP-11`).
   - Implement real persistence, fail-closed `tenant_id` / RLS filtering (`ADP-07`), exact integer/decimal money arithmetic, deterministic `data-testid` attributes on interactive UI elements, and Host Shell route mounting (`G-HOST-SHELL-INTEGRITY`) until `GREEN` passes with `0` regressions.

3. **Natural Idiomatic Craftsmanship (Zero Artificial Line-Count Ceilings):**
   - Apply `.iwish/skill-packs/code-craftsmanship/engineering-principles.md`: size functions naturally to domain cohesion (**never** fragment a clear domain workflow into tiny pass-through wrappers to hit an arbitrary line limit).
   - Never mask errors with silent `except Exception: pass` (`ADP-14` / `G-ANTI-SWALLOWED-BUG`), Rust `.unwrap()` on untrusted inputs, or unticketed `@ts-ignore` / `eslint-disable` / `# noqa` / `#[allow(...)]` / `//nolint` muzzles (`ADP-12`).

4. **Non-Vacuous Tests & Anti-Compensation Discipline:**
   - Every new test MUST be able to fail (capture real `RED` failure first; ban vacuously passing empty loops, mock-masking, or sleep workarounds). Fix at the root cause rather than adding downstream compensation flags/retries/fallbacks.
   - Verify the finished vertical slice end-to-end against **Inner-Loop Light** (`iwish test --changed --workers auto` or `--since <base_ref>`, `iwish verify static --changed --summary`, and `iwish gate --profile outcome --summary`) between edit waves; reserve **Exit Gate Heavy** (`iwish sync`, full `iwish gate`, full `iwish test --workers auto --summary`) for final story handoff to `code-review` / `audit-360` (`S7`).
   - **Parallelism & Scoping Reflex:** Use `iwish test --changed` / `--since` during inner-loop TDD (`iwish test --workers auto` for suites `>= 4` files), and parallelize multi-finding patches ONLY when `patch_execution_plan` confirms disjoint target/caller/test sets.

## 3. Point-of-Need References
- [Vertical-Slice Wiring Invariants, Anti-Pathology Checklist & OutcomeCapsule Execution](references/vertical-slice-tdd-and-outcome-capsule.md)
