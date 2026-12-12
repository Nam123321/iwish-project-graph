---
id: "HUB-ROADMAP"
type: "core-hub"
status: "ACTIVE"
summary: "6-Epic Phased Delivery DAG (`3` Waves) Covering `12/12` Atomic FRs (`0` Orphans)"
applies_when: "Planning Epics/Stories ([@epic:*]), checking Wave execution order, or starting Wave 1"
tags: ["roadmap", "epics", "dag", "waves", "delivery"]
total_epics: 6
total_stories: 18
---
# ROADMAP.md — Phased Delivery & Epic Dependency DAG

> **Index Shard:** `specs/_index/roadmap.yaml` | **Updated:** `2026-12-08`
> **FR Coverage:** `12/12` FRs (`[@fr:FR-01]`..`[@fr:FR-12]`) mapped with `0` orphan FRs.

---

## 1. Value Streams & Causal Epic DAG (`[@epic:*]`)

| Epic ID | Title & Scope | FR Coverage | Crates Touched | Depends On | Wave | Status |
| :--- | :--- | :--- | :--- | :---: | :---: | :---: |
| `[@epic:E01]` | **Core Foundation, Store & Zstd `lsp_surface` Engine** | `FR-01`, `FR-04`, `FR-05` | `pg-core`, `pg-store` | `Stage 2 Hubs` | **Wave 1** | `COMPLETED` |
| `[@epic:E02]` | **Polyglot Tiered AST Extractors & Two-Pass Graph Resolver** | `FR-02`, `FR-03` | `pg-extract` | `E01` | **Wave 2** | `COMPLETED` |
| `[@epic:E03]` | **Multi-Worktree `Base + Git-Delta Overlay` & Accurate Diff Engine** | `FR-06`, `FR-11` | `pg-worktree` | `E01` | **Wave 2** | `COMPLETED` |
| `[@epic:E04]` | **Dual-Layer Federated Vault (`Files + FTS5 + VaultLinks`)** | `FR-07` | `pg-vault` | `E01` | **Wave 2** | `COMPLETED` |
| `[@epic:E05]` | **2026 Headless STDIO MCP Server, PEP, CLI & IR Export** | `FR-08`, `FR-09`, `FR-10` | `pg-mcp`, `pg-cli` | `E02`, `E03`, `E04` | **Wave 3** | `COMPLETED` |
| `[@epic:E06]` | **Optional Lazy `mmap` Semantic Vectors (`P1`), Dual-Corpus Benchmarks & Release** | `FR-12` | `pg-extract`, `pg-cli`, `.github/`, `dist/` | `E05` | **Wave 3** | `COMPLETED` |
