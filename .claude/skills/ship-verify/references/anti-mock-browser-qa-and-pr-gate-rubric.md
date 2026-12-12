# `/ship-verify` Reference Rubric: 5 Anti-Mock Browser Gates, Causal `PENDING_BLOCKED` DAG, 7-Day `MediaEvidenceJanitor` & 6-Level `pr_github_gate`

## 1. Deterministic Anti-Mock Browser, Theme/i18n, HAR & Schema QA Gates (`G-QA-01 .. G-QA-09`)

Every UI scenario run (`portal_id != "none"`) in `Stage 5A` verifies all deterministic anti-mock gates on the live localhost port bundle allocated in `.iwish/state/worktree.env`:

| Gate ID | Verification Invariant | Required Empirical Evidence (`0%` Mock) |
| :--- | :--- | :--- |
| **`G-QA-01-LIVE-ORIGIN`** | Browser origin binds to the dynamically leased localhost port (`http://127.0.0.1:<ALLOCATED_FE_PORT>`) backed by the live API port (`:<ALLOCATED_API_PORT>`), never `about:blank` or static mock HTML files. | Verified URL origin, HTTP `200` document response, live API health handshake, and `playwright_runtime` check (`iwish ops qa-doctor`). |
| **`G-QA-02-AC-NOUN-GROUNDING`** | Rendered DOM text matches `>= 60%` of domain business nouns extracted from `story.md` `AC-1..N` with `0` placeholder tokens (`Lorem ipsum`, `TODO`, `mock_data`). | Domain noun match ratio and zero-placeholder scan recorded in `qa-acceptance-report.md`. |
| **`G-QA-03-DOM-STATE-DELTA`** | Every state-changing user action produces a real structural DOM transition (`dom_sha256_before != dom_sha256_after`) across `Populated`, `Loading`, `Empty`, `Error` (preserving user form draft), and `Permission-Denied`. | Before/after SHA-256 DOM digests logged per step in `media-manifest.json` and `qa-acceptance-report.md`. |
| **`G-QA-04-ZERO-CONSOLE-5XX`** | `0` uncaught JavaScript `pageerror` / `console.error` events and `0` unexpected HTTP `>= 500` responses during walkthrough video capture (expected negative-test `400/403/409` responses must render user-friendly recovery UI). | Console listener counter (`0`), pageerror counter (`0`), and network `5xx` counter (`0`). |
| **`G-QA-05-SHELL-AND-TOKEN-FIDELITY`** | Route mounts inside the declared `shell_wrapper` (`specs/DESIGN.md`), applies semantic DTCG tokens (`WCAG AA` contrast), and exhibits `0` horizontal scroll overflow across `375px`, `768px`, and `1280px` viewports. | Computed shell mount check and responsive bounding-box overflow check across viewports. |
| **`G-QA-06-BUTTON-EXHAUSTIVE-E2E`** | Every visible FE `<button>`, tab, chip, and submit CTA in the Story's UI surfaces (entered via real UI buttons, never bypassed solely by synthetic `dispatchEvent`) is clicked and followed through to full flow completion (`API -> DB/Spec -> Repeat-Run 2nd create without 409`), proving `0` dummy/no-op buttons, `0` hardcoded JSON/SVG visual mocks pretending to be real apps/tokens, and `<= 1` primary CTA per modal/dialog. | Button-by-button `PASS/FAIL` walkthrough ledger (`qa-defects-ledger.json`), live network trace verifying real BE/spec writes per button, and full `.webm` video clip (`>10KB`). |
| **`G-QA-07-THEME-I18N-PARITY`** | Dynamically discovers all CSS variables/themes (`dark`/`light`/`[data-theme=...]`) and recursively checks all nested locale JSON keys (`*.json`), enforcing `0` raw hex/RGB/HSL literals, `0` undefined `var(--...)` tokens, and `100%` referenced `t('...')` key presence across every locale. | `iwish qa verify-theme-i18n --files <ui_files...>` PASS (`violations_count == 0`). |
| **`G-QA-08-HAR-LIVE-TRAFFIC`** | Live Playwright capture (`.har`) proves real network transport requests (`serverIPAddress` + live socket timings) against `127.0.0.1:<PORT>` / expected live API origin with `0` HTTP `>=500` responses and `0` `page.route()` API mocks pretending to be live BE calls, packaged into `2.0` receipts. | `iwish qa run --story <ID> --base-url <URL>` (or `qa-crawl --record-har` + `verify-evidence --har-file <path>`) PASS. |
| **`G-QA-09-SCHEMA-PARITY`** | Dynamically discovers all Prisma schema groups (`prisma/` + `packages/*/prisma/`), checks cross-schema model/column drift (`0` missing columns between root and secondary schemas), and executes `prisma validate` when Prisma CLI is present. | `iwish qa verify-schema` PASS (`model_drifts_count == 0`, `cli_validate_status != "FAILED"`). |
| **`G-FE-SURFACE-PARITY`** | Static/AST check verifying every Story FE action (`<button>`, CTA) and business data widget (`chart`, `kpi_metric`, `table`, `feed`) against Feature Map `v3.0` (`actions[]` + `data_widgets[]`), `DATA_AND_API.md`, and BE routes — blocking orphan buttons, noop handlers, `MOCK_*` production data, and unwired charts/KPIs while preserving valid UX polish. | `iwish qa verify-surface-parity --story <ID>` PASS (`violations_count == 0`). |

---

## 2. Stage 5A Read-Only Defect Logging & Causal Scenario Dependency Blocking (`ScenarioQAEvaluator`)

