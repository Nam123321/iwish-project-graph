# Anonymized, Domain-Neutral Interactive Visualization Idioms (`viz-spec` & `archify`)

> **Clean-Room Synthetic Reference (`"Acme Order Queue"`):** All interactive idioms below are `100%` domain-neutral structural patterns illustrated using a synthetic **"Acme Order Queue"** order-fulfillment service (`Web Checkout Portal` + `Warehouse Worker CLI` + `PostgreSQL Outbox` + `Worker Pool`). Never copy literal Acme labels into real projects; adapt each idiom's topology, metrics, and copy to the target project's `specs/PROJECT_OVERVIEW.md`, live SSOT hubs, and `window.__IWISH_SSOT__`.

---

## Idiom 1: `1. Positioning & Feature Component Map`
- **Narrative Goal:** Let a non-technical stakeholder grasp *what the system is, who uses each surface, and what is explicitly out of scope* in `< 30 seconds`, while letting an engineer click any capability node to see its owning module, `[@fr:*]` invariants, and active horizon (`P0_MVP | P1_CORE | P2_SCALE`).
- **Acme Order Queue Structural Pattern:**
  - **Top Context Strip:** Mission statement, `greenfield | brownfield` badge, North Star KPI (`Order-to-Pick Latency p95 < 400ms`), and an explicit **Anti-Goals** pill row (e.g., *"No custom carrier fleet routing in Phase 1"*).
  - **Interactive Portal-to-Capability Grid:** Filterable pills by persona (`Shopper`, `Warehouse Lead`, `Ops SRE`) highlighting connected feature cards (`Cart Checkout`, `Idempotent Payment Hold`, `Pick-List Batching`, `Dead-Letter Replay`) and dimming non-selected paths without hiding them.

---

## Idiom 2: `2. Step-by-Step Request Lifecycle Player`
- **Narrative Goal:** Replace static wall-of-boxes diagrams with a causal `Step 1 .. Step N` scrubber (`Prev / Next / Play` + failure-branch toggle) tracing a single concrete request across architectural layers, locks, and data boundaries.
- **Acme Order Queue Structural Pattern:**
  - **Happy-Path vs. Failure-Recovery Toggle:**
    - *Happy Path (`5` steps):* `1. POST /v1/orders (Idempotency-Key)` $\rightarrow$ `2. Inventory CAS Reservation (PostgreSQL SERIALIZABLE / FOR UPDATE)` $\rightarrow$ `3. Transactional Outbox Commit (orders + outbox_events)` $\rightarrow$ `4. Worker Poll & Carrier Label RPC (timeout = 1500ms)` $\rightarrow$ `5. Pick-Ticket Ready Notification`.
    - *Failure Branch:* Simulates downstream carrier HTTP `503` at Step 4, highlighting Circuit Breaker `OPEN`, exponential backoff + jitter, and `<topic>.dlq` quarantine while proving Step 2–3 order durability remains intact.
  - **SVG Callout Synchronization:** Selecting step $k$ highlights active SVG node $k$ + edge $(k-1 \to k)$ via semantic CSS variables (`var(--accent-primary)`) and updates an adjacent state-delta card (`Read/Write Entities`, `Latency Budget`, `Failure Guard`).

---

## Idiom 3: `3. Domain-Native Capacity & Bottleneck Simulator`
- **Narrative Goal:** Make Little's Law ($L = \lambda \times W$) and queueing saturation ($\rho = \lambda / (\mu \times c)$) visceral using the project's **actual domain load drivers** (never hardcoded cloud dollar bills when unmeasured; surface missing telemetry via `degraded_inputs`).
- **Acme Order Queue Structural Pattern:**
  - **Domain Controls (`>= 2` Sliders + Phase Preset Buttons `P1 / P2 / P3`):**
    - Slider A: Peak Checkout Arrival Rate $\lambda$ (`5 .. 500 orders/sec`).
    - Slider B: Carrier / DB Residency $W$ (`20ms .. 400ms`) or Worker Pool Concurrency $c$ (`4 .. 64 slots`).
  - **Live Saturation & "Gonna Crash" Readout:**
    - Computes $\rho = \lambda / (\mu \times c)$ and hockey-stick queue wait $W_q \propto \frac{\rho}{1 - \rho}$.
    - Transitions component badges cleanly across `< 75% Healthy`, `75%–85% Upgrade Trigger Fired` (e.g., *"Introduce PgBouncer transaction pooling + partitioned outbox consumers"*), and `>= 90% Saturation Collapse`.

