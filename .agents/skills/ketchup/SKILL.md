---
name: ketchup
version: "2.10.0"
category: discovery
aliases:
  - catchup
description: "Generates concise under-100-word session catch-up reports with visual diffs and numbered pending decisions from live status. Use when resuming work after a break. For multi-day topic history use recall; for deep explanations use teach."
use_when:
  - "User returns to an active workspace and wants a fast, plain-language summary of what changed since their last message or commit"
  - "Surfacing open blockers, receipts, and numbered pending decisions the user can resolve directly in their next reply (`0` file edits)"
do_not_use_when:
  - "Reconstructing a multi-day topic across historical session transcripts (use `recall`)"
  - "Teaching how an architecture works in depth with citations (use `teach`)"
provides_contracts:
  - report:inline-answer
outputs:
  - chat:inline-answer
consumes_contracts:
  - file:specs/index.yaml
default_tools:
  - "Dual-Surface Plane B tools: `iwish_context_index(action=\"ketchup\")` (Interactive V10 MCP) or `iwish status --ketchup [--since <ref>]` (Headless CLI)"
  - "Read-only `git status --short` and `git diff --stat`"
references:
  - references/human-briefing-and-decision-queue-rubric.md
---

# `ketchup` — Human-First Session Catch-Up Briefing (`< 100` Words + Decision Queue)

## 1. Primary Goal & Strict Read-Only Discipline
Bring the user back up to speed in seconds (`0` file edits, `< 100ms` Plane B digest) with **`< 100` plain everyday words**, a compact visual/table delta, and a **numbered list of pending decisions** they can answer directly in one reply.

## 2. Three-Step Catch-Up Protocol
1. **Pull Fast Read-Only Digest:** Run `iwish_context_index(action="ketchup", since_ref=...)` (`iwish status --ketchup`) to collect changed files, recent commits, latest receipts, active blockers, and recommended next actions without mutating disk or running heavy gates.
2. **Write the `< 100`-Word Plain-Language Summary (`pstack/ketchup`):** Explain what was completed, what changed visually/functionally, and current status in crisp everyday language (zero jargon walls), paired with a tiny `3–5` row status/diff visual (see [Human Briefing & Decision Queue Rubric](references/human-briefing-and-decision-queue-rubric.md)).
3. **List Numbered Pending Decisions:** End with explicit numbered decisions (`1.`, `2.`, ...) highlighting the `(Recommended)` choice so the user can respond with `"1A, 2B"` immediately.

## 3. References (Progressive Disclosure)
- [Human Briefing & Decision Queue Rubric](references/human-briefing-and-decision-queue-rubric.md)
