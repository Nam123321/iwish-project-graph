---
id: "spoke:feature-hierarchy-dag"
type: "spoke"
hub: "PRODUCT.md"
status: "ACTIVE"
summary: "Multi-Portal Feature Hierarchy, Leaf-to-FR Traceability & Bidirectional Story Navigation Map"
applies_when: "Adding routes, auditing 100% active-portal & leaf [@fr:*] parity, or mounting Story screens into the Design Workbench"
tags: ["navigation", "hierarchy", "portals", "routes", "fr-parity"]
links_to:
  - "[@hub:PRODUCT]"
  - "[@hub:DESIGN]"
  - "[@spoke:prd-and-functional-reqs]"
---
# 🌳 Multi-Portal Feature Hierarchy & Navigation DAG (`[@spoke:feature-hierarchy-dag]`)

> **Bidirectional Portal & FR Parity Invariants:**
> 1. Every portal declared in `iwish.config.yaml` (`project.portals`) MUST appear as a top-level Portal root below.
> 2. Every leaf route/feature node under `Portal -> Module -> Feature -> Leaf` MUST cite `>= 1` concrete `[@fr:*]` anchor from `specs/product/prd-and-functional-reqs.md` (zero orphan routes).
> 3. Synchronized automatically with Story `ui-spec.md` (`navigation_entry`) and rendered in `specs/design/visuals/design-system-and-portals.html`.

## 1. Portal -> Module -> Feature -> Story Navigation Tree
<!-- BEGIN AUTO-UPSERT:NAVIGATION-TREE -->
- **Portals:** `cli` (`AppShell`), `mcp` (`AppShell`)
  - **Primary Route:** `/overview` (`[@fr:FR-01]`)
<!-- END AUTO-UPSERT:NAVIGATION-TREE -->
