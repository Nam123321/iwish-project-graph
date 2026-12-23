# iwish-project-graph

> **Mission:** Standalone-first headless Rust polyglot code graph, multi-worktree Base+Delta overlay, and federated cross-harness knowledge vault MCP/CLI plugin.

<!-- BEGIN IWISH-DASHBOARD (Auto-rendered from `iwish.config.yaml` & `specs/index.yaml` via `iwish sync`) -->
## 🧭 I-Wish 2.0 Live Architecture & SSOT Dashboard

- **Mode:** `greenfield` | **Tech Stack:** Rust 1.82+, SQLite WAL + FTS5, Tree-sitter, MCP 2026 (STDIO) | **Portals:** `cli` (Self-Contained CLI (`project-graph index|query|trace|impact|vault|compare|export|mcp`)), `mcp` (2026 Headless MCP Server (`STDIO` Only Default))
- **Context Discovery Index:** [specs/index.yaml](specs/index.yaml) (`100` specs, `153` semantic anchors)
- **Interactive Workbenches:**
  - 🖥️ `specs/architecture/visuals/architecture-phasing-simulator.html` (`NOT_GENERATED`)
  - 🎨 `specs/design/visuals/design-system-and-portals.html` (`NOT_GENERATED`)

| Hub | Specification | Status | Colocated Spokes |
| :--- | :--- | :---: | :--- |
| **Hub #1** | [PRODUCT.md](specs/PRODUCT.md) | 🟢 `ACTIVE` | `specs/product/{strategy-and-discovery.md,personas.yaml,prd-and-functional-reqs.md,user-journeys.md,feature-hierarchy-dag.md}` |
| **Hub #2** | [ARCHITECTURE.md](specs/ARCHITECTURE.md) | 🟢 `ACTIVE` | `specs/architecture/{tech-stack-phasing.yaml,colocation-profile.yaml,adr/ADR-*.md}` |
| **Hub #3** | [DESIGN.md](specs/DESIGN.md) | 🟢 `ACTIVE` | `specs/design/{tokens-and-brand.md,host-shell-contract.md,layout-and-responsive.md,layout-contract.yaml,ux-patterns-registry.md,iconography-and-a11y.md}` |
| **Hub #4** | [DATA_AND_API.md](specs/DATA_AND_API.md) | 🟢 `ACTIVE` | `specs/data/{domain-ontology.yaml,entities-and-ddr.md,api-contracts.md,events-and-queues.md}` |
| **Hub #5** | [AI_AND_AGENTS.md](specs/AI_AND_AGENTS.md) | 🟢 `ACTIVE` | `specs/ai/{model-routing-policy.yaml,prompt-templates-registry.md,rag-and-graph-topology.md}` |
| **Hub #6** | [SECURITY_AND_OPS.md](specs/SECURITY_AND_OPS.md) | 🟢 `ACTIVE` | `specs/ops/{access-control-policy.yaml,infra-and-ports.yaml,privacy-and-audit-trace.md,dependency-and-license-policy.yaml}` |
| **Hub #7** | [QUALITY_AND_RELEASE.md](specs/QUALITY_AND_RELEASE.md) | 🟢 `ACTIVE` | `specs/quality/{test-strategy.md,quality-gates.yaml,release-and-rollback.md,qa-scenarios-index.yaml}` |
| **Hub #8** | [ROADMAP.md](specs/ROADMAP.md) | 🟢 `ACTIVE` | `specs/roadmap/epic-dependency-dag.yaml`, `specs/epics/` |
<!-- END IWISH-DASHBOARD -->

## Quick Commands

```bash
# Synchronize Bidirectional SSOT & Rebuild Context Index (specs/index.yaml)
iwish sync

# Run Platform-Neutral Quality & Purity Gates
iwish gate --target .

# Recompile Interactive Visual Workbenches
iwish viz arch
iwish viz design
```
