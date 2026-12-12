# EARS Acceptance Oracles, Single-File vs. Conditional Spoke Thresholds & Amendment Protocol

## 1. Deterministic YAML `oracle:` Floor per EARS Criterion
Every Acceptance Criterion (`AC-1..N`) in `story.md §2` pairs natural-language EARS behavior with a machine-verifiable `oracle:` block:
- **State / Persistence Proof:** Expected database row state, tenant isolation invariant (`tenant_id`), or file artifact post-condition (`0` in-memory `Map()` illusions).
- **Wire / Status Proof:** Exact HTTP status / CLI exit code + required response keys (`400/401/403/409/422` on negative `[EDGE-CASE]` scenarios).
- **UI / Surface Proof (When `portal_id != "none"`):** Host Shell wrapper, route path, and observable DOM state across `Populated`, `Loading`, `Empty`, `Error`, and `Permission-Denied`.

## 2. `ScopeAndSpokeClassifier` Escalation Matrix
| Dimension | Stay in `single_file_story` (`story.md` Only) | Escalate to `conditional_delta_spokes` |
| :--- | :--- | :--- |
| **Data & API (`§3.1` vs `data-spec.md`)** | Reuses existing `[@entity:*]` via `REUSE_PTR`, or adds `1..3` columns on `1` table and `1..2` endpoints on an existing router. | Introduces `NEW_AGGREGATE` / `CHILD_ENTITY`, mutates `>= 2` tables, adds Outbox/DLQ events, or requires Expand-and-Contract migration. |
| **UI & UX (`§3.2` vs `ui-spec.md`)** | `portal_id == "none"` or reuses registered `[@pattern:*]` components (`design_necessity_score <= 3`) with inline `simulate-user --quick` notes. | Introduces net-new portal routes, net-new `[@pattern:*]` components, or `design_necessity_score >= 4`. |
| **Execution Plan (`§4` vs `impl-plan.md`)** | `risk_tier == 1` and localized module scope. | `risk_tier >= 2`, multi-worker disjoint wave, or net-new `[@adr:*]` decision. |

## 3. Surgical Refactor / Amendment Rules (`status: refactored`)
- Pull the current living schema and API state from `specs/DATA_AND_API.md` and `specs/DESIGN.md` before authoring delta rows (since prior `PROMOTED_TO_HUB` tombstones are non-injectable).
- Preserve valid historical EARS criteria and append or surgically edit affected ACs using hunk edits.
- **Mandatory `## 5. Amendment Changelog` Traceability (`G-STORY-STATUS-ENUM`):** Whenever `status` transitions to `refactored`, append a dated markdown row (`Date (YYYY-MM-DD) | Pivot / Ref ID | Trigger Reason | AC / EC / Contract Delta | Updated Specs / Receipt`) under `## Amendment Changelog` in `story.md` (never delete prior rows). Missing the heading or a dated row fails `G-STORY-STATUS-ENUM`.
