# Grounding Scopes & Visual Archetype Matrix

## 1. Five Universal Use-Case Archetypes (`Domain-Neutral`)

| Use Case Scope | Primary Grounding Inputs | Visual Archetype & Required Structures | Recommended Surface |
| :--- | :--- | :--- | :--- |
| **1. Whole-System Runtime & Capacity Phasing** | `ARCHITECTURE.md`, `tech-stack-phasing.yaml`, `infra-and-ports.yaml`, entrypoints | Runtime services grouped by Zone perimeter, phase switcher (`P0..P2`) toggling `ACTIVE` vs `DORMANT` nodes, Little's Law (`L = lambda * W`, `rho`), Hub `H1..H8` filter pills | Embed into `viz-spec` Layer 5 & 7 or `iwish viz atlas --mode runtime` |
| **2. Codebase or Blueprint Floorplan** | `architecture.json` + `plan.json`, or `FloorplanTopologyCompiler` AST/route scan | Multi-level drill-in (`Overview -> Subsystem -> Module -> Files & Routes`), `Screens` behind-stack, `Flows` stepper, `Start here` Tour, `Health` / Design Review, `Plain words` vs `Technical detail` | Embed into `viz-spec` Layer 8 or `iwish viz atlas --mode floorplan` |
| **3. Single-Feature End-to-End Trace** | Feature story spec, UI component, API SDK/route, service/queue handler, DB repository | Vertical or left-to-right slice (`UI -> Auth/Guard -> API -> Service -> Queue/Worker -> DB`) highlighting failure/retry edges, auth checks, and RLS context | Standalone HTML via `iwish viz atlas --mode spec` or `iwish viz diagram finalize sequence|workflow` |
| **4. Data Schema & Ownership Mapping** | Prisma/SQL migrations, `DATA_AND_API.md`, `data-spec.md`, Zod DTOs | Grouped entity cards with PK/FK/UK attributes, cardinality, `FORCE RLS` / tenant-key badges, and `OWNS/MUTATES/READS` annotations | `iwish viz diagram finalize erd` (2-layer sanitized) or feature spec JSON |
| **5. Protocol, Lifecycle, Latency & PR Diff** | Protocol handler, state machine transitions, OTel spans, git branch/commit diff | `sequence`, `lifecycle`, `waterfall`, `pr-diff`, `class`, `timeline`, or `explainer` grounded in exact line/symbol citations | `iwish viz diagram finalize <type>` or `iwish viz diagram explainer` |

## 2. Topology vs. Facet Separation Law
- **Topology Nodes (Physical / Logical Runtime & Code Units):** Services, web portals, API gateways, databases, caches, message brokers, sandboxes, isolated quarantine containers, modules, source files, and HTTP routes.
- **Facets & Overlays (Non-Compute Metadata):** Governance Hubs (`H1..H8`), Epic tags, `As-Is` / `Planned To-Be` / `Purge` statuses, `Plain words` vs `Technical detail` labels, and `ACT-1..ACT-6` narrative highlights. Facets filter and highlight Topology Nodes; they never appear as fake load-bearing servers.

## 3. Deterministic CLI Query Playbook (`iwish nav --map`)
Run these read-only commands whenever planning, reviewing, or debugging cross-layer impact:
- `iwish nav --map overview --json` — layer totals, domain edges, tour stops, and `"What was checked"` gaps.
- `iwish nav --map alerts --json` — inspect `DB_UNIMPLEMENTED_ENTITY`, `DB_ORPHAN_DEAD_TABLE`, `STUB_OR_HOLLOW_HANDLER`, `SPLIT_BRAIN_DUPLICATE`, and `BROKEN_UI_API_CALL`.
- `iwish nav --map find --query <term> --json` and `iwish nav --map show --query <node_id> --json` — inspect real symbol metadata and plain-language summaries.
- `iwish nav --map path --from-node <src> --to-node <dst> --json` — trace causal hops before modifying shared seams.
- `iwish nav --map screen-slice --query <screen> --json` — trace UI screen down through API, service, and DB tables.
