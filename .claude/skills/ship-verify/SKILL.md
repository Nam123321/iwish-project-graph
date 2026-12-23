---
name: ship-verify
version: "2.9.0"
category: verification
binds_flow: ship-verify
control_mode: outer_wall_free_loop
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
Verify implemented Story/Epic behavior against a live running server or CLI oracle with **strictly read-only access to `src/**` and `specs/**`**, record forensic **`G-QA-01..09` + `G-FE-SURFACE-PARITY`** acceptance evidence, promote verified deltas to Macro Hubs, and hand off PR/CI delivery to `devops-ci`.

- **Git-Zero-Bloat Evidence Split & Single Video Format (`.webm` ONLY):** Capture live video clips strictly in **`.webm`** (`> 10,240` bytes; zero duplicate `.mp4`/`.gif`), auto-purge stale artifacts via `MediaEvidenceJanitor` (`<= 7d` before `/approve-qa`, **`<= post_approve_retention_days` (`3d`) after `/approve-qa`**), keep relative links locally, and ALWAYS include clickable `file://` `media_links` in the final user response so the user can review/comment on screenshots & clips directly.
- **Option 5 Thin-Kernel Flow & `Explain-or-Run`:** Start with `iwish preflight --skill ship-verify --story <ID>` (`<= 1,024B`, `0` `.cursor.json` writes), collect concise `mode:return-to-caller` QA/browser receipts (record 1-line `skip_rationale` in `skipped_skills` if any composed skill is skipped), verify via `iwish verify all --story <ID>`, and seal via `iwish closeout --story <ID>` (legacy `iwish brief ship-verify --track-cursor` / `--wave next` remains supported).

## 2. Four-Node Execution Spine (`.iwish/flows/ship-verify.yaml`) & Two Primary Pit-of-Success Entrypoints

Use the two unified QA commands instead of stringing low-level plumbing commands together (individual diagnostic subcommands live in the reference rubric below):
- **Verify Phase (`iwish qa run` or Non-UI Fast-Path `iwish qa exec --package`):** Checks `.iwish/skills/verify-<app>/` freshness and loads `.iwish/qa-runtime.yaml` + `.iwish/state/worktree.env` (auto-excavating monorepo `package.json` services when absent; for **non-UI/backend/CLI stories (`portal_id: none`)**, run `iwish qa exec --id <STORY_ID> --package --cmd "<live_verify_cmd>"`). For UI stories, compiles and executes repo-native `@playwright/test` (`tests/e2e/<story_slug>.iwish.spec.ts` + `playwright.iwish.config.mjs`) producing JSON report + `.har` + `.webm` + `.png` + DOM SHA-256 mutation proof alongside `qa-doctor`, Feature Map `v3.0`, `verify-surface-parity` (`G-FE-SURFACE-PARITY`), `verify-theme-i18n` (`G-QA-07`), `verify-schema` (`G-QA-09`), and `verify-evidence` (`G-QA-01..09`).
- **Closeout Phase (`iwish qa closeout` & `iwish closeout`):** Packages final acceptance evidence (normalizing official Playwright `--reporter=json` via `--evidence-file` under strict `G-QA-01..09` gates), verifies Dual-Arm HMAC + structured transcript compliance via `iwish closeout --story <ID>` (stamping `.iwish/receipts/<ID>/closeout.<git_tree_sha>.json` + `<ID>.receipt.json`), sweeps retention media (`post_approve_retention_days` when `--approved`), and prints the exact SSOT promotion step.
- **Honest Live vs Mocked Classification, DTU Stub Labeling, Non-Vacuous Check & Anti-Waiver:** Whenever live backend traffic is absent or `page.route()` intercepts `/api/**`, report **`FE_MOCKED_PREVIEW`** explicitly (or **`best-effort`** when a real run could not execute) — NEVER claim `LIVE_E2E PASS`. When `.iwish/qa-runtime.yaml` declares isolated third-party local DTU twin servers (`role: stub` + `replaces_external: [...]` on non-app ports), report `backend_provenance_status: "LIVE_E2E_WITH_DTU_STUBS"` and `external_integrations_mode: "DTU_STUBBED"` explicitly (never claiming live Stripe/bank settlement). Assertions over empty inputs/screens are invalid (`Non-Vacuous`). A user request saying `"merge"` or `"open a PR"` never waives QA gates (`fast_hook` enforces matching `HEAD` SHA evidence on `gh pr merge`).

