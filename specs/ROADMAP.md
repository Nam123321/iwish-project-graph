---
id: "HUB-ROADMAP"
type: "core-hub"
status: "ACTIVE"
summary: "11-Epic Phased Delivery DAG (`7` Waves) Covering `21/21` Atomic FRs (`0` Orphans)"
applies_when: "Planning Epics/Stories ([@epic:*]), checking Wave execution order, or starting Wave 1"
tags: ["roadmap", "epics", "dag", "waves", "delivery"]
total_epics: 11
total_stories: 34
---
# ROADMAP.md — Phased Delivery & Epic Dependency DAG

> **Index Shard:** `specs/_index/roadmap.yaml` | **Updated:** `2026-12-22`
> **FR Coverage:** `21/21` FRs (`[@fr:FR-01]`..`[@fr:FR-21]`) mapped with `0` orphan FRs.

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
| `[@epic:E07]` | **Leiden Community Detection, God Nodes & `EXTRACTED \| INFERRED` Edge Confidence** | `FR-13` | `pg-store`, `pg-extract`, `pg-worktree`, `pg-mcp`, `pg-cli` | `E06` | **Wave 4** | `COMPLETED` |
| `[@epic:E08]` | **6 Vault Patterns & 4-Layer Cross-App Artifact Bridge (`pg_context`, `pg_checkpoint`, `STALE_BY_CODE_CHANGE`)** | `FR-14` | `pg-vault`, `pg-mcp`, `pg-cli` | `E06` | **Wave 4** | `COMPLETED` |
| `[@epic:E09]` | **3-Tab Standalone Offline HTML Export & `graph-vault-ui` Skill** | `FR-15` | `pg-cli`, `skills/graph-vault-ui` | `E07`, `E08` | **Wave 5** | `COMPLETED` |
| `[@epic:E10]` | **Read-Equivalent Verbatim Evidence, `locate`, Corpus `census`, Segment FTS5 & Plugin Parity** | `FR-16`, `FR-17`, `FR-18` | `pg-core`, `pg-store`, `pg-extract`, `pg-worktree`, `pg-mcp`, `pg-cli` | `E09` | **Wave 6** | `COMPLETED` |
| `[@epic:E11]` | **Portable Vault MVP: Hardened Redactor, `SessionCapsule` Freshness, Tier-0 `vault-index.yaml`, `vault pack/read` & Tab Vault Picker** | `FR-19`, `FR-20`, `FR-21` | `pg-core`, `pg-vault`, `pg-mcp`, `pg-cli` | `E10` | **Wave 7** | `COMPLETED` |