1. **Zero In-Test Code Mutation (`target_write_allowed: false` on `src/**` & `specs/**`):**
   - `ScenarioQAEvaluator` snapshots SHA-256 digests of `src/**` and `specs/**` before scenario execution and calls `verify_qa_readonly_workspace()` after execution. Any mid-test file edit, creation, or deletion inside `src/**` or `specs/**` raises `QAReadOnlyViolationError` fail-closed.
   - Defects are logged exclusively to `.iwish/state/qa-evidence/<id>/qa-defects-ledger.json` via `record_qa_defect()` with `scenario_id`, `step_id`, `ac_ref`, `screenshot_path`, `video_path`, `video_timestamp_sec`, `console_errors`, and `http_5xx_urls`.
2. **Causal `depends_on` Graph & `PENDING_BLOCKED` Propagation:**
   - Scenarios in `ui-qa-scenario.json` declare `depends_on: [<upstream_scenario_id>, ...]`.
   - When an upstream scenario `SCEN-01` fails (`FAILED_LOGGED_FOR_FIX`), all direct and transitive dependents (e.g., `SCEN-02` depending on `SCEN-01`, `SCEN-04` depending on `SCEN-02`) are immediately stamped `status: "PENDING_BLOCKED"` with `blocked_by: ["SCEN-01"]` and `steps_executed: 0`.
   - Independent scenarios (`SCEN-03` with `depends_on: []`) continue executing in the same pass so all independent failures are captured in one batch, returning `verdict: "QA_BLOCKED_NEEDS_FIX"` (`recommended_story_status: "qa_rejected"`).
3. **Incremental Resume (`resume_previous: true`):**
   - After `SCEN-01` is fixed and `/ship-verify` resumes, `evaluate_scenario_plan_execution(..., resume_previous=True)` skips already-`PASSED` independent scenarios (unless their `target_files` intersect `touched_files`), re-runs `SCEN-01`, marks resolved defects in `qa-defects-ledger.json` (`resolved_on_resume`), and automatically unblocks and executes `SCEN-02` and `SCEN-04` to `PASS_PENDING_SIGN_OFF`.

---

## 3. Seven-Day TTL `MediaEvidenceJanitor` Formula & Stamp Protocol

- **Cross-Platform Activity Formula:**
  - `created_ts`: `st_birthtime` on macOS/BSD/Windows (honoring `manifest_created_ts` if an archive extraction backdated `st_birthtime`), `max(manifest_created_ts, st_ctime)` on Linux.
  - `last_activity_ts = max(created_ts, mtime_ts)`.
  - `is_expired = (now_ts - last_activity_ts) >= retention_days * 86400` (`default: 7` from `dev_execution_bindings.qa_evidence_retention_days`; `0` disables purge).
- **Safety Invariants:**
  - Skips any target directory with `capture_status == "in_progress"` (`< 2h` age).
  - Piggyback sweeps on `iwish sync`, `iwish gate`, and `iwish check` throttle via `.iwish/state/qa-evidence/.last-sweep.json` (`600s`) and honor `dry_run=True` with zero disk mutation.
  - On purge, deletes expired files in `.iwish/state/qa-evidence/<id>/media/*`, updates `media-manifest.json`, and stamps `<!-- BEGIN QA-MEDIA-TTL-BANNER --> ... <!-- END QA-MEDIA-TTL-BANNER -->` in `qa-acceptance-report.md` (`AUTO_PURGED_AFTER_7D_TTL`) while never modifying `.iwish/receipts/<id>.receipt.json`.

---

## 4. Six-Level `pr_github_gate` & Safe Worktree Teardown

| `pr_github_gate.checkpoint_rule` | When `ship-verify` Triggers GitHub PR Creation (`gh pr create`) |
| :--- | :--- |
| **`manual_only`** | Never creates PR automatically; prepares local commit, QA report, and receipt only. |
| **`per_story`** | Creates PR upon `/approve-qa` of each individual Story (draft PR by default when `draft_pr_by_default: true`). |
| **`per_epic_sprint`** | Skips per-story PR (`skip_pr_creation: true`); opens consolidated PR at the end of each Sprint wave in `build-epic`. |
| **`per_epic`** *(Recommended Default)* | Skips per-story PR; opens consolidated Epic PR at `build-epic` Node 3 after Horizontal Convergence & Retrospective. |
| **`per_roadmap_stream`** | Opens PR when a `Track 1..K` stream completes all Epics in the stream. |
| **`per_roadmap_wave`** | Opens PR when all Epics in `Wave M` complete across `specs/ROADMAP.md`. |

- Always confirm with the user via `Unified Inline Ask` before pushing/opening a remote PR when `require_hitl_confirm_before_pr: true`, and tear down linked feature worktrees via `/worktree release` (`archive_patch_then_prune` saving any uncommitted diff to `~/worktree-backups/` before `git worktree prune`).

---

## 5. Individual Diagnostic & Closeout Plumbing Commands (Normally Automated by `iwish qa run` & `iwish qa closeout`)

- **Feature Map & Scenario Compilation:** `iwish ops qa-feature-map --story <ID>`, `iwish qa compile-scenarios --story <ID>`, `iwish ops qa-crawl --mode exhaustive --record-har --record-video`.
- **Granular Parity Checks:** `iwish qa verify-surface-parity --id <ID>`, `iwish qa verify-theme-i18n`, `iwish qa verify-schema`, `iwish qa verify-crawl`, `iwish qa verify-evidence --evidence-file <json>`.
- **Manual Bundling & Telemetry Ledger:** `iwish qa package-acceptance --id <story_id> --evidence-file <json>`, `iwish evolve admit-lesson`, `iwish trail append`.

