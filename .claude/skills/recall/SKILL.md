---
name: recall
version: "2.10.0"
category: discovery
aliases:
  - session-pickup
description: "Extracts workspace-jailed multi-session topic timelines from transcripts, git logs, ROADMAP, and receipts into continuity reports. Use when resuming multi-day threads. For quick session updates use ketchup; for code rationale use why."
use_when:
  - "Reconstructing everything done on a topic across the past 7-14 days of sessions, commits, roadmap updates, and audit receipts"
  - "Picking up an interrupted multi-day workstream cleanly without leaking context from sibling workspaces (`0` file mutations)"
do_not_use_when:
  - "Getting a quick `<100`-word summary of just the current turn/session (use `ketchup`)"
  - "Investigating why a single code guard or ADR exists (use `why`)"
provides_contracts:
  - report:inline-answer
outputs:
  - chat:inline-answer
consumes_contracts:
  - file:specs/ROADMAP.md
default_tools:
  - "Dual-Surface Plane B tools: `iwish_context_index(action=\"recall\", query=..., days=14)` (Interactive V10 MCP) or `iwish trace recall --query <topic> --days 14` (Headless CLI)"
  - "Read-only `git log`, `specs/ROADMAP.md`, and `.iwish/receipts/` inspection"
references:
  - references/workspace-jailed-session-recall-rubric.md
---

# `recall` — Workspace-Jailed Multi-Session Topic Continuity

## 1. Primary Goal & Non-Negotiable Single-Workspace Jail
Reconstruct the full arc of a multi-day topic (**What was decided -> What shipped -> What stalled -> Exact next step**) across the last `7–14` days strictly inside the **active project workspace** (`0` cross-project transcript leakage, `0` file mutations).

## 2. Three-Step Workspace-Jailed Recall Protocol
1. **Run Workspace-Jailed Plane B Recall:** Invoke `iwish_context_index(action="recall", query="<topic>", days=14, limit=8)` (`iwish trace recall --query "<topic>" --days 14`), which enforces `_transcript_matches_workspace_strict()` (fail-closed — rejects every transcript outside `project_root`) while aggregating matching `git log` commits, `.iwish/receipts/*.json`, and `specs/ROADMAP.md` rows.
2. **Cross-Check Active State & Open Blockers:** Inspect any cited receipt or active spec slice via `read_file` to verify whether prior blockers were later resolved in newer commits (avoiding stale ghost blockers).
3. **Emit Chronological Continuity Brief (`pstack/recall` + `session-pickup`):** Present a concise dated timeline (`Completed` · `Decisions Locked` · `Open/Stalled` · `Recommended Pickup Step`) with commit SHAs and file links (see [Workspace-Jailed Session Recall Rubric](references/workspace-jailed-session-recall-rubric.md)).

## 3. References (Progressive Disclosure)
- [Workspace-Jailed Session Recall Rubric](references/workspace-jailed-session-recall-rubric.md)
