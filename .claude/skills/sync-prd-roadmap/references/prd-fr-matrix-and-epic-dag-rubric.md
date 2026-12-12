# PRD FR Matrix, Mechanical `CS` Formula, Active-Portal Parity & Tarjan/Kahn Epic DAG Rubric (`sync-prd-roadmap`)

## 1. Atomic FR Law, Zero-Erasure Horizons & Domain-Grouped Multi-Portal FR Matrix

### 1.1 The Atomic FR Law (Eliminating Granularity Collapse)
Every Functional Requirement (`[@fr:FR-01]..`, never wildcard `FR-XX`) in `specs/product/prd-and-functional-reqs.md` MUST obey the **Atomic FR Law**:

$$\text{1 Atomic FR} = \text{1 Primary Actor (`[@persona:*]`)} + \text{1 Active Portal} + \text{1 Independently Verifiable State Machine / Capability}$$

- **Strict Prohibition on Compound Multi-Subsystem `and` Rows:** Cramming multiple distinct subsystems, CRUD lifecycles, or background pipelines into a single FR row (for example: *"Provide collaborative Wiki pages, S3 Document Drive, granular folder ACLs, version rollback, and Hybrid Vector/Graph RAG citation search"* as a single `FR-04`, or compressing a 5-portal SaaS architecture into `12` umbrella summary rows) is a **BLOCKER defect**.
- **Decomposition Test:** If two capabilities touch different primary entities (`OWNS`), run on different portals, transition independent state machines, or can ship/fail independently in QA, they **MUST** be split into separate numbered `[@fr:*]` rows grouped under clear `### Domain / Subsystem` headings. There is **zero upper ceiling** on FR count (`>= 1` primary FR per active portal minimum floor).

### 1.2 Domain-Grouped Multi-Portal FR Matrix Schema (`specs/product/prd-and-functional-reqs.md`)
Every FR row inside `<!-- BEGIN AUTO-UPSERT:PRD-FR-CATALOG -->` MUST populate all 6 canonical columns:

| FR ID | Portal | Subsystem | Atomic Requirement & Acceptance Invariant | Horizon (`P0_MVP` / `P1_CORE` / `P2_SCALE`) | Covered By |
| :--- | :--- | :--- | :--- | :---: | :--- |
| `[@fr:FR-01]` | `tenant` | `Identity & Workspace` | Provision isolated tenant workspace with owner seed & fail-closed `tenant_id` RLS — Event: `workspace_provisioned` (`p95 < 300ms`) | `P0_MVP` | `[@persona:tenant-admin]`, `[@epic:EPIC-01]` |

- **Growth Telemetry Anchor Invariant (`[Object]_[Action]`):** Every user-facing FR MUST declare a deterministic `snake_case` telemetry event (`workspace_provisioned`, `document_indexed`, `plan_upgraded`) tied to a measurable acceptance invariant. If product success KPIs are ambiguous, ask the user via **`Unified Inline Ask`** (`ask_question`) instead of fabricating vanity KPIs.

### 1.3 Zero Silent Scope Erasure (`Now / Next / Later` Preservation)
`bare_metal_reduction` shapes **release sequencing**, NEVER **requirement amnesia**:
1. **`P0_MVP` (`Now` Horizon — Surgical Core):** Keep `P0_MVP` tight—include only capabilities essential to the core end-to-end JTBD value loop, verify Value Chain / Margin Pool viability, and confirm `0` `P0_MVP` FRs depend on unvalidated critical hypotheses.
2. **`P1_CORE` (`Next` Horizon) & `P2_SCALE` (`Later` Horizon) — 100% Seed Preservation:** Every non-MVP capability mentioned in the user's seed prompt, Stage D1..D3 discovery ledger, or brownfield inventory (e.g., **Billing & Tiered Pricing/Quotas**, **B2B2B Agency Multi-Tenant Sub-Workspaces**, **Local VPC / Private SLM Inference**, **Native Desktop Agent Runner**, **Executive ROI & FinOps Attribution Analytics**, **Developer Webhook/Plugin Marketplace**) MUST be preserved as concrete numbered `[@fr:*]` rows and mapped to `Next` or `Later` Epics with an explicit **`deferred_reason`** and **promotion criteria** in the **Horizon Deferral & Scope Preservation Ledger**.
3. **Zero Silent Drop Audit:** Before finishing `sync-prd-roadmap`, diff the seed capability nouns against `prd-and-functional-reqs.md` + `epic-dependency-dag.yaml`. Any seed capability missing from all three horizons (`P0_MVP`, `P1_CORE`, `P2_SCALE`) is an immediate **scope-erasure defect**.

