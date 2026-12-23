---
id: "HUB-ROADMAP"
type: "core-hub"
status: "ACTIVE"
summary: "12-Epic Phased Delivery DAG (`8` Waves) Covering `24/24` Atomic FRs (`0` Orphans)"
applies_when: "Planning Epics/Stories ([@epic:*]), checking Wave execution order, or starting Wave 1"
tags: ["roadmap", "epics", "dag", "waves", "delivery"]
total_epics: 12
total_stories: 38
---
# ROADMAP.md — Phased Delivery & Epic Dependency DAG

> **Index Shard:** `specs/_index/roadmap.yaml` | **Updated:** `2026-12-22`
> **FR Coverage:** `24/24` FRs (`[@fr:FR-01]`..`[@fr:FR-24]`) mapped with `0` orphan FRs.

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
| `[@epic:E12]` | **Graph-Grounded Coordination: Symbol TTL Leases, Typed Event Feed, `SEP-3415` `events/poll` & CLI `vault events`/`watch`** | `FR-22`, `FR-23`, `FR-24` | `pg-vault`, `pg-mcp`, `pg-cli` | `E11` | **Wave 8** | `COMPLETED` |

<!-- BEGIN AUTO-UPSERT:EPIC-DAG -->
| Epic ID | Value Stream | Status | Wave / Track | Provides | Consumes / Depends On |
| :--- | :---: | :---: | :---: | :--- | :--- |
| `[@epic:E01]` Core Foundation, Store & Zstd lsp_surface Engine | `VS-01` | `completed` | `Baseline` | — | — |
| `[@epic:E02]` Polyglot Tiered AST Extractors & Two-Pass Graph Resolver | `VS-01` | `completed` | `Baseline` | — | `[@epic:E01]` |
| `[@epic:E03]` Multi-Worktree Base + Git-Delta Overlay & Diff Engine | `VS-01` | `completed` | `Baseline` | — | `[@epic:E01]` |
| `[@epic:E04]` Dual-Layer Federated Vault (Files + FTS5 + VaultLinks) | `VS-01` | `completed` | `Baseline` | — | `[@epic:E01]` |
| `[@epic:E05]` 2026 Headless STDIO MCP Server, PEP, CLI & IR Export | `VS-01` | `completed` | `Baseline` | — | `[@epic:E02]`, `[@epic:E03]`, `[@epic:E04]` |
| `[@epic:E06]` Optional Lazy Semantic Vectors, Benchmarks & Release | `VS-01` | `completed` | `Baseline` | — | `[@epic:E05]` |
| `[@epic:E07]` Leiden Community Detection, God Nodes & EXTRACTED | INFERRED Confidence | `VS-01` | `completed` | `Baseline` | — | `[@epic:E06]` |
| `[@epic:E08]` 6 Vault Patterns & 4-Layer Cross-App Artifact Bridge (pg_context / pg_checkpoint) | `VS-01` | `completed` | `Baseline` | — | `[@epic:E06]` |
| `[@epic:E09]` 3-Tab Standalone Offline HTML Export & graph-vault-ui Skill | `VS-01` | `completed` | `Baseline` | — | `[@epic:E07]`, `[@epic:E08]` |
| `[@epic:E10]` Read-Equivalent Verbatim Evidence, locate, Corpus census, Segment FTS5 & Plugin Parity | `VS-01` | `completed` | `Baseline` | — | `[@epic:E09]` |
| `[@epic:E11]` Portable Vault MVP: Hardened Redactor, Tier-0 Routing Index, vault pack/read & Tab Vault Picker | `VS-01` | `completed` | `Baseline` | — | `[@epic:E10]` |
| `[@epic:E12]` Graph-Grounded Coordination: Symbol TTL Leases, Typed Event Feed, SEP-3415 events/poll & CLI vault events/watch | `VS-01` | `completed` | `Baseline` | — | `[@epic:E11]` |
<!-- END AUTO-UPSERT:EPIC-DAG -->

