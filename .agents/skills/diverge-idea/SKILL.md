---
name: diverge-idea
version: "2.9.0"
category: ideation-and-brainstorming
aliases:
  - divergent-ideator
description: "Generates lateral product hypotheses, Six Paths Blue Ocean angles, and non-customer wedges into structured ideation artifacts. Use when breaking tunnel vision or exploring pivots. For narrowing scope use clarify-intent."
do_not_use_when:
  - Convergently restating ambiguous user intent, falsifiable success checks, or Anti-Goals -> use `clarify-intent`
  - Implementing or modifying code, scripts, or database schemas -> use `build-story` (`iw-builder`) or `optimize-loop`
provides_contracts:
  - schema:idea-survivors-ledger.v1
  - anchor:[@insight:PREMISE_CHALLENGE]
outputs:
  - .iwish/state/scratch/ideation-*.json
  - .iwish/state/scratch/ideation-*.md
  - .iwish/state/scratch/ideation-*.jsonl
---

# `diverge-idea` — Lateral Thinking, TRIZ & Six Paths Ideator (`[@pattern:PURE-DIVERGENT]`)

## 1. Zero-Mutation Sandbox & Standalone-First Parity
Never modify `src/**`, database schemas, config files, or `specs/*.md` (`0%` `src/**` mutation); write ephemeral candidates strictly inside `.iwish/state/scratch/ideation-<id>.{json,md,jsonl}`.
- **Standalone-First Parity:** Works `100%` standalone from any direct prompt, Brownfield expansion question, or loop regression log without requiring an active Flow or `.iwish/state/loop-state.json` (inspecting live workspace context and recording missing state in `degraded_inputs`).

## 2. Verbalized Sampling: 5 Lateral Lenses, TRIZ Contradictions & Blue Ocean Six Paths
Generate `>= 3` distinct hypotheses per lens (`>= 15` raw candidates yielding **`>= 5` structurally distinct directions**) to break mode collapse:
1. **L1 (`First-Principles`):** Strip inherited abstractions; rebuild from physical, data, and latency invariants.
2. **L2 (`Inversion`):** Design how to guarantee the worst failure mode to expose unexamined assumptions.
3. **L3 (`TRIZ` Contradiction Inversion + False-Compromise Pre-Check):** Check first whether constraints form a genuine contradiction; if not, emit **`"No false compromise detected — optimize directly"`** instead of forcing artificial inversions. When a real `Improving vs Worsening` pair exists, separate in Time, Space, Whole/Parts, or Asymmetry and explicitly state every survivor's **Secondary Operational Liabilities**.
4. **L4 (`Cross-Domain Analogy`):** Import proven mechanisms from distributed consensus, immunology, hardware pipelining, or market clearinghouses.
5. **L5 (`Extreme Constraint Stress-Test`):** Compress latency, memory, or token budgets sharply to surface minimal structural designs.
6. **Blue Ocean Six Paths Synthesis:** Reconstruct boundaries across substitute industries, strategic groups, buyer chains, complementary offerings, functional-emotional orientation, and secular trends.

## 3. Idea Survivors Ledger & Stall / Brownfield PER Pivot Triage
- **Survival Filter (`Idea Survivors Ledger`):** Prune raw candidates against `Contrarian Value` (`>= 1` `[@insight:PREMISE_CHALLENGE]`), `Non-Destructive Feasibility`, and `Distinct Vectors`, then append POSIX-locked 1-line JSONL records (`idea_id`, `lens`, `hypothesis`, `triz_contradiction`, 6D `tradeoff_vector`, `contrarian_degree`) to `.iwish/state/scratch/ideation-<uuid>.jsonl`.
- **Loop Stall & Brownfield PER Triage:** On `/optimize-loop` stalls (`stall_streak >= 2`), propose `>= 3` orthogonal `L1/L2/L3` pivots rather than minor patch tweaks; on Brownfield Project Expansion Reviews (`PER`), score *Research Alignment*, *Pivot Type*, *Technical/Security Blast Radius*, and *UX/YAGNI Complexity* before any spec mutation.

## 4. References
- [lateral-lenses-and-anti-mode-collapse.md](references/lateral-lenses-and-anti-mode-collapse.md)
