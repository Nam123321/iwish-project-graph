# Reference: Two-Phase Epic README, Single-File Story Authoring, Canonical Status Enum & Dependency DAG Rubric (`epic-sync`)

## 1. Physical Filesystem SSOT Authority & Single-File `epic.md` Purity (Rule 2)
Compiled tracking tables and indexes are **derived projections**, never independent sources of truth:
- **Derived Projections (Auto-Generated Only):**
  - `<!-- BEGIN AUTO-UPSERT:EPIC-README-STORIES --> ... <!-- END AUTO-UPSERT:EPIC-README-STORIES -->` inside `specs/epics/<vs>/<epic>/epic.md`
  - `<!-- BEGIN AUTO-UPSERT:EPIC-DAG --> ... <!-- END AUTO-UPSERT:EPIC-DAG -->` inside `specs/ROADMAP.md`
  - `specs/index.yaml` and `specs/_index/roadmap.yaml`
- **Canonical Sources of Truth (Edit These):**
  - Physical folder layout under `specs/epics/<vs>/<epic>/<story>/`
  - YAML frontmatter and Sections 0–4 of `epic.md` and `story.md`
  - `specs/roadmap/epic-dependency-dag.yaml` (`[@spoke:epic-dependency-dag]`)
- **Single-File `epic.md` Law (`G-ARTIFACT-PLACEMENT`):** Keep a single `epic.md` per Epic inside `specs/epics/<vs>/<epic>/`. Write Epic Readiness Reports and Retrospectives to `.iwish/state/epics/<epic_id>/{readiness-report,retrospective}.md` — never create `_process/`, `.sig`, `.json`, or video files inside `specs/epics/`.
- **Hard Rule:** NEVER hand-patch compiled tables or `specs/index.yaml` via ad-hoc text replacement. Fix source `story.md` / `epic.md` frontmatter and run `iwish_sync_ssot` (or `iwish sync`) to rebuild all projections deterministically.

---

## 2. Canonical Lowercase Lifecycle Status State Machine (`G-STORY-STATUS-ENUM`)
- **Story `status` Enum (`10` lowercase `snake_case` states):**
  `draft -> ready -> in_progress -> in_review -> pending_qa -> qa_rejected | completed -> refactored | blocked | superseded`
- **Epic `status` Enum (`8` lowercase `snake_case` states):**
  `draft -> ready -> in_progress -> in_review -> completed | refactored | blocked | superseded`
- **Root Macro Hubs (`specs/*.md`):** Retain `UNINITIALIZED | DRAFT | ACTIVE | SUPERSEDED`; compacted Story micro-specs transition to `PROMOTED_TO_HUB` (`spec_lifecycle: promoted_to_hub`).
- **`readme.readme_status` Enum:** Retains uppercase `DRAFT | USER_CONFIRMED | STALE` for 100% compatibility with `G-README-CONFIRMED`.
- **Completion Status Token:** Any completed Epic, Story, Task, or Dependency status MUST use lowercase `completed` (never `done`, `DONE`, or `WIP`).

---

## 3. Deterministic Epic Baseline Unknowns Scan, `G-RADAR-READY` & Sprint Scheduling
Before decomposing an Epic into child Story slices (`story.md`), execute:
1. **Cross-Epic Provide/Consume Blocker Scan:** Verify every entry in `consumes` resolves to an existing `[@epic:*]`, `[@fr:*]`, `[@entity:*]`, or `[@api:*]` anchor with zero cycles in `specs/roadmap/epic-dependency-dag.yaml`.
2. **Architectural, PBAC & Data Gap Extraction:** Cross-check `specs/ARCHITECTURE.md` (`[@adr:*]`), `specs/DATA_AND_API.md` (`OWNS / MUTATES / READS`), `specs/DESIGN.md` (`[@pattern:*]`), and `specs/SECURITY_AND_OPS.md` (RBAC/PBAC tenant scopes) before Story slicing begins.
3. **`G-RADAR-READY` Pre-Check (`<50ms`):** Run `iwish radar check --anchors <epic_anchors>` to surface active security CVEs or upstream breaking watchlocks impacting the Epic's stack.
4. **WCS & Structural Trigger Escape-Hatch Split Gate (`WCS > 9` tier 1–2 | `WCS > 7` tier 3 | `external_integrations >= 2` | `portals_touched >= 2` | `fr_count >= 3`):** Re-audit build-ready Stories during Deepen-in-Place; flag any violation for user-approved split (`planning.approve_story_split`) via `Unified Inline Ask` and execute `iwish roadmap split-story` or `iwish roadmap split-epic` (enforcing `100%` FR preservation and `superseded_by`/`split_from` lineage).
5. **Intra-Epic Sprint Lanes (`epic.md §1.5` via `--schedule`):** Populate `Sprint 1..M` Parallel/Sequential Lanes from Story `provides`/`consumes`, `target_files` disjointness ($T_i \cap T_j = \emptyset$), and DB write-set disjointness into `epic.md §1.5` and `.iwish/state/roadmap-lock.json`.