## 2.5. Portfolio Wave x Track Schedule (`RoadmapSchedulerEngine`)
<!-- BEGIN AUTO-UPSERT:ROADMAP-SCHEDULE -->
### 2.2. Immediate Action Queue (`READY NOW` vs. `BLOCKED BY`)
| Epic | Readiness | Blocking Dependencies | Horizon | Completed Baseline |
| :--- | :---: | :--- | :---: | :--- |
| `[@epic:E01]` Core Foundation, Store & Zstd lsp_surface Engine | `completed` | — | `1` | Baseline Sealed |
| `[@epic:E02]` Polyglot Tiered AST Extractors & Two-Pass Graph Resolver | `completed` | — | `2` | Baseline Sealed |
| `[@epic:E03]` Multi-Worktree Base + Git-Delta Overlay & Diff Engine | `completed` | — | `2` | Baseline Sealed |
| `[@epic:E04]` Dual-Layer Federated Vault (Files + FTS5 + VaultLinks) | `completed` | — | `2` | Baseline Sealed |
| `[@epic:E05]` 2026 Headless STDIO MCP Server, PEP, CLI & IR Export | `completed` | — | `3` | Baseline Sealed |
| `[@epic:E06]` Optional Lazy Semantic Vectors, Benchmarks & Release | `completed` | — | `3` | Baseline Sealed |
| `[@epic:E07]` Leiden Community Detection, God Nodes & EXTRACTED | INFERRED Confidence | `completed` | — | `4` | Baseline Sealed |
| `[@epic:E08]` 6 Vault Patterns & 4-Layer Cross-App Artifact Bridge (pg_context / pg_checkpoint) | `completed` | — | `4` | Baseline Sealed |
| `[@epic:E09]` 3-Tab Standalone Offline HTML Export & graph-vault-ui Skill | `completed` | — | `5` | Baseline Sealed |
| `[@epic:E10]` Read-Equivalent Verbatim Evidence, locate, Corpus census, Segment FTS5 & Plugin Parity | `completed` | — | `6` | Baseline Sealed |
| `[@epic:E11]` Portable Vault MVP: Hardened Redactor, Tier-0 Routing Index, vault pack/read & Tab Vault Picker | `completed` | — | `7` | Baseline Sealed |
| `[@epic:E12]` Graph-Grounded Coordination: Symbol TTL Leases, Typed Event Feed, SEP-3415 events/poll & CLI vault events/watch | `completed` | — | `8` | Baseline Sealed |

### 2.4. Cross-Epic Topological Dependency Graph
```mermaid
flowchart LR
    E01["E01: Core Foundation, Store & Zstd lsp_surface Engine (completed)"]
    E02["E02: Polyglot Tiered AST Extractors & Two-Pass Graph Resolver (completed)"]
    E03["E03: Multi-Worktree Base + Git-Delta Overlay & Diff Engine (completed)"]
    E04["E04: Dual-Layer Federated Vault (Files + FTS5 + VaultLinks) (completed)"]
    E05["E05: 2026 Headless STDIO MCP Server, PEP, CLI & IR Export (completed)"]
    E06["E06: Optional Lazy Semantic Vectors, Benchmarks & Release (completed)"]
    E07["E07: Leiden Community Detection, God Nodes & EXTRACTED | INFERRED Confidence (completed)"]
    E08["E08: 6 Vault Patterns & 4-Layer Cross-App Artifact Bridge (pg_context / pg_checkpoint) (completed)"]
    E09["E09: 3-Tab Standalone Offline HTML Export & graph-vault-ui Skill (completed)"]
    E10["E10: Read-Equivalent Verbatim Evidence, locate, Corpus census, Segment FTS5 & Plugin Parity (completed)"]
    E11["E11: Portable Vault MVP: Hardened Redactor, Tier-0 Routing Index, vault pack/read & Tab Vault Picker (completed)"]
    E12["E12: Graph-Grounded Coordination: Symbol TTL Leases, Typed Event Feed, SEP-3415 events/poll & CLI vault events/watch (completed)"]
```
<!-- END AUTO-UPSERT:ROADMAP-SCHEDULE -->
