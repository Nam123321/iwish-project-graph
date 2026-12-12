# Reference: Human Briefing & Decision Queue Rubric (`ketchup`)

## 1. Under-100-Word Narrative Rule (`pstack/ketchup`)
- Keep the executive prose strictly under `100` plain words: **Done**, **Current State**, **What Needs You**.
- Follow with at most one compact table or 3-line ASCII/Mermaid progress bar showing touched areas and gate/test status.

## 2. Actionable Decision Queue Format
- Number every pending decision (`1.`, `2.`, ...) with a concrete `(Recommended)` default so the user can approve or redirect in one short message.
- If `0` decisions are pending, state `"No decisions blocked — ready for next step: <command>"`.
