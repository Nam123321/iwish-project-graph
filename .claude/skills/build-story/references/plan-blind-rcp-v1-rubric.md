# `build-story` Reference: `ScopeAndSpokeClassifier`, `M1..M4` Anti-Cheat Lock & Plan-Blind `RCP v1` Rubric

> **Canonical Reference:** Supports `skills/build-story/SKILL.md` (`binds_flow: build-story`, `aliases: [build-slice, flow, flow-auto-approve, code, dev-story, spec-story, spec-slice]`) and Plane B runtime `src/iwish/runtime/review_pack.py`.

---

## 1. Node 0: `ScopeAndSpokeClassifier` (`single_file_story` vs `conditional_delta_spokes`)

To prevent 3-Tier Spec Split-Brain across `Macro Hubs <-> Epic <-> Story` (`Rule 3` & `Rule 4`), Node 0 classifies every Story deterministically via `classify_story_micro_spec_mode()` (`ScopeAndSpokeClassifier`):

| Spoke Target | Default Inline Location (`~65%` Stories: `single_file_story`) | Conditional Delta-Only Spoke Trigger (`~35%` Complex Stories: `conditional_delta_spokes`) | Mandatory Anti-Duplication Guard (`G-MICRO-SPEC-DELTA-ONLY`) |
| :--- | :--- | :--- | :--- |
| **Data & API Contract** | `story.md §3.1` (`<= 3` new columns on `1` existing table, `<= 2` endpoints on existing router) | Emit `<story_dir>/data-spec.md` when `NEW_AGGREGATE` / `CHILD_ENTITY`, `mutated_entity_count >= 2`, `new_columns_count > 3`, `new_endpoints_count > 2`, Outbox/DLQ queue, or Expand-Contract migration | Write ONLY `NEW \| EXTEND \| DEPRECATE` deltas + 1-line `REUSE_PTR: [@entity:X] (READS)`. Never copy-paste unchanged columns from `specs/data/*`. |
| **UI & Simulation Contract** | `story.md §3.2` + `simulate-user --quick` (`100% REUSE` `[@pattern:*]`, `design_necessity_score <= 3`) | Emit `<story_dir>/ui-spec.md` when adding a net-new route, `UPSERT (NEW_FILE)` `[@pattern:*]`, or `design_necessity_score >= 4` (`portal_id == "none"` skips UI sections cleanly) | Resolve active tool dynamically from `design_tool_binding` (`0%` hardcoded vendor lock-in); record `>= 3` concrete persona UX fixes (`G-SIM-REQUIRED`). |
| **Human Execution Plan** | `story.md §4` wrapped inside `<!-- BEGIN IWISH-PLAN-BLIND-STRIP --> ... <!-- END IWISH-PLAN-BLIND-STRIP -->` | Emit `<story_dir>/impl-plan.md` when `complexity_score >= 5`, `risk_tier >= 2`, `parallel_waves` (`> 1` lane), or `has_new_adr` | Machine execution contracts ALWAYS compile to `.iwish/state/plans/<story_id>.impl-plan.json` & `.seam-lock.json` (never inside `specs/`). |

- **Clean `--up-to-spec` (`/spec-slice`) Halt:** When invoked with `--up-to-spec` or via `/spec-slice`, Node 0 completes `SRS >= 85` verification, locks `story.md` (`status: ready`, `readme.readme_status: USER_CONFIRMED`), updates living HTML workbenches if applicable, and halts cleanly before Node 1 without mutating production code.

---

## 2. Node 2 (`Stage 3B`) & Node 3 (`Stage 3.5`): Dual-Input Boundary, Hermetic TDD & `M1..M4` Anti-Cheat Lock

### 2.1. Dual-Input CGC Control/Data Plane Boundary (`Stage 3B`)
1. **Control Plane (Execution Sequence Only):** Read task order, target files, and workstream slices from `.iwish/state/plans/<story_id>.impl-plan.json` (and `story.md §4` / `impl-plan.md`).
2. **Data Plane (Authoritative Schema/API/Token Constraints):** Slice living contracts directly from the `8` Macro Hubs & Domain Spokes (`specs/DATA_AND_API.md`, `specs/data/*`, `specs/DESIGN.md`, `specs/ARCHITECTURE.md`) + `story.md` EARS Acceptance Criteria via `slice-cgc`.
3. **`PROMOTED_TO_HUB` Hard Exclusion (`F-04`):** Completed micro-specs (`status: PROMOTED_TO_HUB` or `spec_lifecycle: promoted_to_hub`) carry `injectable: False` (`reason: "PROMOTED_TO_HUB_USE_MACRO_SSOT"`) and are excluded from Slot 3 and CGC 1-hop traversal.
4. **Hermetic TDD `RED -> GREEN` & Post-Green AST Simplification Pass:**
   - Run `/run-eval-suite --tdd-red` first: verify new story tests fail for the expected behavioral reason (`>= 1` `[EDGE-CASE]` negative test per contract).
   - Implement production code (`code-tdd` / `cli_stage_bindings.code_implementation`, or isolated worktree A/B arms under `--tournament`) inside `tdd_red_green_refactor` until `/run-eval-suite --tdd-green` passes.
   - Execute **Post-Green Craftsmanship Pass**: keep functions cohesive to domain responsibility (zero arbitrary line-count ceilings), remove dead branches, and re-verify green tests.

