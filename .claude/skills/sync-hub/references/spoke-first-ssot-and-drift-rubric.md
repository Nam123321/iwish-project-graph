# Reference: Spoke-First SSOT, Keyed Upsert, Same-PR 4-Axis Fast Reconcile & Drift Rubric

## 1. Pattern 5.1 Spoke-First Architecture & Authority Boundaries
Under I-Wish 2.0 Pattern 5.1, `sync-hub` enforces strict separation between **Authoritative Domain Spokes**, **Derived Visual Workbenches**, and **Derived Executive Projections**:

| Layer | Canonical Paths | Authority Role (`defines` vs `projects`) | Projection / Lock Mechanism |
| :--- | :--- | :--- | :--- |
| **Domain Spoke Leaves** | `specs/{product,architecture,design,brand,data,ai,ops,quality,roadmap}/*` | **Canonical Anchor Owners (`defines_anchors`):** `[@fr:*]`, `[@adr:*]`, `[@pattern:*]`, `[@entity:*]`, `[@api:*]`, `[@spoke:*]`. | Source of truth for semantic content; edited by domain skills (`brand-asset-intake`, `architect`, `data-contract`, `design-portal-workbench`, `simulate-user`). |
| **Interactive Visual Workbenches** | `specs/architecture/visuals/architecture-phasing-simulator.html`, `specs/design/visuals/design-system-and-portals.html` | **Derived Visual Artifacts (`NOT SSOT`):** Bespoke HTML/SVG workbenches authored by `viz-spec` and `preview-fe`. | Synced from SSOT bundles (`iwish-ssot-bundle.js`) and `PROJECT_OVERVIEW.md` / `DESIGN.md`; external Design MCP bindings delegate to `design-portal-workbench`. |
| **8 Root Hubs + `PROJECT_OVERVIEW.md`** | `specs/PRODUCT.md`, `ARCHITECTURE.md`, `DESIGN.md`, `DATA_AND_API.md`, `AI_AND_AGENTS.md`, `SECURITY_AND_OPS.md`, `QUALITY_AND_RELEASE.md`, `ROADMAP.md`, `PROJECT_OVERVIEW.md` | **Executive Projections (`references_anchors`):** Summarize domain spokes & Story/Code updates without duplicating full spoke prose. | Idempotent keyed blocks `<!-- BEGIN AUTO-UPSERT:<BLOCK> -->`, `<!-- BEGIN SPOKE-PROJECTION -->`, & `<!-- BEGIN IWISH-SECTION:<id> -->`, lock-guarded via `.iwish/state/hub-sync.lock`. |
| **2-Tier Context Index & Sync Lock** | `specs/index.yaml`, `specs/_index/*.yaml`, `.iwish/state/sync-lock.json` | **Derived Discovery & Merge Baseline:** UTF-8 byte offsets, `apply_to_globs`, and SHA-256 3-way merge baselines. | Rebuilt deterministically at transaction boundaries; never hand-patched. |

## 2. Same-PR 4-Axis Fast Reconcile (`< 2s` Fast-Path) vs. Full 7-Node Synthesis
When `anchor_deprecation_count == 0`, no `1-Way Door` `[@adr:*]` changed, and no 3-way Hub prose conflict exists, skip the full 7-node multi-wave ceremony and execute the **`Same-PR 4-Axis Fast Reconcile` (`< 2s`)**:
1. **Axis 1 — `Schema/Entity`:** Reconcile ORM/SQL models (`Prisma`, `SQLAlchemy`, `Drizzle`, `Go/Rust` structs) `<->` `specs/data/entities-and-ddr.md` & `specs/DATA_AND_API.md` (`OWNS / MUTATES / READS`).
2. **Axis 2 — `API/IPC`:** Reconcile REST/GraphQL/tRPC/gRPC/CLI/IPC contracts `<->` `specs/data/api-contracts.md` & Client SDK bindings.
3. **Axis 3 — `Route/Status`:** Reconcile portal routes, Story/Epic lifecycle statuses, and `specs/PROJECT_OVERVIEW.md` section chapters `<->` `specs/PRODUCT.md` & `specs/ROADMAP.md`.
4. **Axis 4 — `FE Design / Tokens / UX Pattern <-> preview-fe`:** Reconcile W3C DTCG `tokens.json`, `ux-patterns-registry.md`, and `specs/design/mounted-stories.json` (`src_merkle_sha256`) `<->` `specs/DESIGN.md` & `preview-fe`.

## 3. Idempotent Keyed Upsert & Tombstone `DEPRECATED` (`[EDGE-CASE-P2]`)
1. **Preserve Human Prose Outside Markers:** When syncing Root Hubs or Spokes, ONLY mutate rows inside managed markers (`<!-- BEGIN AUTO-UPSERT:* -->`, `<!-- BEGIN SPOKE-PROJECTION -->`, `<!-- BEGIN IWISH-SECTION:* -->`). Manual architectural rationale and narrative prose outside markers MUST remain untouched.
2. **Keyed Upsert & Tombstone Policy (`[EDGE-CASE-P2]`):**
   - Upsert rows deterministically by primary anchor key (`[@fr:*]`, `[@adr:*]`, `[@entity:*]`, `[@api:*]`, `[@pattern:*]`, `[@epic:*]`, `[@story:*]`).
   - If a previously managed anchor/row disappears from incoming Story Specs or `--from-code` extraction, NEVER silently delete history on first pass — mark its status column **`DEPRECATED`** (tombstone) and surface the count.
3. **Mandatory Non-Bypassable Gate (`hub_sync.on_destructive_anchor_deprecation` & `hub_sync.on_hub_conflict`):**
   - Whenever `anchor_deprecation_count > 0` or 3-way Hub merge hits divergent human edits, pause at `hub_architecture_gate` for explicit human confirmation rather than silently auto-resolving.

## 4. Two-Axis Drift Detection & Native-First Parallel Wave Dispatch
- **Axis 1 (`Macro Hubs <-> Epic <-> Story`):** Evaluate blast-radius cross-references before renaming/moving anchors; update physical file path, H1/frontmatter ID, downstream Story links, and `ROADMAP.md` + `epic-dependency-dag.yaml` atomically; verify TDR/ADR coherence whenever `specs/ARCHITECTURE.md` changes.
- **Axis 2 (`Code <-> Spec --from-code`):** Verify single-owner DDR (`OWNS`) without conflicting `MUTATES`, reconcile code schemas/routes against `specs/data/*`, confirm `[@pattern:*]` & Host Shell alignment before refreshing `preview-fe` / `viz-spec`, and verify `.iwish/state/sync-lock.json` + `specs/index.yaml` freshness.
- **Native-First Parallel Waves:** Inside `.iwish/flows/hub-and-workbench-synthesis.yaml`, parallel waves (`domain_spokes_enrichment` and `visual_workbench_compilation`) run `parallel_authors_with_verifier` in `isolated_workspace` via native harness superpowers first, grading spoke leaves and Root Hubs under `rubric_pack: spec_prose` (`rubric_scope: leaf_and_outcome`).