### 1.4 100% Active-Portal & Feature Hierarchy Parity Check
Cross-check `project.portals` (`active_portals`) in `iwish.config.yaml` against all Hub #1 spokes:
1. **Portal -> FR Parity:** Every active portal (`tenant`, `admin`, `developer`, `auth`, `marketing`, `cli`, `workbenches`, etc.) MUST own **`>= 1` primary `[@fr:*]`** where `Portal == <portal_id>`.
2. **Portal -> Persona Parity (`specs/product/personas.yaml` & `personas-and-journeys` alignment):** Every active portal MUST map to **`>= 1` domain-authentic `[@persona:*]`** (`portal_access` includes `<portal_id>`), with realistic `jtbd`, `patience_budget_clicks`, and `accessibility_needs`.
3. **Portal -> User Journey Parity (`specs/product/user-journeys.md`):** Every active portal MUST have **`>= 1` end-to-end `[@journey:*]`** documenting **both**:
   - **Happy Path:** Entry trigger -> state transitions -> completion signal within `patience_budget_clicks`.
   - **Failure / Recovery Branch:** Concrete error state (`401/403/409/429/5xx`, network drop, validation conflict) -> draft preservation -> deterministic user recovery path.
4. **Hierarchy Leaf -> FR Parity (`specs/product/feature-hierarchy-dag.md`):** Every leaf route/feature node under `Portal -> Module -> Feature -> Leaf` MUST cite **`>= 1` `[@fr:*]`** anchor (zero unanchored routes and zero UI-bearing FRs missing from the navigation tree).

---

## 2. Pre-PRD Unknowns & FMEA Risk Gate (`unknowns-ledger.yaml`)
Before decomposing Epics into Stories, run a planning-level Unknowns & FMEA scan:
1. Score each implicit assumption or cross-epic/external boundary failure mode:
   `RPN = Severity (1..10) * Occurrence (1..10) * Detection (1..10)`
2. Record findings with physical citations (`file:line` or `[@fr:*]`/`[@adr:*]` anchor) into `unknowns-ledger.yaml`.
3. Escalate any critical risk with `confidence < 0.5` or `RPN >= 200` immediately via **`Unified Inline Ask`** (`ask_question`) before locking Epic boundaries.

---

## 3. The 5-Axis Mechanical `CS` Slicing Rubric (Zero `3-8` Cap & Zero `CS=6` Gaming)

### Axis 1 — Empirical Calibration (Zero `3–8` Story Cap)
- **NEVER** enforce a hardcoded `3–8` story ceiling per Epic. Calibrate story count empirically from atomic FR count, portal breadth, and mechanical `CS` (`>= 1` story floor per Epic; zero artificial upper ceiling).

### Axis 2 — End-to-End Behavioral Slice Floor (`>= 1`)
- Every Story MUST deliver **`>= 1` end-to-end verifiable user or system behavioral path** (trigger/UI -> domain logic -> persistence/event).
- **Strictly Banned:** Horizontal layer-only fragments with zero standalone behavioral verification (e.g., *"Create all 25 Prisma tables"*, *"Build static UI shell with mocked JSON"*).

### Axis 3 — Weighted Mechanical `WCS` Formula, Risk-Tier Ceilings & Structural Split Triggers (Anti-Gaming)
Compute **Weighted Mechanical Complexity (`WCS`)** deterministically from physical contract counts (published in YAML frontmatter as `wcs_addends`, `wcs`, and `complexity_score` — verified by Plane B Gate 79 to eliminate `CS=6` gaming):

$$\text{WCS} = \text{owned\_entities} + \text{mutated\_entities} + 2 \times \max(0, \text{portals\_touched} - 1) + 2 \times \text{external\_integrations} + 2 \times \text{async\_queues} + \text{state\_machine\_branches\_gt\_3}$$

| Term | Deterministic Counting Rule (Integer `>= 0`) |
| :--- | :--- |
| **`owned_entities`** | Count of net-new or `OWNS`-created DB tables/models introduced by this Story (`CREATE TABLE` / new Prisma `model`) |
| **`mutated_entities`** | Count of existing DB tables/models modified (`ALTER` or cross-entity `INSERT/UPDATE/DELETE` outside the single primary table) |
| **`portals_touched`** | Count of distinct `active_portals` rendered or mutated (`0` headless, `1` single-portal = `+0` penalty, `2+` cross-portal = `+2` per extra portal) |
| **`external_integrations`** | Count of distinct 3rd-party external boundaries touched (weighted `x2`: OAuth IdP, Stripe, HubSpot, Salesforce, Slack, S3, etc.) |
| **`async_queues`** | Count of distinct background queues, outbox consumers, cron workers, or webhook retry pipelines added/modified (weighted `x2`) |
| **`state_machine_branches_gt_3`** | `max(0, total_lifecycle_transitions_and_error_branches - 3)` for the Story's primary state machine |