### 2.2. Deterministic `0`-Token Shift-Left Sieve (`Stage 3.5` — Node 3)
Before spending auditor tokens in Stage 4, enforce four deterministic checks:
1. **Spec Tamper & Test Floor Ratchet:** Verify SHA-256 lock on `story.md` ACs and `tests/eval/sealed/`; reject deleted tests, `.skip`/`.only`, or `assert True` tautologies.
2. **Runtime Persistence & Migration Parity (`Khóa C1`):** Reject in-memory `Map()` / global dict substitutes masquerading as persistent DB repositories, hardcoded secrets, or destructive migrations lacking Expand-Contract guards.
3. **4-Micro-Stage Vertical-Slice Lock (`M1 -> M2 -> M3 -> M4`):**
   - `M1 (DB / Domain Layer)`: Real entity/migration/repository wired to persistence contract.
   - `M2 (Guarded API / Service Layer)`: Authenticated/tenant-scoped route or handler validating DTOs (`R-TENANT-01`, `R-AUTH-01`).
   - `M3 (Typed Client / SDK Layer)`: Typed client/caller bound to real `M2` route (zero hardcoded mock JSON return in production code).
   - `M4 (Mounted Portal UI / CLI Surface)`: Reachable route/command rendering all required states (`Populated`, `Loading`, `Empty`, `Error`, `Permission-Denied` when `portal_id != "none"`).
4. **Wave-0 Static & Sentinel Boundary Check:** Run `audit-codebase-drift --story <story_id>`, `iwish verify static --changed`, and `sentinel` (`inspect_worker_delta`) so syntax/import/layering defects are fixed before Stage 4.

---

## 3. Node 4 (`Stage 4`): Plan-Blind Review Pack (`Safeguard E1`) & `RCP v1` Convergence (`<= 3` Rounds)

### 3.1. `Safeguard E1` — 100% Plan-Blind R1 Isolation (`review_pack.py`)
`build_plan_blind_r1_review_pack()` constructs an untrusted-fenced symbol-slice payload (`<untrusted_diff_payload>`, zero blind byte truncation of domain symbols) that strips:
- Standalone plan files (`impl-plan.md`, `*.impl-plan.json`, `*.seam-lock.json`).
- Inline `<!-- BEGIN IWISH-PLAN-BLIND-STRIP --> ... <!-- END IWISH-PLAN-BLIND-STRIP -->` blocks inside `story.md` (both raw Markdown and unified git diff hunks).
- Noisy lockfiles (`pnpm-lock.yaml`, `poetry.lock`, `uv.lock`, etc.).

Auditors judge **what the code actually does** against **EARS `AC` + `oracle:` + Macro Hub invariants**, with zero bias from authorial plan justifications.

### 3.2. Four-Bucket Lead Judgment & 4-Condition Mechanical Auto-Fix Bar
Every reviewer finding in Round 1..3 is classified by `evaluate_rcp_v1_convergence()` into four buckets:

| Bucket | Criteria | Required Action |
| :--- | :--- | :--- |
| **`ACT_ON`** | AC/Oracle violation, security/RBAC/tenant leak, data corruption, unhandled `[EDGE-CASE]`, broken `M1..M4` link | Mandatory fix in current `RCP v1` round + regression test |
| **`CONSIDER`** | Non-blocking maintainability, query index hint, or localized edge hardening | Apply only if passing 4-Condition Mechanical Auto-Fix Bar; else log note |
| **`NOTED`** | Out-of-scope enhancement or future-story suggestion (`out_of_scope_deferred`) | Record for backlog/retrospective; do not expand Story scope |
| **`DISMISSED`** | Hallucinated symbol, contradicted by verified AST/test evidence | Document concrete file:line counter-evidence and close |

**4-Condition Mechanical Auto-Fix Bar (`evaluate_mechanical_autofix_eligibility()`):**
A finding qualifies for direct mechanical auto-patching without human escalation iff all four hold:
1. `localized_scope`: `touched_files_count <= 2` and localized surgical hunk scope.
2. `zero_contract_mutation`: zero public DB schema, API signature, or `tests/eval/sealed/` mutation.
3. `deterministic_verification_available`: verifiable via unit/integration test or static AST check.
4. `non_security_or_1way_door`: does not alter RBAC/tenant security boundaries or irreversible architecture decisions.

### 3.3. `RCP v1` Round Cap (`<= 3` Rounds) & `same_area_churn` Escalation
- **Round 1 (`PLAN_BLIND_R1`):** Full diff + Plan-Blind `story.md` ACs. If `ACT_ON == 0` -> `CONVERGED_PASS`.
- **Round 2 (`DELTA_1HOP_R2_PLUS`):** `build_delta_1hop_r2_review_pack()` sends only R1 fix delta + 1-hop CGC neighbors & linked spec anchors (excluding `PROMOTED_TO_HUB` / `SUPERSEDED` nodes) + unresolved R1 findings.
- **Round 3 (`Final Delta Check`):** Verifies remaining delta fixes. If `same_area_churn == True` (repeated `ACT_ON` churn on the same file/module across rounds) or `ACT_ON > 0` after Round 3 -> immediately trigger `Unified Inline Ask` (`ESCALATE_SAME_AREA_CHURN` / `ESCALATE_MAX_ROUNDS_REACHED`) rather than looping endlessly.
- **Tier-3 Formal Verification Hook:** When `risk_tier == 3` and TLA+ specs apply, run `formal-verify` alongside Stage 4 before advancing to Node 5 (`ship-verify`).
