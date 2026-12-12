---
name: why
version: "2.10.0"
category: discovery
aliases: []
description: "Extracts historical design rationale via git log, ADR anchors, and memory lessons into cited archaeology reports without mutating files. Use when asking why code or thresholds exist. For mechanics use how; for tutorials use teach."
use_when:
  - "Answering 'Why does this guard, threshold, workaround, or architecture exist?' before modifying or deleting legacy logic (Chesterton's Fence)"
  - "Tracing commit history (`git log -S`/`-L`), `[@adr:*]` anchors, and `lessons-ledger.jsonl` while separating verified facts from inferences"
do_not_use_when:
  - "Tracing current runtime call paths or where to place new code (use `how`)"
  - "Recovering multi-day session progress across transcripts (use `recall`)"
provides_contracts:
  - report:inline-answer
outputs:
  - chat:inline-answer
consumes_contracts:
  - file:specs/index.yaml
default_tools:
  - "Dual-Surface Plane B tools: `iwish_discover`, `iwish_context_impact`, `iwish_reference_slice` (Interactive V10 MCP) or `iwish discover`, `iwish impact` (Headless CLI)"
  - "Read-only git archaeology (`git log -S`, `git log -L`, `git blame`, `git show`) and file reading (`read_file`)"
references:
  - references/archaeology-and-chestertons-fence-rubric.md
---

# `why` — Read-Only Historical Archaeology & Chesterton's Fence Guard

## 1. Primary Goal & Fact-vs-Inference Separation
Prevent accidental removal of load-bearing safeguards ("Chesterton's Fence") by uncovering the true historical reason a piece of code, constraint, or threshold exists (`0` file mutations). Strictly separate **Verified Historical Facts (`FACT`)** backed by commit/ADR/lesson evidence from **Inferences (`HYPOTHESIS`)**.

## 2. Four-Step Archaeology Protocol
1. **Git Origin Trace (`git log -S` / `git log -L` / `git show`):** Locate the exact commit(s) that introduced or modified the target line, guard, or constant, reading the full commit message and surrounding diff context.
2. **ADR & Spec Anchor Lookup:** Search `specs/ARCHITECTURE.md`, `specs/index.yaml`, and `iwish_context_impact` for linked `[@adr:*]`, `[@nfr:*]`, or `[@insight:*]` anchors explaining the trade-off.
3. **Memory & Lesson Cross-Check:** Query `iwish_discover(query=..., kind="lesson")` across `.iwish/memory/{lessons-ledger,heuristics}.jsonl` (`iwish://memory/slot4`) for past bug/incident RCAs that birthed the rule.
4. **Emit Tagged Rationale Report:** Present **(a) Verified Historical Facts (`FACT` + commit SHA / ADR / lesson ID)**, **(b) Explicit Inferences (`HYPOTHESIS`)** when history is incomplete, and **(c) Safe-to-Change Conditions** (see [Archaeology & Chesterton's Fence Rubric](references/archaeology-and-chestertons-fence-rubric.md)).

## 3. References (Progressive Disclosure)
- [Archaeology & Chesterton's Fence Rubric](references/archaeology-and-chestertons-fence-rubric.md)
