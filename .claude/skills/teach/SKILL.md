---
name: teach
version: "2.10.0"
category: discovery
aliases: []
description: "Synthesizes progressive, cited explanations of complex systems from code, ADRs, radar, knowledge packs, and lessons into pedagogical reports. Use when explaining architecture or large PRs. For quick catch-up use ketchup; for raw call paths use how."
use_when:
  - "Explaining a complex subsystem, multi-agent workflow, or large PR progressively so engineers or founders understand both mechanics and design rationale"
  - "Synthesizing grounded explanations with mandatory citations across Code/Hubs, Git/ADRs, Horizon Radar, Knowledge Packs/Library, and Lessons, with optional deep-dive visual companions"
do_not_use_when:
  - "Giving a `<100`-word session status update with pending decisions (use `ketchup`)"
  - "Generating a standalone specification HTML diagram file directly without a tutorial walkthrough (use `system-atlas`)"
provides_contracts:
  - report:inline-answer
outputs:
  - chat:inline-answer
consumes_contracts:
  - file:specs/index.yaml
default_tools:
  - "Dual-Surface Plane B tools: `iwish_discover`, `iwish_reference_slice`, `iwish_context_index(action=\"index\"|\"consult_pack\")`, `iwish_context_impact` (Interactive V10 MCP) or `iwish discover`, `iwish packs status`, `iwish nav`, `iwish impact` (Headless CLI)"
  - "Read-only workspace search (`rg`), `git log`, and file reading (`read_file`)"
references:
  - references/progressive-diagram-and-multisource-citation-rubric.md
---

# `teach` — Multi-Source Cited Pedagogical Explainer & Progressive Diagrammer

## 1. Primary Goal & Strict Read-Only Discipline
Make any complex subsystem, architecture, or large PR deeply clear through **progressive layered explanations**, **mandatory multi-source citations**, and **incremental diagrams (`A -> B`, then `A -> B -> C`)** without mutating repository files (`0` writes to `src/**` or `specs/**`).

## 2. Five-Source Grounded Synthesis & Citation Floor
Gather evidence across all available project knowledge layers before teaching (logging any uninitialized source honestly in `degraded_inputs` — never fabricate citations):
1. **Codebase & 8 Core Hubs (`how` lens):** Trace live execution paths and contracts via `specs/index.yaml`, `rg`, and `read_file` -> cite `[src: path/file.py:L10-L30]` and `[hub: specs/ARCHITECTURE.md]`.
2. **Git History & ADRs (`why` lens):** Trace originating commits (`git log -S/-L`) and `[@adr:*]` rationale -> cite `[commit: <sha>]` and `[adr: @adr:ADR-XX]`.
3. **Horizon Radar Intelligence:** Query `iwish_discover(query=..., kind="reference")` / `iwish_reference_slice` on `specs/library/radar/DIGEST.md`, `specs/library/radar/history/*.md`, and `.iwish/radar/signals.jsonl` for ecosystem trends, CVEs, benchmarks, or rival context -> cite `[radar: <signal_id|url>]`.
4. **Knowledge Packs & Curated Library:** Query `iwish_context_index(action="consult_pack", pack_id=..., query=...)` (or inspect `.iwish/knowledge_packs/*.db` & `iwish packs status` + `specs/library/{absorbed,playbooks,notebooks}/**`) -> cite `[pack: <pack_id#section>]` or `[lib: specs/library/...]`.
5. **Operational Lessons & Heuristics (Slot 4):** Query `iwish_discover(query=..., kind="lesson")` across `.iwish/memory/{lessons-ledger,heuristics}.jsonl` (`iwish://memory/slot4`) for past pitfalls -> cite `[lesson: <ID>]`.

## 3. Progressive Diagram Build-Up & Optional Suggested Companions (`Floor + Freedom`)
1. **Progressive Diagram Layers (`pstack/teach`):** Never dump one giant tangled diagram first. Build understanding in `>= 3` incremental Mermaid/ASCII layers: **Layer 1** (`Core happy path: A -> B`) -> **Layer 2** (`Data/control expansion: A -> B -> C`) -> **Layer 3** (`Guards, failure edges & invariants`), labeling every claim `FACT` vs `INFERENCE` with inline citations (see [Progressive Diagram & Multi-Source Citation Rubric](references/progressive-diagram-and-multisource-citation-rubric.md)).
2. **Optional Suggested Visual Companions (Hint Only — Never Mandatory):** When interactive visual depth would help the learner, proactively suggest (or offer to invoke upon confirmation) specialized companion skills — keeping `teach` itself strictly read-only:
   - **`/system-atlas`**: standalone interactive Light/Dark SVG/HTML visual (`.iwish/state/scratch/diagrams/<slug>.html`) for runtime maps, feature traces, `sequence`, `dataflow`, `erd`, `lifecycle`, or `explainer` views.
   - **`/how`** & **`/why`**: focused atomic companions when the user wants to zoom into a raw execution call path (`/how`) or a single git/ADR historical design decision (`/why`).
   - **`/viz-spec`**: macro 7-domain architecture & capacity phasing simulator when zooming out to whole-project scale.
   - **`/generative_ui`** *(Antigravity `chat_inline_embed` only)*: lightweight interactive explainer widget inline in chat.

## 4. References (Progressive Disclosure)
- [Progressive Diagram & Multi-Source Citation Rubric](references/progressive-diagram-and-multisource-citation-rubric.md)
