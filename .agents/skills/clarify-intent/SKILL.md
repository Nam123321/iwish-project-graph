---
name: clarify-intent
version: "2.9.0"
category: discovery
aliases:
  - sharpen
  - in-your-own-words
  - clarify
description: "Extracts sharp problem statements, target users, and measurable outcomes into premise artifacts. Use when framing a rough idea. For lateral options use diverge-idea."
do_not_use_when:
  - Generating divergent lateral solution candidates, TRIZ inversions, or loop-stall pivots -> use `diverge-idea`
  - Running full Stage D1 5-Lens Mom Test premise elicitation and epistemic leaf authoring -> use `idea-elicitor-and-brainstormer`
  - Orchestrating full multi-stage discovery and empirical research (`D0 -> D1 -> D2 -> D3`) -> use `discover-and-research`
provides_contracts:
  - schema:clarified-intent-brief.v1
  - anchor:[@strategy:ANTI-GOALS]
outputs:
  - .iwish/state/scratch/clarified-intent-*.md
---

# `clarify-intent` — Convergent Intent Sharpening & Anti-Goals Framing

## 1. Primary Goal & Standalone-First Parity
Converge rapidly on what the user *actually* wants to achieve—and what objective check proves it worked—before proposing architectures, writing specifications, or modifying code.
- **Standalone-First Parity:** Operates `100%` standalone on any direct user chat prompt without requiring an active Flow or initialized hubs (recording missing workspace/spec context transparently in `degraded_inputs`), and serves equally cleanly inside Stage Flows (`USER_ALIGNED` once the user confirms the sharpened brief).

## 2. Convergent Methodology (`In-Your-Own-Words` + `Sharpen: Deeper, Not Bigger`)
1. **Plain-Language Goal Restatement (`In-Your-Own-Words`):**
   - Before proposing any solution, restate the user's real goal, target actor, and concrete pain in clear everyday language—free of internal jargon or premature technical design—so misinterpretations surface immediately.
2. **Four-Probe `Sharpen` Pass (*Deeper, Not Bigger*):**
   - Deepen rigor without inflating feature scope across all `>= 4` convergent probes:
     1. **World-Class Domain Expert Lens:** What subtle invariant, edge case, or operational constraint would a seasoned domain specialist ask about immediately?
     2. **Rawest Primary Signal:** What is the most direct primary data source, live artifact, or observed user behavior—rather than proxy assumptions or secondhand summaries—that grounds this task?
     3. **Objective Falsifiable Check:** What concrete, observable condition or executable oracle proves genuine success (and what result would falsify the approach)?
     4. **Explicit `Anti-Goals` & Open Unknowns (`[@strategy:ANTI-GOALS]`):** Which tempting adjacent features, abstractions, or premature optimizations are explicitly out of scope right now, and which unresolved unknowns change the design?
3. **Candid Alignment & Clean Exit:**
   - Prioritize candor over sycophancy when constraints conflict; ask focused inline questions only for genuine decision-changing unknowns, persist `.iwish/state/scratch/clarified-intent-<id>.md` when useful, and mark `USER_ALIGNED` once intent, falsifiable check, and `Anti-Goals` are clear.

## 3. References
- [intent-sharpening-and-anti-goals-rubric.md](references/intent-sharpening-and-anti-goals-rubric.md)
