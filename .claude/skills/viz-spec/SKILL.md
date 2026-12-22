---
name: viz-spec
version: "2.10.0"
category: architecture
binds_flow: viz-spec
control_mode: causal_dag_artifact
default_hitl_profile: milestone
output_artifact_role: derived_visual_artifact
aliases:
  - visualize-project-spec
  - viz-arch
  - arch-viz
  - project-viz
composes_skills:
  - architect
provides_contracts:
  - file:specs/architecture/visuals/architecture-phasing-simulator.html
  - file:specs/architecture/visuals/iwish-ssot-bundle.json
outputs:
  - specs/architecture/visuals/architecture-phasing-simulator.html
  - specs/architecture/visuals/iwish-ssot-bundle.json
  - specs/architecture/visuals/iwish-ssot-bundle.js
  - specs/architecture/visuals/iwish-ssot-summary.json
description: "Synthesizes cross-hub specs and SSOT bundles into modular chapters and interactive `architecture-phasing-simulator.html` artifacts. Use when presenting 7-domain architecture and capacity phasing. For FE portals use preview-fe."
---

# 🏛️ Composite Skill: `viz-spec` (Multi-View Cross-Hub Project Spec & Capacity Phasing Workbench)

## 1. Three-Node B+C Execution Spine, Compact Summary & `Auxiliary Craft Slot`
`viz-spec` orchestrates a 3-node `.iwish/flows/viz-spec.yaml` pipeline that compiles `specs/PROJECT_OVERVIEW.md`, live SSOT hubs/spokes, compact `< 3 KB` `iwish-ssot-summary.json`, and `iwish-ssot-bundle.js` (`window.__IWISH_SSOT__`) into a bespoke **`Derived Visual Artifact` (`NOT SSOT`)** at `specs/architecture/visuals/architecture-phasing-simulator.html` (`<!-- @iwish-viz-provenance: agent-v2v4 -->`):
- **Wave-Stepped Dispatch (`Pattern 5.3`):** Run `iwish brief viz-spec` to load the active node + `Pre-Read References` + `system-atlas` companion pointers into the Turn-Tail Recency Zone, require concise `mode:return-to-caller` worker receipts (record 1-line `skip_rationale` if skipped), and advance fail-closed via `iwish brief viz-spec --wave next`.
1. **Node 1 (`align_architecture_phasing_and_ssot_bundle` — `architect`):** Aligns Hub #2 ADRs/phasing and exports `iwish-ssot-bundle.{json,js}` alongside `iwish-ssot-summary.json` (`< 3 KB` schema keys, entity/API/ADR counts, `degraded_inputs`, and sample records so the Builder grasps bundle shape in a single read).
2. **Node 2 (`compile_derived_project_spec_workbench` — `viz-spec` Builder):** Reads `iwish-ssot-summary.json` + live Hub/Spoke files (`PRODUCT.md`, `feature-hierarchy-dag.md`, `user-journeys.md`, `DATA_AND_API.md`, `DESIGN.md`, `AI_AND_AGENTS.md`, `ARCHITECTURE.md`, `SECURITY_AND_OPS.md`, `ROADMAP.md`) and pre-reads the Section 4 craft references for baseline floor and visual inspiration (never as a fixed layout template). Enforce Dual-Engine composition via `system-atlas`:
   - **Single-File Inline `srcdoc` Archify Stage Floor (View 5B Bounded-Context ERD, View 5C Protocol/Agent Sequence & View 7 Live Runtime Topology + Little's Law Stress Overlay):** Compile Archify Showcase diagrams (`iwish viz diagram deliver ... --quality showcase` in `specs/architecture/diagrams/*.html`, with CSP-hashed `postMessage` telemetry bridge), then **embed all Archify HTML artifacts inline** inside a UTF-8 Base64 JSON block (`<script type="application/json" id="iwish-inline-archify-docs">`) inside `architecture-phasing-simulator.html` and hydrate via `iframe.srcdoc` (`atob` + `TextDecoder("utf-8")`) with `data-present="true"` on `<html>` and `<style>#btn-present { display: none !important; }</style>` (preserving CSP `'sha256-...'` script hashes, keeping Archify's inner `.toolbar`, minimap, semantic lens, and `.pulse-dot` motion alive instead of hiding them under `?embed=1` / `data-embed="true"`, and avoiding sibling `<iframe src="../diagrams/...">` or `<a href="../diagrams/...">` references that trigger OS per-file TCC sandbox `is not readable` errors on `file://`). Provide an **in-page Fullscreen toggle** (`.archify-stage-wrap.is-fullscreen` + `Esc` key exit), eliminate duplicate outer `Preset:` `<select>` controls (let Archify's inner toolbar stay the single visual-identity controller; outer controls focus on domain triggers like `Simulate Crash Load`, `Reset Healthy`, `Fullscreen`, syncing only `theme` and live stress/phase telemetry via `postMessage`), and never fake `erd` or `sequence` with Floorplan boxes.
   - **View 8 Interactive 4-Layer Floorplan & BFS Lineage:** Mount **Floorplan (`IWishVizRuntime.SystemAtlasCanvas.mount(...)`, keeping `#system-atlas-svg`, `DiagramViewport` & `SystemMapCanvas` compatible)** for the Interactive `UI -> API -> Service -> DB` SSOT Floorplan & BFS Lineage Tracer.
   - **ADR Legacy Tuck, FinOps Interactive Visual Simulator & Dual-Horizon Regional Compliance:** When `window.__IWISH_SSOT__.tech_decision_registry`, `unit_economics`, or `regional_compliance` are present:
     - Keep active ADRs/TDRs/policies primary while tucking `ABSORBED`/`SUPERSEDED` legacy ADRs into a collapsed `"Legacy Archive"` drawer.
     - For `unit_economics`, render **`>= 2` reactive offline inline-SVG charts** using pure semantic `var(--...)` CSS tokens (`0` raw `#hex` outside `:root` — e.g., Per-Tenant MRR vs Stacked COGS & Gross Profit Composition + Scale Sensitivity Curve `Gross Margin %` vs Active Tenants/Load with comparison baseline dashed curve and clickable scale checkpoints), paired with a **live Per-Tenant & Fleet Cost Breakdown Table**, **clickable Phased Infra Pool Envelopes** that jump the scale slider, grounded **Authoritative Public Pricing Citations** (`PUBLIC_LIST_BENCHMARK`), and interactive **Regional Residency Cell + Add-On controls** whenever `regional_residency_cell_deltas` exist.
     - For `regional_compliance`, render a **Dual-Horizon Multi-Region Regulatory Compliance Matrix** clearly separating **`As-Is Code Status`** (`COVERED | PARTIAL | MISSING` pre-build baseline) from **`To-Be Spec & Roadmap Status`** (`SPEC_COVERED_READY_TO_BUILD` pure-software closable vs `SPEC_COVERED_PLUS_LEGAL_GATE` architecture-solved + explicit non-code legal/entity/licensing/audit prerequisite), mapped Solution Pillars, remediation Stories/Epics, Official Statute links, and dual-horizon filter chips.
   - **Zero Hardcoded Roadmap Counts & Standalone Inline SSOT:** Never hardcode static Epic, Story, or Wave numbers (e.g., `"12-Epic / 60-Story"` or fixed `"Wave 1..6"` filter buttons); render all roadmap counts, metrics, and wave filter tabs dynamically from `window.__IWISH_SSOT__.roadmap` (`evaluate_roadmap_dynamic_integrity`). Run `iwish viz arch` after authoring so the HTML embeds a self-contained inline SSOT bundle (`IWISH-INLINE-SSOT-BUNDLE`) rendering `100%` of ADRs, Bounded Contexts, and Phase Nodes in single-file previews.
3. **Node 3 (`verify_workbench_floors_and_zero_leak` — `viz-spec` Auditor, `target_write_allowed: false`):** Runs read-only `iwish viz verify --kind arch --strict-browser` (including isolated single-file `srcdoc` check and zero empty-bundle fallback banners) + 7-domain substance audit (`0%` fabricated cloud cost or revenue numbers; missing optional specs disclosed in `degraded_inputs`).
- **`Auxiliary Craft Slot` Without `:root` Conflict:** Exercise full creative freedom over layout, interactive SVG diagrams, and dual-theme `:root` / `[data-theme]` CSS tokens without importing inline chat widget stylesheets that override standalone `file://` tokens.

## 2. `Minimum Floor` vs. `Open Guidance` (`G-ANTI-CEILING`)
Follow [7-Domain Project Spec Storytelling Rubric](references/project-spec-storytelling-rubric.md) and adapt structural patterns from [Anonymized Interactive Visualization Idioms](references/anonymized-interactive-viz-idioms.md):
1. **`Minimum Floor` (`>= 7` Causal Domains + Live 4-Layer SSOT Floorplan, Zero Upper Ceiling):** Cover **(1) Positioning & Anti-Goals**, **(2) Problem & Solution**, **(3) Target Personas, Active Portals & Dynamic Acyclic Multi-Wave Epic/Story Roadmap** (surfacing mapped `[@fr:*]` coverage badges directly on Epic cards and tucking `[@nfr:*]` SLO gates into a collapsed `<details>` CTO drawer so executive views avoid sprawling flat FR-table clutter, while permitting richer deep-dive product maps whenever domain hubs warrant them), **(4) Research Evidence**, **(5) Multi-View System Topology, Colocation, Bounded-Context ERD & DDR/API Contracts**, **(6) Multi-Option ADR Trade-Offs (`1-Way` vs `2-Way Door`, distinct `rollback_trigger`, collapsed Legacy Archive)**, **(7) Domain-Native "Gonna Crash" Capacity Phasing + Interactive FinOps/Unit-Economics SVG Charts & Breakdown Table** ($L = \lambda \times W$, $\rho = \lambda / (\mu \times c)$), and **(8) Interactive 4-Layer `UI -> API -> Service -> DB` SSOT Floorplan & Drift/Orphan Map** (`window.__IWISH_SSOT__.floorplan`: `Planned To-Be` dashed vs `Built As-Is` solid, Behind-the-Screen slice filter, BFS path tracer, live DB orphan/shadow/column-drift & split-brain badges, and `"What was checked"` loud-gap summary) — expanding freely (e.g., View 9 Regional Compliance Matrix) whenever rich domain hubs warrant deeper views.
2. **Dual-Audience & Single-Language Clarity:** Pair plain-language Founder/PO summaries with progressive CTO technical depth in one unified project/user language (`0%` Franken-language mixing).
3. **`Open Guidance`:** Consider `< 60s` executive ribbons, sticky section rails, step-by-step lifecycle/sequence scrubbers, filterable feature/ERD subgraphs, collapsible CTO drawers, and optional dedicated subsystem deep-dive HTML diagrams (`specs/architecture/diagrams/<subsystem>.html` via `system-atlas`) whenever a high-complexity subsystem (`CS >= 7`, e.g. multi-loop agent runtime or complex state machine) warrants focused visual storytelling alongside the main workbench.

## 3. 5-Point HTML5 Builder Pre-Flight & Offline `file://` Guardrails
1. **Clean Standard HTML5 Closure:** Close structural and interactive tags cleanly so deep lists/tables never blow parse depth or leave nested `role="tab"`/`<button>` states open.
2. **Zero External Font CDNs (`H3`):** Never emit external Google Fonts `<link>` or `@import` URLs; use local `.woff2` assets or system UI/monospace font stacks only.
3. **Zero Network/Module/Cross-File Calls on `file://` (`H2`):** Load `<script src="vendor/tailwind-play.local.js"></script>`, `<script src="iwish-viz-runtime.js"></script>`, `<script src="iwish-ssot-bundle.js"></script>`, and optional `<script src="iwish-sections-bundle.js"></script>` directly — zero `fetch()`, zero `XMLHttpRequest`, zero `<script type="module">`, and zero external sibling `<iframe src="../diagrams/...">` or `<a href="../diagrams/...">` navigations (inline Base64-encoded Archify docs via `#iwish-inline-archify-docs` + `iframe.srcdoc` + in-page Fullscreen so standalone `file://` remains 100% OS sandbox-safe).
4. **Zero Code-Viewer Tabs (`H4`):** Never render `"View Code"` or `"code"` tab labels inside the specification workbench.
5. **Explicit WCAG AA Theme Pairs (`H8`) & XSS Safety:** Separate solid accent button fills (`--accent-primary`) from high-contrast readable accent text (`--accent-text >= 4.5:1`), declare `color-scheme: dark` / `light`, wrap `<a>`, `<option>`, `<code>`, `<details summary>`, and **every custom inline `<svg>` chart element (`fill`, `stroke`)** inside `:root` semantic CSS variables (`0` raw `#hex` outside `:root`), escape dynamic strings via `IWishVizRuntime.esc()`, verify WCAG AA `>= 4.5:1` computed contrast across `375px..1920px` in both Light & Dark themes, and leak zero workstation paths.

## 4. Pre-Read Craft References (Mandatory Read as Baseline & Inspiration — Never a Rigid Template or Ceiling)
Read both files before authoring to ground the `>= 7` domain floor and gather interactive visualization inspiration, while freely inventing richer bespoke layouts, views, and companion diagrams suited to the project:
- [7-Domain Project Spec Storytelling Rubric](references/project-spec-storytelling-rubric.md)
- [Anonymized Interactive Visualization Idioms](references/anonymized-interactive-viz-idioms.md)
