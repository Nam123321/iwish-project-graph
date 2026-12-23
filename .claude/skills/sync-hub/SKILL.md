---
name: sync-hub
version: "2.10.0"
category: ssot-synchronization
binds_flow: hub-and-workbench-synthesis
control_mode: causal_dag_artifact
default_hitl_profile: milestone
composes_skills:
  - brand-asset-intake
  - data-contract
  - simulate-user
  - sync-prd-roadmap
  - saas-baseline
  - architect
  - ai-architect
  - design-portal-workbench
  - epic-sync
  - radar
  - viz-spec
  - preview-fe
provides_contracts:
  - file:specs/PROJECT_OVERVIEW.md
  - file:specs/index.yaml
outputs:
  - specs/PRODUCT.md
  - specs/ARCHITECTURE.md
  - specs/DESIGN.md
  - specs/DATA_AND_API.md
  - specs/AI_AND_AGENTS.md
  - specs/SECURITY_AND_OPS.md
  - specs/QUALITY_AND_RELEASE.md
  - specs/ROADMAP.md
  - specs/PROJECT_OVERVIEW.md
  - specs/index.yaml
description: "Synchronizes all 8 Root Hubs, `PROJECT_OVERVIEW.md`, anchor indexes, and visual workbenches across SSOT specs. Use when reconciling spokes into hubs. For epics use epic-sync."
---

# 🔄 Composite Orchestrator: `sync-hub` (8-Hub Spoke-First Synthesis & Same-PR 4-Axis Fast Reconcile)

## 1. Spoke-First 8-Hub Synthesis vs. `Same-PR 4-Axis Fast Reconcile` (`< 2s`)
`sync-hub` governs `hub-and-workbench-synthesis` (`rubric_scope: outcome_only`) with **Standalone-First Parity** (`degraded_inputs` logged honestly; `0` framework-internal `src/iwish/**` leaks into product specs):
- **Wave-Stepped Dispatch (`Pattern 5.3`):** On the Full Path, run `iwish brief sync-hub` to load **one active wave at a time** into the Turn-Tail Recency Zone, enforce concise `mode:return-to-caller` worker receipts (record 1-line `skip_rationale` if skipped), and advance fail-closed via `iwish brief sync-hub --wave next` so late waves (`Node 6: viz-spec & preview-fe`, `Node 8: radar`) never suffer Lost-in-the-Middle context decay.
- **Fast Path — `Same-PR 4-Axis Fast Reconcile` (`< 2s`):** When `anchor_deprecation_count == 0`, no `1-Way Door` `[@adr:*]` changed, and no 3-way Hub conflict exists, skip the multi-wave ceremony and reconcile **`1. Schema/Entity`**, **`2. API/IPC`**, **`3. Route/Status`**, and **`4. FE Design / Tokens / UX Pattern <-> preview-fe`** directly in-place.
- **Full Path — Causal Spoke-First 8-Hub Materialization (Pattern 5.1):** Node 1A (`sync-prd-roadmap` Hub #1 scope) + Node 1B (`brand-asset-intake`) + conditional Node 1C (`saas-baseline` when `project_archetype == "saas"`) establish `PRODUCT.md`, `personas.yaml`, `prd-and-functional-reqs.md`, `saas-baseline-checklist.md`, and `specs/brand/tokens/tokens.json` (`WHAT` & Brand); Node 2 (`architect`, `data-contract`, `design-portal-workbench`) authors Hubs #2/#3/#4 (`HOW`); Node 3 (`sync-hub` + `simulate-user`) authors Hubs #5/#6/#7; Node 4 (`epic-sync`) locks `ROADMAP.md`, `epic-dependency-dag.yaml` (`fr_refs` covering `0` orphan FRs), `.iwish/state/roadmap-lock.json`, and 1st-draft `epic.md`/`story.md` scaffolds **once** with real `DATA_AND_API.md` & `ARCHITECTURE.md` write-sets (`WHEN`); Node 5 projects all 8 Hubs + `specs/PROJECT_OVERVIEW.md`; Node 6 runs `hub_architecture_gate`; Node 7 compiles `viz-spec` + `preview-fe`; Node 8 configures `radar`.

## 2. Non-Negotiable Domain & Governance Invariants
Follow [Spoke-First SSOT, Keyed Upsert & 4-Axis Fast Reconcile Rubric](references/spoke-first-ssot-and-drift-rubric.md) and [Hubs #5, #6 & #7 Domain Synthesis Rubric](references/hubs-5-6-7-domain-synthesis-rubric.md):
1. **Concrete Hubs #5, #6 & #7 Synthesis:** Author real product policies in `specs/ai/*` (model routing, Hybrid RAG + lexical fallback, FinOps COGS/seat), `specs/ops/*` (`100%` active-portal RBAC/PBAC, fail-closed `tenant_id` RLS, `owned_ports` vs `prohibited_ports`, License-vs-ADR `adapter_isolated_exceptions`, and grounded multi-region `regional-compliance-matrix.yaml` linked to `radar`), and `specs/quality/*` (stack-synced `commands.test`, FMEA `RPN`, Expand-Contract rollback).
2. **Tombstone `DEPRECATED` & `hub_architecture_gate`:** Never silently erase vanished anchors — stamp **`DEPRECATED`** Tombstone rows (`[EDGE-CASE-P2]`) and pause at `hub_architecture_gate` whenever `hub_sync.on_destructive_anchor_deprecation` or `hub_sync.on_hub_conflict` fires.
3. **Derived Visual Workbenches & Radar Watchlocks:** Trigger `viz-spec` (`architecture-phasing-simulator.html`) and `preview-fe` (`design-system-and-portals.html`) in parallel as **Derived Visual Artifacts** (never SSOT), confirm 2-phase Epic READMEs (`epic-sync`), and initialize 5-dimension `radar` watchlocks.

## 3. Point-of-Need References
- [Spoke-First SSOT, Keyed Upsert & 4-Axis Fast Reconcile Rubric](references/spoke-first-ssot-and-drift-rubric.md)
- [Hubs #5, #6 & #7 Domain Synthesis Rubric](references/hubs-5-6-7-domain-synthesis-rubric.md)
