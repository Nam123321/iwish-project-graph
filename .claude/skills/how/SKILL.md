---
name: how
version: "2.10.0"
category: discovery
aliases: []
description: "Analyzes live codebase mechanics, call paths, and colocation rules into cited architecture reports without mutating files. Use when asking how a module works or where code belongs. For historical rationale use why; for guided tutorials use teach."
use_when:
  - "Answering 'How does module/feature X work?' by tracing real source files, call paths, and `specs/index.yaml` anchors"
  - "Answering 'Where should new code for Y live?' using repository topology and `colocation-profile.yaml` without editing any file"
do_not_use_when:
  - "Investigating historical git rationale or why an invariant exists (use `why`)"
  - "Delivering a progressive multi-source tutorial with incremental diagrams (use `teach`)"
  - "Reverse-engineering compiled binaries or closed bundles (use `rea`)"
provides_contracts:
  - report:inline-answer
outputs:
  - chat:inline-answer
consumes_contracts:
  - file:specs/index.yaml
default_tools:
  - "Dual-Surface Plane B tools: `iwish_discover`, `iwish_context_index`, `iwish_context_impact`, `iwish_reference_slice` (Interactive V10 MCP) or `iwish discover`, `iwish nav`, `iwish cgc`, `iwish impact` (Headless CLI)"
  - "Read-only workspace search (`rg`) and file reading (`read_file`)"
references:
  - references/codebase-mechanics-and-placement-rubric.md
---

# `how` — Read-Only Codebase Mechanics & Placement Scout

## 1. Primary Goal & Strict Read-Only Discipline
Answer **"How does X work?"** or **"Where should new code Y live?"** rapidly and accurately using real repository evidence (`0` file mutations, `0` speculative guesses). Works `100%` standalone even in brownfield repos without initialized Hubs (`degraded_inputs` noted cleanly).

## 2. Four-Step Mechanics & Placement Protocol
1. **Check SSOT Topology & Colocation First:** Inspect `specs/index.yaml` (via `iwish_context_index`) and `.iwish/colocation-profile.yaml` / `iwish.config.yaml` (when present) to orient across module boundaries and architectural layers.
2. **Optional Semantic Orient (`jg` / `jevgrep` when TypeSafe JEV + `jg` installed):** On large unfamiliar codebases, optionally run `jg "<behavioral how/where question>" .` first to locate candidate files, skipping cleanly in `0ms` when absent. Never use `jg` for exact symbol lookups (`rg`).
3. **Trace Real Symbols & Control Flow (`rg` + `read_file` + `iwish cgc`):** Read the actual entrypoints, callers, callees, and data contracts in `src/` — never infer behavior from filenames alone (see [Codebase Mechanics & Placement Rubric](references/codebase-mechanics-and-placement-rubric.md)).
4. **Verify Placement Boundaries (For "Where Does Y Belong?" Queries):** Match the target capability against existing layer invariants (e.g., acyclic imports, Plane A vs Plane B, domain colocation) and cite `>= 1` existing sibling module as precedent.
5. **Emit Concise Cited Report:** Return a crisp flow summary (`Entry -> Transform -> Persistence/Output`) with exact `file:line` citations and zero edits.

## 3. References (Progressive Disclosure)
- [Codebase Mechanics & Placement Rubric](references/codebase-mechanics-and-placement-rubric.md)
