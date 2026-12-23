---
name: sync-prd-roadmap
version: "2.9.0"
category: product-and-roadmap
binds_flow: sync-prd-roadmap
control_mode: causal_dag_artifact
default_hitl_profile: milestone
aliases:
  - prd-roadmap
  - create-prd
  - edit-prd
  - validate-prd
  - plan-roadmap
  - plan-product-roadmap
  - prd-roadmap-synthesizer
composes_skills:
  - unknowns
  - saas-baseline
  - epic-sync
provides_contracts:
  - file:specs/PRODUCT.md
  - file:specs/ROADMAP.md
  - anchor:[@fr:*]
outputs:
  - specs/PRODUCT.md
  - specs/product/personas.yaml
  - specs/product/prd-and-functional-reqs.md
  - specs/product/user-journeys.md
  - specs/product/feature-hierarchy-dag.md
  - specs/ROADMAP.md
  - specs/roadmap/epic-dependency-dag.yaml
  - .iwish/state/roadmap-lock.json
description: "Synthesizes Hub #1 (`PRODUCT.md`), Hub #8 (`ROADMAP.md`), atomic FRs, personas, and Epic DAG contracts. Use when authoring PRDs or roadmaps. For ideation use discover-and-research."
---

# 🗺️ Composite Orchestrator: `sync-prd-roadmap` (Hub #1 PRD, `PROJECT_OVERVIEW.md` & Hub #8 Roadmap DAG)

## 1. Five-Node Mission, `PROJECT_OVERVIEW.md` Chapters & Standalone-First Parity
`sync-prd-roadmap` synthesizes `specs/PRODUCT.md` (`specs/product/*`), `specs/ROADMAP.md` (`specs/roadmap/epic-dependency-dag.yaml`, `.iwish/state/roadmap-lock.json`), and contributes the `positioning-and-value` and `feature-architecture-and-personas` chapters (`<!-- BEGIN IWISH-SECTION:... -->`) to `specs/PROJECT_OVERVIEW.md`.
- **Wave-Stepped Dispatch (`Pattern 5.3`):** Run `iwish brief sync-prd-roadmap` to load the active node into the Turn-Tail Recency Zone, require concise `mode:return-to-caller` worker receipts (record 1-line `skip_rationale` if skipped), and advance fail-closed via `iwish brief sync-prd-roadmap --wave next`.
- **Standalone-First Parity & Brownfield `Dual-Source Grounding (Spec ∪ Code)`:** Operates from Stage D3 briefs or reconstructs requirements cleanly across Brownfield `B1..B3` codebases + `.iwish/state/project-scan-census.json` (`degraded_inputs` logged when upstream research is absent; `[AGENT_INFERRED]` hypotheses flagged before locking `P0_MVP`). Never infer requirements from code alone on unfinished brownfield repos: preserve `SPEC_ONLY_UNIMPLEMENTED` capabilities with explicit horizon/status tags, surface `CONFLICT` items to HITL via `.iwish/state/project-health-reconciliation.yaml`, account for every census directory cluster in `specs/roadmap/legacy-spec-disposition.yaml`, and shard FRs into `specs/product/fr-catalog/dom-*.md` alongside `specs/product/prd-and-functional-reqs.md` whenever `scale_sharding_recommended: true` (or `>= 15` API modules / `>= 40` DB models / `>= 25` legacy spec docs).
- **Planning Visual Triggers (`Derived Visual Artifacts`):** In full 8-Hub Greenfield (`hub-and-workbench-synthesis`) and Brownfield (`bootstrap`) flows, Hub #1 (`PRODUCT.md` + FR catalog) runs **before** Hubs #2..#7 (`WHAT -> HOW`), while final Hub #8 (`ROADMAP.md` + `epic-dependency-dag.yaml` with `fr_refs` covering `0` orphan FRs + 1st-draft `epic.md`/`story.md` scaffolds) locks **after** Hubs #2..#7 (`ARCHITECTURE.md` + `DATA_AND_API.md`), before compiling `viz-spec` / `preview-fe` (do NOT invoke visual workbenches from standalone `sync-prd-roadmap` before `ARCHITECTURE.md` / `DESIGN.md` exist). After subsequent Roadmap/Epic/Story refactors or `reconcile-gate-debt` updates on an initialized project, `iwish sync` automatically re-hydrates existing `VIZ_STALE` workbenches (`iwish viz all`) without needing full LLM HTML rewrites unless portals/chrome changed.