- **Strict Ban on `CS=6` Arithmetic Gaming:** Frontmatter `wcs_addends` MUST sum deterministically via the formula above. Setting `wcs: 6` or `complexity_score: 6` while hiding integrations, mutated tables, or `>= 4` FRs triggers a blocking **Gate 79** failure unless `split_override_approved: true`.
- **Tiered Thresholds & Structural Split Triggers (Mandatory Build-Ready Decomp during Planning):**
  - **Risk Tier `1..2` (UI / CRUD / Standard Domain):** Healthy up to **`WCS <= 9`** (respecting modern LLM + harness capability).
  - **Risk Tier `3` (Auth, RLS, Billing, Destructive Migration, Security):** Strictly capped at **`WCS <= 7`**.
  - **Structural Split Triggers (Independent of WCS — prevent mega-story stuffing):**
    - `external_integrations >= 2` -> split per independent external provider/adapter;
    - `portals_touched >= 2` -> split per portal surface;
    - `fr_count >= 3` across distinct state machines -> split to `1..2` Atomic FRs/story (hard block at `>= 4` FRs).
- **Splitting Decision (`Unified Inline Ask` & Escape Hatch):** Whenever `WCS` exceeds the tier limit OR any structural trigger fires during Planning (or unexpectedly during Deepen in E0/S1), pause via `ask_question` presenting:
  1. `(Recommended)` Best-fit vertical split from the 4 canonical strategies (**Walking Skeleton**, **Lifecycle Step**, **Portal Surface**, **Sync -> Async**) — executed deterministically via `iwish roadmap split-story` / `split-epic` when refining existing stories.
  2. Alternate vertical split strategy.
  3. `"Giữ nguyên 1 Story" / "Keep as single story"` (requires explicit `split_override_approved: true` with Deep verification).
  4. **`"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt"` / `"Pause so I can read the detailed file first"`** pointing to `specs/ROADMAP.md` / `epic.md`.
  5. Native free-text **Manual Input**.

### Axis 4 — Bounded-Context (`OWNS`) Cohesion Alert & Dual-Track Classification
- **Entity `OWNS` Cohesion Alert:** Flag if two concurrent stories `ALTER` the same primary entity unnecessarily or fracture an atomic state-transition invariant.
- **Dual-Track Tagging:** Tag every Epic and Story as **`product_capability`** (direct persona JTBD value) or **`platform_enabler`** (foundational auth, tenancy, observability, or queue substrate with measurable SLOs).

### Axis 5 — Rolling-Wave Horizon (`Now / Next / Later`) & Tarjan/Kahn Acyclic Epic DAG
- **Horizon Mapping (`1:1` with PRD Priority):**
  - `Now` $\leftrightarrow$ `P0_MVP` (fully sliced into `CS`-verified Stories, ready for Epic README confirmation).
  - `Next` $\leftrightarrow$ `P1_CORE` (preserved Epics with `provides`/`consumes` contracts + `deferred_reason`).
  - `Later` $\leftrightarrow$ `P2_SCALE` (preserved strategic/scale Epics with `provides`/`consumes` contracts + `deferred_reason`).
- **Tarjan SCC + Kahn Topological Sort (`specs/roadmap/epic-dependency-dag.yaml`):**
  1. Every dependency edge (`EPIC-B` consumes `EPIC-A`) MUST cite concrete `[@entity:*]`, `[@api:*]`, or `[@pattern:*]` anchors.
  2. Verify **`0` strongly connected cycles (Tarjan SCC)** and **`0` forward intra-epic story dependencies (Kahn sort)**.
  3. Scaffold strictly **one** `specs/epics/<vs>/<epic>/epic.md` file per Epic (`status: draft`, `readme.readme_status: DRAFT`, compact `owns_anchors / mutates_anchors / consumes_anchors` pointers, `0` `_process/` files in `specs/`) for 2-Phase alignment via `epic-sync` (`DRAFT -> USER_CONFIRMED`).

