---
name: system-atlas
version: "3.0.0"
category: architecture
aliases:
  - system-map
  - arch-diagram
  - floorplan
  - diagram
description: "Generates grounded system maps, floorplans, feature traces, data ERDs, and diagrams into workbenches or offline HTML. Use when visualizing topology, phasing, flows, or diffs. For ADRs use architect; for 7-domain specs use viz-spec."
provides_contracts:
  - file:specs/architecture/visuals/iwish-ssot-bundle.json
  - file:specs/architecture/visuals/system-atlas.html
  - file:specs/architecture/diagrams/*.html
outputs:
  - .iwish/state/floorplan-cache.json
  - specs/architecture/visuals/iwish-ssot-bundle.json
  - specs/architecture/visuals/system-atlas.html
  - specs/architecture/diagrams/*.html
  - .iwish/state/scratch/diagrams/*.html
consumes_contracts:
  - file:specs/index.yaml
  - file:specs/ARCHITECTURE.md
default_tools:
  - Native workspace file-reading, search, and inline question tools (`ask_question`)
  - "Plane B visual & topology commands: `iwish nav --map`, `iwish viz atlas`, `iwish viz diagram`"
references:
  - references/grounding-and-archetype-matrix.md
  - references/render-surfaces-and-sanitizer.md
---

# `system-atlas` — Neutral Multi-Scope Visual Architecture & Floorplan Skill

## 1. Primary Goal & 4-Stage Neutral Pipeline
Transform any concrete engineering scope—from an entire system and its phased scaling plan down to a single feature path, database schema, protocol handshake, or pull-request diff—into an honest, non-overlapping, interactive visual artifact without domain hardcoding or third-party watermark leaks:

1. **Ground (Scoped Truth First):** Inspect only the real sources belonging to the requested scope (live codebase + imports/routes/schemas via `iwish nav --map overview --json` and `iwish nav --map alerts --json`, `architecture.json`/`plan.json`, `tech-stack-phasing.yaml` + `infra-and-ports.yaml`, feature story slices, or git diffs). Record any absent artifacts explicitly in `degraded_inputs` rather than fabricating ports, services, costs, or load numbers.
2. **Analyze & Frame (Topology vs. Facet Separation):** Select the fitting visual archetype from the 5 universal scopes in [Grounding Scopes & Visual Archetype Matrix](references/grounding-and-archetype-matrix.md). Model physical runtime services, modules, files, routes, tables, and stores as **Topology Nodes**; model governance Hubs (`H1..H8`), Epics, `As-Is`/`Planned To-Be`/`Purge` markers, and `Plain words` vs `Technical detail` views as **Filter Facets / Overlays** (never assign runtime utilization `rho` to documentation nodes).
3. **Structure & Layout (Zero-Overlap Corridor Geometry):** Arrange nodes in hierarchical layers (keeping Overview uncluttered while supporting progressive drill-in down to modules, files, and endpoints) or orthogonal corridor lanes with build-time geometry verification (`0` card-card overlaps, `0` corridor collisions, untruncated edge pills) and explicit `ACTIVE` / `DORMANT` lifecycle tags across phases.
4. **Render & Verify (Dual-Engine Routing by Archetype):** Route strictly by diagram archetype rather than collapsing structured diagrams into Floorplan boxes ([Render Surfaces, Achromatic Calm & 2-Layer Sanitizer](references/render-surfaces-and-sanitizer.md)):
   - **Engine 1 — Floorplan Spatial Module (`IWishVizRuntime.SystemAtlasCanvas`):** Exclusively for **Codebase Floorplan Room Drill-In (`Overview -> Subsystem -> Module -> File`, 1000+ nodes)**, **4-Layer BFS Lineage Tracer**, and **Hub `H1..H8` Spatial Filtering** (`setLoad()`/`setPhase()` API exposed on mount).
   - **Engine 2 — Archify Showcase Engine (`diagram_engine` + CSP-Hashed `postMessage` Embed Bridge):** Mandatory for **Structured Technical Diagrams** (`erd`, `sequence`, `workflow`, `dataflow`, `lifecycle`, `waterfall`, `explainer`) AND **Executive Runtime Topology + Live Little's Law "Gonna Crash" Overlay** (`architecture` showcase preset + live `postMessage` stress pills/edges + 4 visual presets `signal-flow|editorial|blueprint|classic` + `?embed=1` / `?present=1`). **Never fake `sequence` or `erd` with generic `SystemAtlasCanvas` cards when `diagram_engine` is available.**
   - Standalone offline HTML outputs carry `<!-- @iwish-viz-provenance: system-atlas -->` or `diagram-standalone`, `connect-src 'none'`, exact SHA-256 `script-src` CSP, `>= 4.5:1` contrast, interactive gems (`Route Probe`, `Export SVG`/`2x PNG`, `MAP`/`LENS`/`F`), and zero third-party watermarks.

## 2. Deterministic Planning & Cross-Skill Integration Discipline
- **Pre-Plan & Pre-ADR Verification:** During `/plan-safe`, `/architect`, `/bootstrap`, `/epic-sync`, and `/teach`, run read-only `iwish nav --map overview --json`, `iwish nav --map alerts --json`, and `iwish nav --map path --from-node <src> --to-node <dst> --json` to verify 4-layer seams, orphan tables, stubs, and `As-Is` vs `Planned To-Be` boundaries before locking plans.
- **Workbench Composition (`/viz-spec`):** Inside `architecture-phasing-simulator.html`, `/viz-spec` embeds **Archify (`diagram_engine` `?embed=1` + `postMessage` bridge)** for structured ERD (`View 5B`), protocol sequences (`View 5C`), and Live Runtime Topology + Little's Law stress overlay (`View 7`), while mounting **Floorplan (`IWishVizRuntime.SystemAtlasCanvas`)** for `View 8` interactive codebase floorplan drill-in and BFS 4-layer causal tracing alongside 7-domain narratives.

## 3. Domain Minimum Floor
1. **Strict Scope Grounding (`Zero Hardcoding`):** Every node, edge, port, endpoint `access` policy, and Little's Law capacity figure must trace to inspected project files/specs; mark unmeasured telemetry clearly in `degraded_inputs`.
2. **Minimum Floor Baseline:** Provide `>= 1` verified visual view matching the requested scope with `0` card overlaps, accessible Light/Dark themes, keyboard search/probe controls, and `0` third-party watermark strings.

## 4. References
- [Grounding Scopes & Visual Archetype Matrix](references/grounding-and-archetype-matrix.md)
- [Render Surfaces, Achromatic Calm & 2-Layer Sanitizer](references/render-surfaces-and-sanitizer.md)