---

## 4. `single_file_story` Default vs. `conditional_delta_spokes` Thresholds (Rule 3)
| Dimension | `micro_spec_mode: single_file_story` (Default `~65%` Stories) | `micro_spec_mode: conditional_delta_spokes` (Complex `~35%` Stories) |
| :--- | :--- | :--- |
| **Data & API Scope** | Reuses existing entities via `REUSE_PTR` or mutates `<= 3` columns on `1` existing table and `<= 2` endpoints on an existing router -> inline in `story.md §3.1` | `NEW_AGGREGATE`, `CHILD_ENTITY`, mutates `>= 2` tables or `> 3` columns, adds Outbox/DLQ topic, or requires Expand-Contract migration -> Delta-Only `<story_dir>/data-spec.md` |
| **UI & Portal Scope** | Non-UI (`portal_id: "none"`) OR mounts inside existing route with `100% REUSE` `[@pattern:*]` & `Design Necessity Score <= 3` -> inline in `story.md §3.2` + `simulate-user --quick` | Adds net-new route, `UPSERT (NEW_FILE)` `[@pattern:*]`, or `Design Necessity Score >= 4` -> Delta-Only `<story_dir>/ui-spec.md` |
| **Execution Plan Scope** | `complexity_score <= 4`, `risk_tier == 1`, sequential single-lane execution, `0` new ADRs -> inline in `story.md §4` (`IWISH-PLAN-BLIND-STRIP`) | `complexity_score >= 5`, `risk_tier >= 2`, multi-lane parallel execution, or new `[@adr:*]` -> `<story_dir>/impl-plan.md` |
| **Compiled Machine Plan** | `.iwish/state/plans/<story_id>.impl-plan.json` & `.seam-lock.json` | `.iwish/state/plans/<story_id>.impl-plan.json` & `.seam-lock.json` |

### EARS + YAML `oracle:` Block & Autonomy Boundaries Floor (`story.md`)
Every `story.md` MUST define:
- **Explicit Assumptions & Autonomy Boundaries:** `Always` (safe in-scope actions), `Ask First` (schema/contract/UX changes via `Unified Inline Ask`), `Never` (cross-tenant bypass, mocking internal logic, touching prohibited ports).
- **EARS Syntax + Machine-Verifiable `oracle:` per AC (`>= 3` ACs + `[EDGE-CASE]` + PBAC):**
  ```yaml
  oracle:
    ac_id: "AC-01"
    kind: "api_and_db_state" # api_and_db_state | dom_and_network | cli_exit_and_json
    given: "Authenticated tenant member with scope billing:invoice:create"
    when: "POST /api/v1/invoices with Idempotency-Key"
    expect_status: 201
    expect_db_invariants: ["invoices.tenant_id == auth.tenant_id", "outbox_events.topic == 'billing.invoice.created'"]
  ```

---

## 5. Amendment Mode (`--refactor` on `completed -> refactored`, Safeguard `E4`) & `G-README-FRESH`
- **Amendment Mode Protocol:** When modifying a Story/Epic that is already `completed`:
  1. Transition `status: completed` -> `status: refactored` (and `task_status: in_progress`).
  2. Pull the **latest living schema/API/UI baseline from Macro Hubs (`specs/data/*`, `specs/design/*`, `specs/architecture/*`)** alongside business ACs in `story.md` (historical snapshots in `.iwish/state/history/<story_id>/` are read-only audit context).
  3. Apply surgical hunk edits (`edit_file`) — NEVER overwrite the full `story.md` file or erase previously verified ACs.
- **`USER_CONFIRMED` & `G-README-FRESH` Consultation:** Present `epic.md` Section 0, DAG blockers, and scope-drift updates via **`Unified Inline Ask`** (`roadmap.confirm_epic_readme`) with `(Recommended)` first, native free-text Manual Input, and **`"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt"` / `"Pause so I can read the detailed file first"`** pointing to `specs/epics/<vs>/<epic>/epic.md`.