1. **Node 0 (`worktree_env_and_doctor_preflight` — Local Verifier & Port Pre-Check):**
   - Check `.iwish/skills/verify-<app>/` first (surfaced automatically by `iwish qa run`), verify collision-free port allocation (`.iwish/state/worktree.env`), and check HTTP/worktree ownership via `iwish ops qa-doctor --base-url <URL> --expected-worktree <PATH>`.
2. **Node 1 (`adapter_neutral_browser_qa` — Read-Only Stage 5A Capture & Audit):**
   - Run **`iwish qa run --story <ID> --base-url <URL> [--api-url <API_URL>] [--auth-state <path>] [--mode exhaustive]`** alongside `chrome_devtools_mcp` / `native_harness_browser_subagent` (or `non_ui` headless bypass when `portal_id == "none"`) and exploratory `simulate-user`.
   - Enforce `snapshot_qa_readonly_workspace()` (`0` code hot-patching during QA), **Decision-1 Visual QA & Hinge 2 (`iwish eval-rubric visual-qa` + `iwish eval-rubric hinge --hinge-stage live_outcome`)** evaluating real screenshots/keyframes + `simulate-user` + `skipped_skills` (`false_skip` fails `G-SIM-REQUIRED`), `G-FE-SURFACE-PARITY`, `G-QA-01..09`, HAR `page.route()` anti-spoof, nested i18n keys, and schema parity. Never mask `console_errors_count > 0` or mocked APIs as live E2E.
   - **Opt-In Security Verification:** When `iwish-bughunter` is installed/enabled, run `/bughunter` (`defensive` default; `authorized-pentest` requires HITL SOW + `bh_scope_validate`) before PR sign-off (`0ms` skip when uninstalled).
   - **Opt-In `REA -> BLA` Pre-Release Exposure Gate:** Run `iwish ops release-exposure --dry-run` for shippable client artifacts (`app.asar`/Electron/APK/WASM) to catch leaked `.map` files, secrets, or insecure fuses before `BLA` hardening (enforces automatic `NOT_WARRANTED` skip on server-only APIs/SaaS).
3. **Node 2 (`qa_decision_pr_gate_and_ssot_closeout` — Stage 5B Sign-Off & Hub Promotion):**
   - Verify Derived Visual parity (`viz-spec` & `preview-fe` via `iwish viz verify --all --strict-browser`), confirm human sign-off (`qa.accept_or_reject` `/approve-qa` vs `/reject-qa` via `Unified Inline Ask` with `(Recommended)` first and `"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt"` / `"Pause so I can read the detailed file first"`), then run **`iwish qa closeout --id <story_id> --approved`** followed by `iwish sync --from-code --promote-completed` (unless `defer_hub_promotion: true`).
   - **Opt-In ARTEX Staging Hook:** When `.iwish/artex.yaml` exists with `enabled: true` and `hook_points.staging: true`, hand off to `/artex-verify` (`trigger_point=staging`) before sign-off (`0ms` skip when disabled).
4. **Node 3 (`pr_delivery_subflow_handoff` — Conditional `subflow_ref: devops-ci`):**
   - Unless `skip_pr_creation: true` inside a parent Epic wave, delegate 6-level `pr_github_gate` to `devops-ci` / `babysit-pr`.

## 3. Point-of-Need References
- [Anti-Mock Browser QA Gates, 7-Day Media Janitor, Causal PENDING_BLOCKED DAG & 6-Level PR Gate Rubric](references/anti-mock-browser-qa-and-pr-gate-rubric.md)
