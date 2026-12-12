---
name: viz-spec
version: "2.10.0"
category: architecture
binds_flow: viz-spec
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
- **Wave-Stepped Dispatch (`Pattern 5.3`):** Run `iwish brief viz-spec` to load the active node + `Pre-Read References` + `system-atlas` companion pointers into the Turn-Tail Recency Zone, require `<= 15`-line `mode:return-to-caller` worker receipts, and advance fail-closed via `iwish brief viz-spec --wave next`.
1. **Node 1 (`align_architecture_phasing_and_ssot_bundle` — `architect`):** Aligns Hub #2 ADRs/phasing and exports `iwish-ssot-bundle.{json,js}` alongside `iwish-ssot-summary.json` (`< 3 KB` schema keys, entity/API/ADR counts, `degraded_inputs`, and sample records so the Builder grasps bundle shape in a single read).
2. **Node 2 (`compile_derived_project_spec_workbench` — `viz-spec` Builder):** Reads `iwish-ssot-summary.json` + live Hub/Spoke files (`PRODUCT.md`, `feature-hierarchy-dag.md`, `user-journeys.md`, `DATA_AND_API.md`, `DESIGN.md`, `AI_AND_AGENTS.md`, `ARCHITECTURE.md`, `SECURITY_AND_OPS.md`, `ROADMAP.md`) and pre-reads the Section 4 craft references for baseline floor and visual inspiration (never as a fixed layout template). Enforce Dual-Engine composition via `system-atlas`: embed compiled **Archify Showcase diagrams** (`iwish viz diagram deliver ... --quality showcase` in `specs/architecture/diagrams/*.html`, with CSP-hashed `postMessage` telemetry bridge) via `<iframe src="../diagrams/...html?embed=1">` for **View 5B Bounded-Context ERD**, **View 5C MCP/Protocol Sequence**, and **View 7 Live Runtime Topology + Little's Law "Gonna Crash" Overlay** (with Preset switcher `signal-flow|editorial|blueprint|classic`, Fullscreen `?present=1` link, and Dark/Light theme sync — never fake `erd` or `sequence` using Floorplan boxes), while mounting **Floorplan (`IWishVizRuntime.SystemAtlasCanvas.mount(...)`, keeping `#system-atlas-svg`, `DiagramViewport` & `SystemMapCanvas` compatible)** for **View 8 Interactive 4-Layer Codebase Floorplan & BFS Lineage Tracer**. When `window.__IWISH_SSOT__.tech_decision_registry`, `unit_economics`, or `regional_compliance` are present: keep active ADRs/TDRs/policies primary while tucking `ABSORBED`/`SUPERSEDED` legacy ADRs into a collapsed `"Legacy Archive"` drawer; render an interactive Direct/Indirect Infra + AI COGS vs Pricing Gross Margin simulator (grounded with citation URLs and `PUBLIC_LIST_BENCHMARK` provenance); and render a filterable Multi-Region Regulatory Compliance Matrix (`COVERED | PARTIAL | MISSING` with official statute links and gap Epics). **Zero Hardcoded Roadmap Counts:** Never hardcode static Epic, Story, or Wave numbers (e.g., `"12-Epic / 60-Story"` or fixed `"Wave 1..6"` filter buttons); render all roadmap counts, metrics, and wave filter tabs dynamically from `window.__IWISH_SSOT__.roadmap` (`evaluate_roadmap_dynamic_integrity`). Run `ArchPhasingCompiler` after authoring so the HTML embeds a self-contained inline SSOT bundle (`IWISH-INLINE-SSOT-BUNDLE`) that renders `100%` of ADRs, Bounded Contexts, and Phase Nodes even in isolated single-file IDE previews.
3. **Node 3 (`verify_workbench_floors_and_zero_leak` — `viz-spec` Auditor, `target_write_allowed: false`):** Runs read-only `SemanticRenderHealthVerifier` (`strict_browser=True`, including isolated single-file `srcdoc` check and zero empty-bundle fallback banners) + 7-domain substance audit (`0%` fabricated cloud cost or revenue numbers; missing optional specs disclosed in `degraded_inputs`).
- **`Auxiliary Craft Slot` Without `:root` Conflict:** Exercise full creative freedom over layout, interactive SVG diagrams, and dual-theme `:root` / `[data-theme]` CSS tokens without importing inline chat widget stylesheets that override standalone `file://` tokens.

