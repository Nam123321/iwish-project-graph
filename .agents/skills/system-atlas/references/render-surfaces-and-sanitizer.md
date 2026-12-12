# Render Surfaces, Achromatic Calm & 2-Layer Sanitizer

## 1. Dual-Engine Workbench Embedding (`SystemAtlasCanvas` + Archify `?embed=1`)
Inside composite HTML workbenches (`specs/architecture/visuals/architecture-phasing-simulator.html`), combine **both** engines strictly by archetype instead of drawing fake ERD/Sequence cards inside Floorplan:
- **Engine 1 — Floorplan Spatial Module (`IWishVizRuntime.SystemAtlasCanvas.mount(hostEl, atlasPayload, options)`):** Use for **Codebase Floorplan Drill-In (`Overview -> Module -> File/Route`, `Screens`, `Flows`, `Tour`, `Health`)**, **4-Layer BFS Lineage Tracer**, and **Hub `H1..H8` Spatial Filters** (`setLoad()` / `setPhase()` supported without overriding `:root`).
- **Engine 2 — Archify Showcase Engine (`diagram_engine` `?embed=1` + CSP-Hashed `postMessage` Bridge):** Use for **Structured Technical Diagrams** (`erd`, `sequence`, `workflow`, `dataflow`, `lifecycle`, `waterfall`, `explainer`) and **Executive Runtime Topology + Live Little's Law "Gonna Crash" Overlay** (`architecture` showcase):
  - Embed via `<iframe src="../diagrams/<name>.html?embed=1">` with an external **Preset Switcher (`signal-flow | editorial | blueprint | classic`)** and **Fullscreen (`?present=1`)** link.
  - Broadcast `postMessage({ type: "iwish-littles-law" | "iwish-diagram-sync", theme, preset, phase, nodes, hotEdges })` so host Dark/Light mode and Little's Law sliders drive live `rho` badges, crash glow, dormant opacity, and hot edge pulses directly inside the Archify SVG with zero CSP errors (`inject_embed_telemetry_bridge()` hashes the bridge script automatically).

## 2. Surface B — Standalone Offline HTML (`iwish viz atlas` & `iwish viz diagram`)
When answering ad-hoc feature, schema, protocol, or PR visualization requests, emit one self-contained HTML artifact:
- **Zero Network & Zero Daemons:** Set `connect-src 'none'` in Content-Security-Policy, compute exact `sha256-...` hashes for every executable `<script>` block, stamp `<!-- @iwish-viz-provenance: system-atlas -->` (or `diagram-standalone` for Mode 2 diagrams) in lines 1–5, and strip local home directory paths.
- **Achromatic Editorial Palette:** Light Paper default (`#f3f3f1` canvas, `#ffffff` cards, `border-radius: 20px`) with Dark Charcoal toggle (`#0f0f0f` canvas, `#191919` cards). Confine semantic accent color (`< 5%` surface area) to compact `30x30` `.ico` icon badges, hairline status highlights, and edge strokes—avoiding washed navy backgrounds (`#0E1420`) or glaring neon (`#00D4FF`).
- **Visibility & Interactive Gems:** Always declare `.view-layer[hidden], svg [hidden], [hidden] { display: none !important; }`, provide bidirectional BFS `Route Probe`, `As-Is / To-Be` filter, `Export SVG` + `Export 2x PNG`, and `F` fullscreen toggle.

## 3. Mandatory 2-Layer Trademark Sanitization (`src/iwish/visual_engines/trademark_sanitizer.py`)
All outputs rendered through `diagram_engine_runner.py` (`sequence`, `erd`, `workflow`, `dataflow`, `lifecycle`, `class`, `timeline`, `waterfall`, `pr-diff`, `explainer`) automatically enforce both layers:
1. **Layer 1 (`inject_clean_ir_flags`):** Clones the IR JSON and forces `meta.feedback_links = false` plus clean `<title>` text before executing the Node engine.
2. **Layer 2 (`sanitize_diagram_output`):** Strips `.colophon`, `<footer class="page-feedback">`, third-party `<meta name="generator">` strings, SVG data-URI brand favicons, generator `<desc>` attributions, external promo links, and user-visible third-party brand labels while recalculating exact SHA-256 `script-src` CSP headers.