---

## Idiom 4: `4. Multi-Option ADR Trade-Off Lens`
- **Narrative Goal:** Prevent architecture docs from reading like unquestioned decrees by letting readers compare the **Chosen Option** side-by-side against **Rejected Alternatives** and the **Rollback Trigger** for every `[@adr:ADR-*]`.
- **Acme Order Queue Structural Pattern:**
  - **Reversibility Filter (`All | 1-Way Door | 2-Way Door`):** Highlights irreversible commitments (`1-Way Door`: e.g., `ADR-001` Single-Region PostgreSQL + Outbox vs. Distributed Kafka Day-1) distinctly from reversible adapters (`2-Way Door`: e.g., `ADR-002` Carrier Webhook Retry Policy).
  - **Option Comparison Cards:** Selecting any option tab (`ARCH-OPT-1 Chosen` vs `ARCH-OPT-2 Rejected`) displays explicit `Pros`, `Cons`, `Operational Complexity`, and the distinct quantitative **`Rollback / Upgrade Trigger`** (`Outbox poll lag p95 > 2.0s for 15m` — never duplicating `decision_outcome` text).

---

## Idiom 5: `5. Collapsible Executive-to-CTO Progressive Drawer`
- **Narrative Goal:** Serve both non-technical Founders/PMs and Staff/Principal Engineers on the same screen without overwhelming either audience or truncating deep technical truth.
- **Acme Order Queue Structural Pattern:**
  - **Layer 1 (Always Visible — Founder / PM Plain Language):** Crisp `< 60-word` outcome card explaining business impact, user experience guarantee, and delivery horizon (`Now / Next / Later`).
  - **Layer 2 (Expandable `<details>` or Slide-Over Drawer — CTO / Engineer Spec):** Reveals exact DDR ownership (`OWNS: orders, order_items | MUTATES: inventory_lots`), SQL/ORM isolation level, `R-COLOC` module boundaries, and workspace-relative spec anchors (`specs/ARCHITECTURE.md`, `specs/data/entities-and-ddr.md`), escaped via `IWishVizRuntime.esc()` and keyboard-dismissible (`Escape`).

---

## Idiom 6: `6. Interactive Multi-Portal Feature Hierarchy & End-to-End Userflow Map`
- **Narrative Goal:** Visualize `specs/product/feature-hierarchy-dag.md` (`tree` / `workflow` archetypes) alongside `specs/product/user-journeys.md` so readers trace how personas traverse portal surfaces, functional requirements (`[@fr:*]`), and Epic delivery waves without hunting through flat Markdown tables.
- **Acme Order Queue Structural Pattern:**
  - **Portal & Horizon Switcher (`All Portals | Web Checkout | Warehouse CLI` x `Now | Next | Later`):** Collapsible tree/swimlane graph connecting `Portal -> Feature Group -> Atomic FR -> Owning Epic` with live search highlighting and badge counts from `iwish-ssot-bundle.js`.
  - **Interactive Userflow Path Stepper:** Clicking a user journey (`Guest Express Checkout` or `Damaged Lot Quarantine`) illuminates the ordered screen-to-API transition path (`Cart Drawer -> Address Validation -> Payment Hold -> Pick-Queue Dispatch`), surfacing alternate/error recovery branches (`Card Declined -> Retry / Saved Method`) inline.

---

## Idiom 7: `7. Bounded-Context ERD & Runtime/Agent Sequence Lifeline`
- **Narrative Goal:** Combine `archify`'s `erd` and `sequence` archetypes inside Domain 5 so engineers inspect physical persistence boundaries (`OWNS / MUTATES / READS`) and cross-service/agent execution lifelines side-by-side.
- **Acme Order Queue Structural Pattern:**
  - **Bounded-Context Subgraph ERD:** Groups tables into color-coded domain hulls (`Ordering Context`: `orders`, `order_items`, `outbox_events`; `Inventory Context`: `inventory_lots`, `reservations`), rendering primary/foreign keys, tenant isolation badges (`RLS FORCED`), and dashed cross-context event edges instead of tight cross-domain joins.
  - **Synchronized Sequence Lifeline (`sequence` / `waterfall`):** Interactive actor-to-service lifelines (`Client -> API Gateway -> Order Service -> PostgreSQL -> Outbox Worker`) with hoverable message arrows showing payload schema, timeout/retry policy, idempotency key scope, and p95 latency budget spans.

