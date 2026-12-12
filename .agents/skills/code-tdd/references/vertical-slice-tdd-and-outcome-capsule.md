# Vertical-Slice Wiring Invariants, Anti-Pathology Checklist & OutcomeCapsule Execution

## 1. End-to-End Vertical Slice Conservation (`DB <-> API <-> Client <-> UI/CLI`)
Every implemented Story slice must be reachable from the real application Composition Root:
1. **Persistence Layer (`G-ENTITY-SCHEMA-PARITY`):** Physical `.prisma` / `.sql` / ORM models match `specs/data/entities-and-ddr.md` (`tenant_id` NOT NULL + `ENABLE & FORCE ROW LEVEL SECURITY` where multi-tenant; `Decimal`/`BigInt` minor units for money; `0` ephemeral `new Map()` repositories).
2. **Service & API Layer (`G-API-TRIANGULATION-PARITY`):** Route method, path prefix, auth guard, and returned JSON keys match `[@api:*]` contracts; default/seed configuration values satisfy runtime validation floors (`ADP-10` Config-SAT).
3. **UI / CLI Surface (`G-HOST-SHELL-INTEGRITY` & `G-SPLIT-BRAIN-AND-REACHABILITY`):** Tenant UI routes mount inside the declared Host Shell (`specs/design/host-shell-contract.md`); every exported `*Page` / `*Screen` / `*View` or CLI subcommand has `in_degree >= 1` from the active router/dispatcher.

## 2. Targeted Remediation Mode (Review Round `2..N` & Seam Fixes)
When invoked to fix clustered `ACT_ON` findings from `audit-360` or `build-epic` horizontal seam convergence:
- Fix the **underlying root-cause pattern** across all sibling files in the cluster in a single coherent pass rather than patching symptoms one file at a time.
- Add a regression test that fails without the fix and passes with the fix before re-running `iwish test` and `iwish verify static --changed`.

## 3. External CLI `OutcomeCapsule` Contract
When `cli_stage_bindings.code_implementation` routes Stage 3B to an external coding CLI (`omp`, `pi`, `claude`, `codex`):
- Consume the read-only `.impl-plan.json` + `.seam-lock.json` control contract and Slot 3/4 context slices without mutating `story.md` Acceptance Criteria or `tests/eval/sealed/**`.
- Run local verification (`iwish test` + `iwish verify static --changed`) inside the assigned workspace/worktree and emit changed file summary + test exit status.