## 2. `Minimum Floor` vs. `Open Guidance` (`G-ANTI-CEILING`)
Follow [7-Domain Project Spec Storytelling Rubric](references/project-spec-storytelling-rubric.md) and adapt structural patterns from [Anonymized Interactive Visualization Idioms](references/anonymized-interactive-viz-idioms.md):
1. **`Minimum Floor` (`>= 7` Causal Domains + Live 4-Layer SSOT Floorplan, Zero Upper Ceiling):** Cover **(1) Positioning & Anti-Goals**, **(2) Problem & Solution**, **(3) Feature Hierarchy Map, Personas, Multi-Portal Userflows & Roadmap**, **(4) Research Evidence**, **(5) Multi-View System Topology, Colocation, Bounded-Context ERD & DDR/API Contracts**, **(6) Multi-Option ADR Trade-Offs (`1-Way` vs `2-Way Door`, distinct `rollback_trigger`)**, **(7) Domain-Native "Gonna Crash" Capacity Phasing** ($L = \lambda \times W$, $\rho = \lambda / (\mu \times c)$), and **(8) Interactive 4-Layer `UI -> API -> Service -> DB` SSOT Floorplan & Drift/Orphan Map** (`window.__IWISH_SSOT__.floorplan`: `Planned To-Be` dashed vs `Built As-Is` solid, Behind-the-Screen slice filter, BFS path tracer, live DB orphan/shadow/column-drift & split-brain badges, and `"What was checked"` loud-gap summary) — expanding freely whenever rich domain hubs warrant deeper views.
2. **Dual-Audience & Single-Language Clarity:** Pair plain-language Founder/PO summaries with progressive CTO technical depth in one unified project/user language (`0%` Franken-language mixing).
3. **`Open Guidance`:** Consider `< 60s` executive ribbons, sticky section rails, step-by-step lifecycle/sequence scrubbers, filterable feature/ERD subgraphs, collapsible CTO drawers, and optional dedicated subsystem deep-dive HTML diagrams (`specs/architecture/diagrams/<subsystem>.html` via `system-atlas`) whenever a high-complexity subsystem (`CS >= 7`, e.g. multi-loop agent runtime or complex state machine) warrants focused visual storytelling alongside the main workbench.

## 3. 5-Point HTML5 Builder Pre-Flight & Offline `file://` Guardrails
1. **Clean Standard HTML5 Closure:** Close structural and interactive tags cleanly so deep lists/tables never blow parse depth or leave nested `role="tab"`/`<button>` states open.
2. **Zero External Font CDNs (`H3`):** Never emit external Google Fonts `<link>` or `@import` URLs; use local `.woff2` assets or system UI/monospace font stacks only.
3. **Zero Network/Module Calls on `file://` (`H2`):** Load `<script src="vendor/tailwind-play.local.js"></script>`, `<script src="iwish-viz-runtime.js"></script>`, `<script src="iwish-ssot-bundle.js"></script>`, and optional `<script src="iwish-sections-bundle.js"></script>` directly — zero `fetch()`, zero `XMLHttpRequest`, and zero `<script type="module">`.
4. **Zero Code-Viewer Tabs (`H4`):** Never render `"View Code"` or `"code"` tab labels inside the specification workbench.
5. **Explicit WCAG AA Theme Pairs (`H8`) & XSS Safety:** Separate solid accent button fills (`--accent-primary`) from high-contrast readable accent text (`--accent-text >= 4.5:1`), declare `color-scheme: dark` / `light`, wrap `<a>`, `<option>`, `<code>`, and `<details summary>` inside semantic CSS variables, escape dynamic strings via `IWishVizRuntime.esc()`, verify WCAG AA `>= 4.5:1` computed contrast across `375px..1920px` in both Light & Dark themes, and leak zero workstation paths.

## 4. Pre-Read Craft References (Mandatory Read as Baseline & Inspiration — Never a Rigid Template or Ceiling)
Read both files before authoring to ground the `>= 7` domain floor and gather interactive visualization inspiration, while freely inventing richer bespoke layouts, views, and companion diagrams suited to the project:
- [7-Domain Project Spec Storytelling Rubric](references/project-spec-storytelling-rubric.md)
- [Anonymized Interactive Visualization Idioms](references/anonymized-interactive-viz-idioms.md)