## 2. Atomic FR Law, Anti-Goals & Weighted Mechanical `WCS` Fan-Out
Follow [PRD FR Matrix, Mechanical CS & Epic DAG Rubric](references/prd-fr-matrix-and-epic-dag-rubric.md) and [Gold Standard Multi-Portal Enterprise Exemplar](references/gold-standard-exemplar.md):
1. **Node 0 (`d0_prd_premise_and_unknowns_precheck` — `unknowns`):** Scan Macro/Meso FMEA boundary unknowns (`RPN = Severity * Occurrence * Detection`) into `.iwish/state/unknowns-ledger.yaml` (`>= 150` blocks premature PRD lock).
2. **Nodes 1–2 (`prd_personas_journeys_and_hierarchy_author` & `prd_adversarial_completeness_gate`):**
   - **Atomic FR Law:** `1 Atomic FR = 1 Primary Actor + 1 Active Portal + 1 Independently Verifiable State Machine` with `[Object]_[Action]` telemetry anchors (`0` multi-subsystem `and` collapse rows) and `100%` active-portal persona/journey/route parity.
   - **Zero Silent Scope Erasure & `Anti-Goals`:** Keep `P0_MVP` (`Now`) surgical while preserving all deferred seed capabilities in `P1_CORE` (`Next`) and `P2_SCALE` (`Later`), mapping Blue Ocean *Eliminate/Reduce* items into numbered **Anti-Goals**.
   - **Conditional SaaS Baseline Gate (`project_archetype == "saas"`):** When `iwish.config.yaml` declares `project.project_archetype: saas`, invoke `/saas-baseline` (`[@pattern:SAAS-11-GROUP-BASELINE]`) via 1-door `Unified Inline Ask` (`B2B Core Baseline` / `Full Enterprise + AI FinOps` / `Lean Consumer SaaS`) so all 11 industry-standard SaaS groups (Legal, Profile, Workspace/RBAC, Billing/Contracts, About/Version, Notifications, Lifecycle UX, Portability CSV/XLSX/Google Sheets/`.md`/PDF/JSON, API/Webhooks, SuperAdmin, Unified Telemetry Control Plane) are explicitly adopted or deferred (`G-SAAS-BASELINE-ACCOUNTED`).
3. **Nodes 3–4 (`mechanical_cs_epic_and_story_breakdown` — `epic-sync` & `one_pass_roadmap_scheduler_and_readiness_gate`):**
   - Score **Weighted Mechanical `WCS`** (`WCS = owned_entities + mutated_entities + 2*max(0, portals_touched - 1) + 2*external_integrations + 2*async_queues + state_machine_branches_gt_3`) and check **Structural Split Triggers** (`external_integrations >= 2`, `portals_touched >= 2`, `fr_count >= 3`), enforcing `WCS <= 9` (`risk_tier 1..2`) and `WCS <= 7` (`risk_tier 3`) — splitting immediately at planning time into build-ready granular stories (`<= 3` FRs/story, `G-BROWNFIELD-SCAN-RECONCILED`).
   - Use **2-Phase Fan-Out** (`Coordinator` locks Master Epic/Story Map & DAG -> parallel `Epic Writers` author disjoint `specs/epics/<vs>/<epic>/epic.md` & build-ready granular `story.md` files with explicit `wcs_addends`, `fr_refs`, and `readme.role_summary`; `ROADMAP.md` frontmatter declares exact `total_stories`). On brownfield repositories, infer canonical lowercase status via **`iwish roadmap infer-status`** CLI (zero custom scripts!), normalize legacy enums to `G-STORY-STATUS-ENUM`, run **`iwish roadmap reconcile-gate-debt --apply`** to map active code-remediation gate blockers into story specs and prevent false-`completed` status on broken/missing `target_files`, and if a legacy snapshot exists run **`iwish roadmap shadow-diff`** to generate `.iwish/state/roadmap-rebootstrap-diff.md` for HITL (`Adopt Fresh | Merge Selected | Keep Legacy`), then compute Tarjan SCC, disjoint DB `Track 1..K`, and Kahn `Wave 1..M` schedules.

## 3. Point-of-Need References
- [PRD FR Matrix, Mechanical CS & Epic DAG Rubric](references/prd-fr-matrix-and-epic-dag-rubric.md)
- [Gold Standard Multi-Portal Enterprise Exemplar](references/gold-standard-exemplar.md)
