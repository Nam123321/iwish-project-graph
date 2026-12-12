---
name: prototype-spike
version: "2.10.0"
category: implementation
aliases:
  - prototype
  - spike
description: "Builds isolated throwaway spikes with 2-3 variant switchers into scratch artifacts to settle UX or tech unknowns empirically. Use when prototyping options fast. For production stories use build-story."
use_when:
  - "Rapidly prototyping 2-3 competing UX layouts, interaction models, or technical feasibility spikes to settle a design question empirically"
  - "Exploring throwaway experiments under `.iwish/state/scratch/proto-*` or `proto/*` without polluting production `src/` or triggering release gates"
do_not_use_when:
  - "Shipping production code directly into `src/` or `main` (use build-story or fast-patch)"
  - "Running scored multi-worktree algorithmic bake-offs with blind judging (use arena)"
provides_contracts:
  - file:.iwish/state/scratch/proto-*/README.md
outputs:
  - .iwish/state/scratch/proto-*/README.md
consumes_contracts:
  - file:iwish.config.yaml
default_tools:
  - "Native file creation inside `.iwish/state/scratch/proto-<slug>/`, local preview verification, and `ask_question` (`Unified Inline Ask`)"
  - "Dual-Surface Plane B tools: `iwish_discover`, `iwish_ops_qa_doctor(sub_action=\"clean_scratch\")` (Interactive V10 MCP) or `iwish ops clean-scratch --pattern 'proto-*'` (Headless CLI)"
references:
  - references/throwaway-spike-and-variant-switcher.md
---

# `prototype-spike` — Isolated Throwaway Spikes & Multi-Variant Exploration

## 1. Primary Goal & `DO_NOT_MERGE_SPIKE` Isolation
Answer high-uncertainty UX or technical feasibility questions empirically in minutes by building an isolated, throwaway spike with **`2–3` directly comparable variants** inside `.iwish/state/scratch/proto-<slug>/` (or throwaway branch `proto/*`), strictly stamped `DO_NOT_MERGE_SPIKE` so scratch experiments never leak into production `src/`.

## 2. Four-Step Empirical Spike Protocol
1. **Frame the Single Question & Bound (`<= 2` Rapid Attempts):** State the exact hypothesis or UX trade-off to settle and the pass/fail signal in `.iwish/state/scratch/proto-<slug>/README.md` with an explicit `DO_NOT_MERGE_SPIKE` banner.
2. **Exhaust the Design Space (`2–3` Variant Switcher — `pstack/prototype`):** Instead of building a single guess, expose a lightweight toggle/switcher across `2–3` distinct behavioral or visual variants (e.g., Variant A vs B vs C) so the user can feel real trade-offs side-by-side (see [Throwaway Spike Isolation & Variant Switcher Rubric](references/throwaway-spike-and-variant-switcher.md)).
3. **Evaluate & Decide (`Unified Inline Ask`):** Present empirical findings (latency, ergonomics, failure edges) via `Unified Inline Ask` with `(Recommended)` first and Manual Input to pick a direction or discard the spike.
4. **Clean Graduation or Disposal:**
   - **Graduate:** Hand the winning insight and requirements into `/spec-story` or `/build-story` (re-implemented cleanly with TDD — never copy-pasted unverified from scratch).
   - **Dispose:** Clean up `.iwish/state/scratch/proto-<slug>/` (`iwish ops clean-scratch --pattern "proto-*" --older-than-days 0`) once resolved.

## 3. References (Progressive Disclosure)
- [Throwaway Spike Isolation & Variant Switcher Rubric](references/throwaway-spike-and-variant-switcher.md)