```yaml
epics:
  - id: "EPIC-01"
    title: "Multi-Tenant Identity, Auth & Fail-Closed RLS Foundation"
    value_stream: "VS-01"
    track: "platform_enabler"
    horizon: "Now"
    fr_coverage: ["[@fr:FR-01]", "[@fr:FR-02]", "[@fr:FR-03]"]
    provides: ["[@entity:Tenant]", "[@entity:User]", "[@api:POST-auth-session]"]
    consumes: []
  - id: "EPIC-08"
    title: "Tiered Billing, Usage Metering & B2B2B Agency Sub-Workspaces"
    value_stream: "VS-03"
    track: "product_capability"
    horizon: "Next"
    deferred_reason: "Sequenced after P0_MVP tenant workflow adoption; schema reserves tenant_id + parent_agency_id so zero destructive migration is needed in P1_CORE."
    promotion_trigger: ">= 5 active pilot tenants completing core workflow loop"
    fr_coverage: ["[@fr:FR-18]", "[@fr:FR-19]", "[@fr:FR-20]"]
    provides: ["[@entity:SubscriptionPlan]", "[@entity:AgencySubWorkspace]", "[@api:POST-billing-checkout]"]
    consumes: ["[@entity:Tenant]", "[@entity:User]"]
```

---

## 4. Brownfield `edit-prd` Amendment & 3-Tier Change Protocol Hook
When amending an existing Brownfield PRD or Roadmap (`specs/PRODUCT.md`, `specs/ROADMAP.md`):
1. **Interrogate Dual-Source State First (`Spec ∪ Code`):** Inspect `.iwish/state/project-scan-census.json` (plus `unclassified_artifacts_by_cluster` and `hidden_or_tool_roots`), `.iwish/state/project-health-reconciliation.yaml`, physical schemas, routes, and active Hubs before authoring FRs so planned-but-unimplemented capabilities (`SPEC_ONLY_UNIMPLEMENTED`) and undocumented code (`CODE_ONLY_UNDOCUMENTED`) are both captured without silent drops. When `scale_sharding_recommended: true`, emit `specs/product/fr-catalog/dom-*.md` shards linked from `specs/product/prd-and-functional-reqs.md` and `specs/roadmap/legacy-spec-disposition.yaml` (never collapse large systems into a tiny summary table).
2. **Classify Change Tier:**
   - **Tier 1 (`Non-Breaking Additive`):** Net-new atomic FR/Story within existing contracts -> upsert row, run `iwish sync` + `iwish gate`.
   - **Tier 2 (`Contract / Schema / Cross-Epic Shift`):** Alters `[@entity:*]`, `[@api:*]`, or Epic `provides`/`consumes` -> run `iwish impact <id>`, mark affected `epic.md` `readme_status: STALE`, and re-confirm via **`Unified Inline Ask`** (`epic-sync`).
   - **Tier 3 (`Strategic / Value-Prop Pivot`):** Changes target persona, business/pricing model, or active portal topology -> route to `idea-challenger` / `diverge-idea` before mutating Hub #1 or Hub #8.

---

## 5. Node 4 — Plane B `RoadmapSchedulerEngine` (`Wave x Track`, `Phase 0 Schema Seal` & Sprint Lanes)
At Node 4 (or standalone `/plan-roadmap`), invoke deterministic Plane B scheduling (`src/iwish/sync_engine/roadmap_scheduler.py`):
1. **Portfolio Scheduling (`iwish_sync_ssot` / `iwish roadmap plan-product`):**
   - Splits `completed` baseline Epics from active Epics and runs **Tarjan SCC** (`0` macro cycles; if a cycle is detected, emits `EPIC-X.P1 / EPIC-X.P2` phase-slicing proposals).
   - Clusters active Epics across **Disjoint DB Write-Set Tracks (`Track 1..K`, $K \le 5$)** from `OWNS / MUTATES` entity anchors; if two concurrent Wave Epics share a mutated entity, automatically emits a **`Phase 0 Schema Seal`** gate before parallel worktree dispatch.
   - Runs **Invariant-Weighted Kahn Topological Wave Sort (`Wave 1..M`)** (prioritizing `Now -> Next -> Later`, `platform_enabler`, downstream unblock fan-out, and write-set weight), updating `specs/ROADMAP.md`, `specs/roadmap/epic-dependency-dag.yaml`, and `.iwish/state/roadmap-lock.json`.
2. **Intra-Epic Sprint Scheduling (`iwish_sync_ssot` / `iwish roadmap plan-epic --epic <id>`):**
   - Verifies `0` story cycles and `0` orphan `story.md` files on disk.
   - Packs Kahn-ready stories into capacity-clamped **`Sprint 1..M` waves (`<= 3–4` parallel stories)** only when both `target_files` ($T_i \cap T_j = \emptyset$) and DB write-sets ($W_i \cap W_j = \emptyset$) are disjoint, writing `epic.md §1.5` and `.iwish/state/roadmap-lock.json`.
3. **Live Unblocking (`iwish roadmap next | complete-story <id> | complete-epic <id>`):**
   - Recomputes `in_degree` atomically on Story/Epic completion and surfaces newly unblocked `READY NOW` Sprint waves or next-Wave Epics.
