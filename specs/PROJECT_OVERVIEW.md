---
id: "spoke:project-overview"
title: "iwish-project-graph — Executive Project Overview & Living Architecture Narrative"
type: "spoke"
hub: "ARCHITECTURE.md"
status: "ACTIVE"
defines_anchors:
  - "[@spoke:project-overview]"
summary: "Executive README-grade cross-hub narrative covering positioning, personas & feature architecture, system topology & SDLC lifecycle, and data/security/ADR decisions"
applies_when: "Onboarding to the project, compiling cross-hub visual workbenches (viz-spec), or reviewing end-to-end product, architecture, data, and security alignment"
tags: ["overview", "positioning", "architecture", "lifecycle", "security", "adr"]
links_to:
  - "[@hub:PRODUCT]"
  - "[@hub:ARCHITECTURE]"
  - "[@hub:DESIGN]"
  - "[@hub:DATA_AND_API]"
  - "[@hub:SECURITY_AND_OPS]"
  - "[@hub:ROADMAP]"
---
<!-- TEMPLATE_BASE_DIR: specs/ -->
# 🧭 PROJECT_OVERVIEW.md — Executive Project Overview (`iwish-project-graph`, `[@spoke:project-overview]`)

> **Mission:** Standalone-first headless Rust polyglot code graph, multi-worktree Base+Delta overlay, and federated cross-harness knowledge vault MCP/CLI plugin.
> **Updated:** `2026-12-12` | **Companion Workbenches:** [architecture-phasing-simulator.html](architecture/visuals/architecture-phasing-simulator.html) | [design-system-and-portals.html](design/visuals/design-system-and-portals.html)

<!-- BEGIN IWISH-SECTION:positioning-and-value -->
## 1. Strategic Positioning & Core Value Proposition
Executive positioning and core value proposition for `iwish-project-graph` (greenfield mode; mission: Standalone-first headless Rust polyglot code graph, multi-worktree Base+Delta overlay, and federated cross-harness knowledge vault MCP/CLI plugin.). Grounded in `specs/PRODUCT.md` and `specs/product/strategy-and-discovery.md`.
<!-- END IWISH-SECTION:positioning-and-value -->

<!-- BEGIN IWISH-SECTION:feature-architecture-and-personas -->
## 2. Target Personas, Active Portals & Feature Architecture
Active portals: `cli` (`AppShell`), `mcp` (`AppShell`). Target personas in `specs/product/personas.yaml`, functional requirements in `specs/product/prd-and-functional-reqs.md`, and feature hierarchy in `specs/product/feature-hierarchy-dag.md`.
<!-- END IWISH-SECTION:feature-architecture-and-personas -->

<!-- BEGIN IWISH-SECTION:system-topology-and-lifecycle -->
## 3. System Topology, Capacity Phasing & Delivery Lifecycle
Primary stack: `Rust 1.82+, SQLite WAL + FTS5, Tree-sitter, MCP 2026 (STDIO)` (`cargo`), colocation `backend=crates`, `frontend=src/features`. Phasing thresholds in `specs/architecture/tech-stack-phasing.yaml` and delivery waves in `specs/ROADMAP.md`.
<!-- END IWISH-SECTION:system-topology-and-lifecycle -->

<!-- BEGIN IWISH-SECTION:data-security-and-adr-decisions -->
## 4. Data Governance, Zero-Trust Security & Architectural Decisions
Data ownership and schema contracts in `specs/DATA_AND_API.md` (`specs/data/entities-and-ddr.md`, `specs/data/api-contracts.md`), access/security invariants in `specs/SECURITY_AND_OPS.md`, and architectural decisions in `specs/architecture/adr/`.
<!-- END IWISH-SECTION:data-security-and-adr-decisions -->
