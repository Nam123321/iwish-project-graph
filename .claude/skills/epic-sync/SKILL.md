---
name: epic-sync
version: "2.9.0"
category: product-and-roadmap
aliases:
  - epic-plan
  - epic-readme-sync
  - evaluate-epic
  - make-story
  - plan-epic-roadmap
description: "Validates Epic scope, provide-consume DAG boundaries, and Data Domain ownership before locking USER_CONFIRMED Epic README contracts. Use when preparing sprint waves. For stories use spec-story; for roadmaps use sync-prd-roadmap."
outputs:
  - specs/epics/<vs>/<epic>/epic.md
  - .iwish/state/epics/<epic_id>/readiness-report.md
  - specs/roadmap/epic-dependency-dag.yaml
references:
  - references/two-phase-readme-and-dag-rubric.md
---

# Epic Scope Alignment & Sprint Wave Readiness (`epic-sync` / `epic-plan`)

## 1. Primary Goal & Two Explicit Operational Modes (`--mode scaffold | confirm`)
Validate an Epic's business outcome, cross-epic `provides`/`consumes` contracts, `fr_refs` coverage (`0` orphan FRs), and `OWNS/MUTATES/READS` boundaries against Macro Hubs; author **Build-Ready Granular** `epic.md` and `story.md` blueprints during Roadmap synthesis (`--mode scaffold`), then **Deepen-in-Place** (`DRAFT -> USER_CONFIRMED`, plus WCS/Structural Trigger Escape Hatch via `iwish roadmap split-story` / `split-epic`) and trigger `RoadmapSchedulerEngine` for conflict-free `Sprint 1..M` execution waves (`--mode confirm`).
- **`--mode scaffold` (Invoked after Hubs #2..#7 during `hub-and-workbench-synthesis` / `bootstrap` / `sync-prd-roadmap` via 2-Phase Fan-Out):** Authors `specs/epics/<vs>/<epic>/epic.md` (`readme_status: DRAFT`) and **build-ready granular** `specs/epics/<vs>/<epic>/<story>/story.md` (`1..2` Atomic FRs/story, `WCS <= 9` for tier 1–2 / `<= 7` for tier 3, `wcs_addends` populated, `fr_refs`, and EARS seeds). On brownfield repositories, infer canonical lowercase `status` / `task_status` via **`iwish roadmap infer-status`** CLI (zero custom scripts!), normalize legacy enums to `G-STORY-STATUS-ENUM`, and run **`iwish roadmap shadow-diff`** whenever legacy specs were snapshotted.
- **`--mode confirm` (Invoked by `build-epic` Stage E0 or manual `/epic-sync EPIC-XX`):** Runs **Deepen-in-Place** readiness: Meso `unknowns` scan + `iwish radar check` + shared-state conflict check + Story WCS & Structural Trigger re-audit against live code/Hubs. If deepening reveals an oversized Story or Epic violating WCS/Structural ceilings, pause via `Unified Inline Ask` and run **`iwish roadmap split-story`** / **`iwish roadmap split-epic`** (100% FR preservation + `superseded_by`/`split_from` lineage) before confirming `DRAFT -> USER_CONFIRMED` (`status: ready`) and scheduling `Sprint 1..M` lanes.

## 2. Domain Principles & Minimum Quality Floor

1. **Physical Filesystem SSOT Authority & Single-File `epic.md` Law:**
   - Physical `epic.md` / `story.md` YAML frontmatter is the authoritative Meso/Micro SSOT; `<!-- BEGIN AUTO-UPSERT:EPIC-README-STORIES -->` and `<!-- BEGIN AUTO-UPSERT:EPIC-DAG -->` are derived projections rebuilt via `iwish sync` (automatically aggregating every child Story's `readme.role_summary` into `epic.md`).
   - Keep `specs/epics/<vs>/<epic>/` free of `_process/` clutter; persist readiness reports to `.iwish/state/epics/<epic_id>/readiness-report.md`.
   - Enforce canonical lowercase statuses (`draft -> ready -> in_progress -> in_review -> completed | refactored | blocked | superseded`) alongside uppercase `readme.readme_status` (`DRAFT | USER_CONFIRMED | STALE`) for `G-README-CONFIRMED` and `G-README-FRESH`.

2. **Separate Before Serializing Shared State, Meso Unknowns & Radar Readiness:**
   - Cross-check `specs/roadmap/epic-dependency-dag.yaml` against `specs/ARCHITECTURE.md`, `specs/DATA_AND_API.md`, and `specs/DESIGN.md` to catch missing upstream contracts or circular DAG edges before Story decomposition.
   - Audit shared-state contention **across DB tables, shared config files, lockfiles, Cargo/monorepo workspace crates, and shared router files** using **`iwish nav --map overview --json`** + **`iwish nav --map alerts --json`** (`system-atlas`) before scheduling parallel Sprint lanes — separate ownership cleanly instead of serializing avoidable collisions.
   - Invoke `unknowns` (Meso tier) in `--mode confirm` and run `iwish radar check --anchors <epic_anchors>` (`< 50ms`) to surface active `ACT_NOW`/CRITICAL CVEs, breaking watchlocks, and `CHALLENGE_ASSUMPTIONS` strategic proposals (`G-RADAR-READY`).

3. **2-Phase User Confirmation (`DRAFT -> USER_CONFIRMED`) & Plane B Sprint Scheduling:**
   - Draft/update `epic.md` (`>= 1` `[@vs:VS-*]`, `>= 1` `[@persona:*]`, `>= 3` Epic Acceptance Criteria, and `owns_anchors / mutates_anchors / consumes_anchors`), then confirm via `Unified Inline Ask` (`roadmap.confirm_epic_readme`, `(Recommended)` first, `"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt"` / `"Pause so I can read the detailed file first"`, and Manual Input).
   - Once `USER_CONFIRMED` (`status: ready`), invoke Plane B's `RoadmapSchedulerEngine` with **Standalone-First Parity** across Dual-Surface PA4+ (`Interactive MCP`: `iwish_sync_ssot` + `iwish_verify`; `Headless CLI`: `iwish sync` + `iwish gate`) to schedule `Sprint 1..M` lanes from `target_files` and DB write-set disjointness (`0` manual LLM graph sorting).
   - **Deterministic Workbench Re-Hydration After Epic/Story Refactors:** Running `iwish sync` automatically detects stale `architecture-phasing-simulator.html` / `design-system-and-portals.html` workbenches (`VIZ_STALE` when epics or stories change) and re-hydrates their SSOT bundles; run `iwish viz all` explicitly whenever splitting epics/stories or mutating `specs/roadmap/` to keep derived visuals aligned (`0` manual HTML rewrites unless shells/portals changed).

## 3. Point-of-Need References
- [Two-Phase Epic README, Story Sync & Dependency DAG Rubric](references/two-phase-readme-and-dag-rubric.md)
