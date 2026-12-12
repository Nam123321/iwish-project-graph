---
name: pivot-scope
version: "2.10.0"
category: product-and-roadmap
aliases:
  - pivot
  - reconcile-change
description: "Evaluates mid-flight scope, UX, or architecture pivots across anchor graphs via Severity 1-4 and 4-Pillar PER into reconciled spec plans. Use when scope changes. For CS<=2 tweaks use fast-patch."
use_when:
  - "Triaging mid-flight product requirement shifts, UX/portal changes, or architecture/tech-stack pivots before touching code"
  - "Computing Pivot Severity (`1..4`), running 4-Pillar Project Expansion Review (`PER`), triggering `/setup-verification --reconcile` on stack changes, and synchronizing Same-PR 4-Axis SSOT"
do_not_use_when:
  - "Fixing a code defect where requirements and contracts remain unchanged (use fix-bug)"
  - "Executing isolated `CS <= 2` implementation tweaks with zero spec or contract impact (use fast-patch)"
  - "Starting a brand-new greenfield product discovery from zero (use discover-and-research)"
provides_contracts:
  - file:.iwish/state/pivot-impact-report.md
  - file:specs/index.yaml
outputs:
  - .iwish/state/pivot-impact-report.md
  - specs/index.yaml
consumes_contracts:
  - file:iwish.config.yaml
  - file:specs/index.yaml
default_tools:
  - "Dual-Surface Plane B tools: `iwish_context_impact`, `iwish_context_index`, `iwish_sync_ssot`, `iwish_sync_viz`, `iwish_verify` (Interactive V10 MCP) or `iwish impact <id>`, `iwish roadmap plan-epic`, `iwish sync`, `iwish viz all`, `iwish gate` (Headless CLI)"
  - "Native workspace inspection and `ask_question` (`Unified Inline Ask`)"
references:
  - references/pivot-severity-per-and-reconcile-rubric.md
---

# `pivot-scope` — Mid-Flight Scope Pivot, 4-Pillar `PER` & 4-Axis SSOT Reconciliation

## 1. Primary Goal & Standalone-First Parity
Prevent mid-project requirement or architecture shifts from causing silent Spec-to-Code drift by tracing exact anchor blast radius (`[@fr:*] -> [@adr:*] -> [@entity:*] -> [@pattern:*] -> Stories`), classifying **Pivot Severity `1..4`** and **4-Pillar `PER`**, auto-triggering stack verification when tech stacks mutate, and reconciling all affected Hubs & visual workbenches BEFORE code changes begin.

## 2. Five-Step Pivot & Reconciliation Protocol
1. **Bidirectional Anchor Graph Scan:** Run `iwish_context_impact` (`iwish impact <anchor_or_id>`) across `specs/index.yaml` to enumerate every downstream FR, ADR, Entity/API, UX Pattern, Epic, and Story impacted by the proposed change.
2. **Classify Pivot Severity `1..4` & 4-Pillar `PER`:** Score scope impact (`1: Local`, `2: Story`, `3: Epic`, `4: Plan/Product`) and evaluate all 4 `PER` pillars (**Product/FR · Architecture/Capacity · Data/API/Security · Roadmap/DAG**), writing `.iwish/state/pivot-impact-report.md` (see [Pivot Severity 1..4, 4-Pillar PER & Tech-Stack Reconcile Rubric](references/pivot-severity-per-and-reconcile-rubric.md)).
3. **Human Trade-Off Checkpoint (`Unified Inline Ask`):** For `Severity >= 3`, `PER Medium/High`, or any breaking API/DB/UX contract change, pause and present blast radius + options via `Unified Inline Ask` (`(Recommended)` first + pause-to-read link to `.iwish/state/pivot-impact-report.md` + Manual Input).
4. **Tech-Stack Drift Auto-Reconcile Trigger:** Whenever the pivot introduces, swaps, or removes a framework, language, database, or test runner (`manifest_fingerprint_sha256` drift / `STACK_PROFILE_DRIFT_DETECTED`), immediately chain **`/setup-verification --reconcile`** to refresh `.iwish/stack-profile.yaml`, `.iwish/adversarial-profile.yaml`, worktree cache, and CI before resuming story coding.
5. **Single-Entrypoint Auto-Orchestration & Same-PR 4-Axis SSOT Reconcile:** `/pivot-scope` is the sole user entrypoint—users only invoke `/pivot-scope <change or STORY_ID>` without manually chaining downstream commands. Based on Pivot Severity:
   - `Severity 1` (`Local` implementation tweak): dispatch `/fast-patch` (`CS <= 2`) or `/refactor-code`.
   - `Severity 2` (reopening a `completed` Story or modifying AC/ECs): automatically chain `/spec-story --refactor` (updating `status: refactored` cleanly + appending a dated row in `story.md ## 5. Amendment Changelog`), reconcile `epic.md` / `specs/*`, and chain `/build-story` (or `/fast-patch` when `CS <= 2`).
   - `Severity 3..4` (`Epic` / `Plan`): reconcile via `/sync-prd-roadmap` / `/architect`, update `specs/DESIGN.md` + `/preview-fe` if UX/tokens changed, and finish with `iwish_sync_ssot` (`iwish sync`) + `iwish_verify` (`iwish gate`).

## 3. References (Progressive Disclosure)
- [Pivot Severity 1..4, 4-Pillar PER & Tech-Stack Reconcile Rubric](references/pivot-severity-per-and-reconcile-rubric.md)
