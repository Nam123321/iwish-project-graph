# Reference: Pivot Severity `1..4`, 4-Pillar `PER` & Tech-Stack Reconcile Rubric (`pivot-scope`)

## 1. Pivot Severity `1..4` Classification Matrix

| Severity | Scope Level | Signal / Trigger | Canonical Escalation & Sync Action |
| :---: | :--- | :--- | :--- |
| **`1`** | `Local` | Implementation detail or internal helper swap inside a single module; zero AC/contract change | Execute directly via `/fast-patch` (`CS <= 2`) or `/refactor-code` + `iwish sync --from-code`. |
| **`2`** | `Story` | Single Story AC amendment, edge-case addition, or minor DTO field delta | Single-command `/pivot-scope` automatically chains `/spec-story --refactor` (`story.md` `status: refactored` + dated row in `## 5. Amendment Changelog`) + `/epic-sync` + `/build-story` (or `/fast-patch`). |
| **`3`** | `Epic` | Cross-story dependency change, new FR split, or Epic `provides/consumes` shift | Consult via `Unified Inline Ask` -> reconcile via `/sync-prd-roadmap` + `/epic-sync --evaluate` + `iwish roadmap plan-epic`. |
| **`4`** | `Plan / Product` | Target persona, core value wedge, monetization, or architecture topology pivot | Halt tactical coding -> consult via `Unified Inline Ask` -> route to `/discover-and-research` + `/architect` + `/sync-prd-roadmap`. |

## 2. 4-Pillar Project Expansion Review (`PER`)
Evaluate every mid-flight change or expansion request across all 4 pillars:
1. **Product & FR Impact:** Does it mutate existing `[@fr:FR-*]` invariants or introduce new portals/personas?
2. **Architecture & Capacity Impact:** Does it alter runtime topology, async queues, or capacity thresholds (`[@adr:*]`)?
3. **Data, API & Security Blast Radius:** Does it alter `OWNS/MUTATES/READS` DDR ownership, DB migrations, or Multi-Tenant RLS?
4. **Roadmap & Dependency DAG Impact:** Does it create cross-epic cycles or invalidate active Sprint lanes (`roadmap-lock.json`)?
- **Expansion Routing Thresholds:** `Low` (1 pillar, localized) -> `/epic-sync` story amendment; `Medium` (2 pillars or cross-story) -> `/sync-prd-roadmap`; `High` (3+ pillars or core topology/security shift) -> `/discover-and-research` + `/architect` via `Unified Inline Ask`.

## 3. Tech-Stack Mutation Trigger & Same-PR 4-Axis Reconcile
- **Tech-Stack Drift Trigger:** If `Cargo.toml`, `package.json`, `pyproject.toml`, `go.mod`, schema/ORM, or CI toolchains change (`STACK_PROFILE_DRIFT_DETECTED`), chain `/setup-verification --reconcile` before writing story code.
- **Same-PR 4-Axis Reconcile:** Keep Axis 1 (`Hubs <-> Epic <-> Story`), Axis 2 (`Spec <-> Code`), Visual Workbenches (`specs/DESIGN.md` + `/preview-fe` + `/viz-spec`), and `specs/index.yaml` synchronized in the same PR via `iwish sync` + `iwish gate`.
