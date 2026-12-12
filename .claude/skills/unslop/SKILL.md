---
name: unslop
version: "2.9.0"
category: verification
aliases: []
description: "Audits and reconciles AI-slop phrasing across spec, PR, and report artifacts using Diataxis and STE rules. Use when triggered by slop sensors or polishing specs. For code muzzles use no-comments."
do_not_use_when:
  - "Removing code comments or linter suppression muzzles in source files (use no-comments)"
  - "Auditing code correctness, security, or contract drift (use code-review or audit-360)"
provides_contracts:
  - file:.iwish/state/scratch/unslop-report.md
outputs:
  - .iwish/state/scratch/unslop-report.md
references:
  - references/33-slop-patterns-and-ste-guide.md
---

# Technical Prose & Anti-Slop Editor (`unslop`)

## 1. Primary Goal & Deterministic Sensor Trigger
Eliminate generic AI-slop phrasing (throat-clearing filler, inflated buzzwords, sycophantic padding, vague `-ing` clauses) across Markdown specs, PR descriptions, commit messages, and review reports, tightening every sentence into crisp **Diátaxis + Simplified Technical English (STE)** without stripping genuine technical domain terminology.
- **Deterministic Sensor Trigger (Zero Miss, `0ms` Skip When Clean):** Triggered automatically via `jit_directive: UNSLOP_REQUIRED` whenever Plane B's `evaluate_unslop_hygiene()` sensor in `iwish review preview --summary` or `audit-360` Wave 0 reports `slop_hits > 0` on modified `.md` specs/docs/PR descriptions — skipped in `0ms` when `slop_hits == 0`. Also callable directly via `/unslop <path>`.

## 2. Semantic Editing Protocol (Beyond Blind Regex)
1. **Inspect Plane B Sensor Findings:** Check `sensors.slop_files` from `iwish review preview --summary` (or inspect target `.md` / PR text directly).
2. **Apply Semantic Anti-Slop Edits (33 Patterns -> Crisp Technical Facts):**
   - Cut throat-clearing openers (*"Let's delve into"*, *"In today's fast-paced landscape"*, *"It is important to note that"*).
   - Replace inflated adjectives (*"comprehensive tapestry"*, *"seamless synergy"*, *"robust leverage"*) with concrete, falsifiable engineering facts (exact numbers, paths, failure modes, constraints).
   - Apply **STE 1-Idea-Per-Sentence** & **Active Voice**: name the exact actor (`Plane B`, `Postgres RLS`, `WorktreeCoordinator`) and action.
   - Apply **Diátaxis Clarity**: keep reference specs scannable (tables/bullets), keep tutorials sequential, keep explanations focused on *why*.
3. **Defensive-Caveat Taxonomy (`DROP | CALIBRATE | RELOCATE | KEEP`) & Domain Preservation Guard:**
   - Classify every hedging clause explicitly: **`DROP`** hollow AI throat-clearing, **`CALIBRATE`** exaggerated superlatives to measured numbers, **`RELOCATE`** edge-case caveats into reference docs or footnotes, and **`KEEP`** load-bearing security, failure, and contractual invariants.
   - Never mangle genuine domain nouns, API symbols, error codes, or SSOT semantic anchors (`[@fr:*]`, `[@adr:*]`, `[@entity:*]`, `<!-- BEGIN AUTO-UPSERT:... -->`).
4. **Verify Clean Re-Scan:** Re-run `iwish review preview --summary` to confirm `slop_hits == 0` and record before/after summary in `.iwish/state/scratch/unslop-report.md`.

## 3. Point-of-Need References
- [33 AI-Slop Tells, Diátaxis Quadrants & STE Rewrite Guide](references/33-slop-patterns-and-ste-guide.md)