---

## Idiom 8: `8. Interactive Unit Economics Composition, Scale Sensitivity Curve & Live Breakdown Table`
- **Narrative Goal:** Move FinOps sections beyond static prose warnings by pairing sliders/selectors with **`>= 2` live reactive offline SVG charts** and a synchronized per-unit + fleet cost breakdown table so founders and CTOs immediately see *why* Gross Margin drops or recovers across pricing, billing mode, workload volume, and regional deployment cells.
- **Acme Order Queue Structural Pattern (`>= 2` Charts Baseline, Open to Deeper Breakdowns):**
  - **Chart 1 — Stacked Per-Tenant MRR vs COGS & Gross Profit Composition (`<svg>`):** Three vertical bars comparing (a) **Total Tenant MRR** (Base Plan + Managed Credits + Regional Cell Add-On), (b) **Stacked COGS** (Shared Direct Infra + Shared Indirect DevOps + Variable Seat/Order Usage + Managed AI Tokens + Regional Cell Delta), and (c) **Net Gross Profit**, color-coded semantically with `:root` variables (`var(--accent-primary)`, `var(--status-info)`, `var(--status-warn)`, `var(--accent-orange)`, `var(--status-danger)`, `var(--status-good)` — zero hardcoded `#hex`).
  - **Chart 2 — Scale Sensitivity Curve (`Gross Margin %` vs Active Tenants/Scale):** Plots Gross Margin (`0..100%`) across scaling bands (`P1 -> P2 -> P3`), horizontal dashed Floor (`65%`) & Target (`75%`) thresholds, an optional comparison dashed baseline (e.g., `BYOK/Self-Key` baseline overlaid when viewing `Managed Credits`), a live moving cursor at the active slider point, and **clickable scale checkpoints** (`50`, `100`, `400`, `800`, `2000`, `6000`) jumping the slider cleanly.
  - **Live Breakdown & Clickable Phase Envelopes Table:** Synchronized component rows (`Per-Tenant / mo`, `% of MRR`, `Fleet Total / mo`) paired with Phased Infra Pool rows clickable to jump directly to each phase's reference scale, plus Regional Cell & Residency Add-On toggles (`region-primary ($0)` vs sovereign cells).

---

## Idiom 9: `9. Single-File Inline srcdoc Diagram Stage & Dual-Horizon Compliance Matrix`
- **Narrative Goal:** Eliminate OS `file://` cross-file sandbox errors (`ERR_ACCESS_DENIED`), `?embed=1` stripped animations, duplicate outer preset clutter, and misleading `"MISSING"` compliance alarms caused by conflating pre-build brownfield code with target architectural coverage.
- **Acme Order Queue Structural Pattern:**
  - **Inline Base64 `srcdoc` Stage (`data-present="true"`):** Store compiled Archify diagrams inside `<script type="application/json" id="iwish-inline-archify-docs">`, set `data-present="true"` on `<html>` + `<style>#btn-present { display: none !important; }</style>` without editing inline `<script>` tags (keeping CSP `'sha256-...'` intact), hydrate `iframe.srcdoc` on view activation, attach an in-page `.is-fullscreen` toggle + `Escape` exit, and avoid outer duplicate `Preset:` dropdowns so Archify's inner toolbar owns visual styling cleanly while parent buttons drive domain stress (`Simulate Overload`, `Reset Healthy`) over `postMessage`.
  - **Dual-Horizon Compliance Matrix (`As-Is Code` vs `To-Be Spec & Legal Gate`):** Never present a pre-build `MISSING` or `PARTIAL` brownfield audit status without its paired target coverage column (`SPEC_COVERED_READY_TO_BUILD` pure-software closable vs `SPEC_COVERED_PLUS_LEGAL_GATE` architecture-solved + explicit non-code legal/entity/licensing/audit prerequisite), remediation Story/Epic chips, and dual-horizon filters.
