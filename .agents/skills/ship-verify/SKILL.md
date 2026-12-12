---
name: ship-verify
version: "2.9.0"
category: verification
binds_flow: ship-verify
default_hitl_profile: milestone
aliases:
  - manual-test
  - approve-qa
  - reject-qa
composes_skills:
  - run-eval-suite
  - simulate-user
  - devops-ci
description: "Runs live localhost QA, qa-doctor, button-crawl proofs, and Hub sync into receipts. Use when verifying Stage 5 QA. For PR babysitting use babysit-pr."
do_not_use_when:
  - "Scaffolding CI/CD workflows, babysitting pull requests, or running canary deployments (use devops-ci)"
outputs:
  - .iwish/state/qa-evidence/latest/qa-acceptance-report.md
  - .iwish/state/qa-evidence/latest/qa-defects-ledger.json
  - .iwish/state/qa-evidence/latest/media-manifest.json
  - .iwish/receipts/latest.acceptance.json
references:
  - references/anti-mock-browser-qa-and-pr-gate-rubric.md
---

# Live Runtime & Browser Acceptance Verification (`/ship-verify`)

## 1. Primary Goal
Verify implemented Story/Epic behavior against a live running server or CLI oracle with **strictly read-only access to `src/**` and `specs/**`**, record forensic `G-QA-01..05` acceptance evidence, promote verified deltas to Macro Hubs, and hand off PR/CI delivery to `devops-ci`.

- **Git-Zero-Bloat Evidence Split & Single Video Format (`.webm` ONLY):** Capture live video clips strictly in **`.webm`** (`> 10,240` bytes; zero duplicate `.mp4`/`.gif`), auto-purge stale artifacts via `MediaEvidenceJanitor` (`<= 7d` before `/approve-qa`, **`<= post_approve_retention_days` (`3d`) after `/approve-qa`**), keep relative links locally, and ALWAYS include clickable `file://` `media_links` in the final user response so the user can review/comment on screenshots & clips directly.
- **Wave-Stepped Dispatch (`Pattern 5.3`):** Run `iwish brief ship-verify` to load the active QA wave into the Turn-Tail Recency Zone, collect `<= 15`-line `mode:return-to-caller` QA/browser receipts, and advance fail-closed via `iwish brief ship-verify --wave next`.

## 2. Four-Node Execution Spine (`.iwish/flows/ship-verify.yaml`)

1. **Node 0 (`worktree_env_and_doctor_preflight` — `0`-Token Plane B Pre-Check):**
   - Plane B verifies collision-free port allocation (`.iwish/state/worktree.env`), runs `iwish ops qa-doctor --base-url <URL>` / `iwish ops qa-doctor --port <PORT>` (`iwish_ops_qa_doctor` supporting full `http(s)://` URLs without double-URL formatting plus `lsof` PID `cwd` ownership check blocking zombie servers from sibling checkouts), and sweeps expired `>= 7d` media (supporting Derived Visual `viz-spec` & `preview-fe` checks).

2. **Node 1 (`adapter_neutral_browser_qa` — Read-Only Stage 5A Capture & Causal DAG):**
   - Compile a **Button-Exhaustive User-POV Scenario Matrix** (`QAEvidenceVerifier.compile_feature_map()` + `story.md` EARS + `[EDGE-CASE]` + **100% inventory of visible FE `<button>`, tabs, filter chips, and submit CTAs** from real UI entry points) across `Populated, Loading, Empty, Error, Permission-Denied` (`1280px / 768px / 375px`).
   - Run via `iwish ops qa-crawl --base-url <URL>` (`iwish_qa_crawl`, V10 `QACrawler` headless Playwright crawler emitting `crawl-report.schema.json` + PNG/webm artifacts or `BROWSER_BINARY_MISSING` fallback), `chrome_devtools_mcp`, `playwright_or_webwright_cli`, `native_harness_browser_subagent`, or `non_ui_headless_bypass` (`portal_id == "none"` -> `0s` browser bypass + `run-eval-suite --tier stage_gate`) alongside exploratory `simulate-user`.
   - Enforce `snapshot_qa_readonly_workspace()` (`0` code hot-patching during QA), causal `PENDING_BLOCKED` DAG skipping downstream scenarios when a prerequisite fails, and forensic `G-QA-01..06` checks (live `127.0.0.1:<PORT>`, screenshot **Shannon Entropy `>= 2.5`**, `dom_sha256_before != dom_sha256_after`, persisted DB/spec delta, cross-tenant `403/404`, `0` console/5xx errors, AND **`G-QA-06-BUTTON-EXHAUSTIVE-E2E`**: every FE button clicked through to flow completion with `0` dummy handlers, `0` hardcoded JSON/SVG mocks, `<= 1` primary CTA per dialog, and `0` 2nd-run `409` collisions).
   - **Opt-In Pre-Release Security Verification (`/bughunter`):** When `iwish-bughunter` is installed/enabled, optionally run `/bughunter` (`defensive` surface check by default; `authorized-pentest` live target probes strictly gated by HITL SOW approval + `bh_scope_validate`) before PR sign-off (`0ms` skip cleanly when uninstalled).

3. **Node 2 (`qa_decision_pr_gate_and_ssot_closeout` — Stage 5B Sign-Off & Hub Promotion):**
   - Verify read-only Derived Visual (`viz-spec` & `preview-fe`) parity via `SemanticRenderHealthVerifier` + `src_merkle_sha256`.
   - Confirm `/approve-qa` vs `/reject-qa` (`qa.accept_or_reject` `Unified Inline Ask` with `(Recommended)` first and `"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt"` / `"Pause so I can read the detailed file first"`), trigger `reflect` + `iwish evolve admit-lesson` (`harvest-trace --kpi`) + `iwish trail append`, purge approved media to `post_approve_retention_days`, promote Story deltas (`iwish sync --from-code --promote-completed` unless `defer_hub_promotion: true`), and seal `.iwish/receipts/<id>.receipt.json`.
   - Enforce **`iwish qa verify-crawl`** (`G-QA-06`) across recursive `crawl_graph` button flows (every visible CTA/button clicked until natural end-of-flow or explicit close/back, verifying Zod/API wiring and flagging dummy handlers/dead-ends).
   - **Auto-Triggered Standalone ARTEX Hook (`.iwish/artex.yaml` `hook_points.staging`):** When `.iwish/artex.yaml` exists with `enabled: true` and `hook_points.staging: true` (and/or `[ARTEX-AUTO-HOOK: ACTIVE]` in brief), automatically hand off to `/artex-verify` (`trigger_point=staging`) before final QA sign-off (pause fail-closed via `Unified Inline Ask` for SOW confirmation; `0ms` skip when absent/disabled).

4. **Node 3 (`pr_delivery_subflow_handoff` — Conditional `subflow_ref: devops-ci`):**
   - Unless `skip_pr_creation: true` is active inside a parent Epic wave, delegate 6-level `pr_github_gate` to `devops-ci` / `babysit-pr`.

## 3. Point-of-Need References
- [Anti-Mock Browser QA Gates, 7-Day Media Janitor, Causal PENDING_BLOCKED DAG & 6-Level PR Gate Rubric](references/anti-mock-browser-qa-and-pr-gate-rubric.md)
