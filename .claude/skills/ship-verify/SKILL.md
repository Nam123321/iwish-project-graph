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
Verify implemented Story/Epic behavior against a live running server or CLI oracle with **strictly read-only access to `src/**` and `specs/**`**, record forensic **`G-QA-01..09` + `G-FE-SURFACE-PARITY`** acceptance evidence, promote verified deltas to Macro Hubs, and hand off PR/CI delivery to `devops-ci`.

- **Git-Zero-Bloat Evidence Split & Single Video Format (`.webm` ONLY):** Capture live video clips strictly in **`.webm`** (`> 10,240` bytes; zero duplicate `.mp4`/`.gif`), auto-purge stale artifacts via `MediaEvidenceJanitor` (`<= 7d` before `/approve-qa`, **`<= post_approve_retention_days` (`3d`) after `/approve-qa`**), keep relative links locally, and ALWAYS include clickable `file://` `media_links` in the final user response so the user can review/comment on screenshots & clips directly.
- **Wave-Stepped Dispatch (`Pattern 5.3`) & `Explain-or-Run`:** Run `iwish brief ship-verify` to load the active QA wave into the Turn-Tail Recency Zone, collect concise `mode:return-to-caller` QA/browser receipts (if skipping `simulate-user` or another composed skill, log a 1-line `skip_rationale` in `skipped_skills`), and advance fail-closed via `iwish brief ship-verify --wave next`.

## 2. Four-Node Execution Spine (`.iwish/flows/ship-verify.yaml`) & Two Primary Pit-of-Success Entrypoints

Use the two unified QA commands instead of stringing low-level plumbing commands together (individual diagnostic subcommands live in the reference rubric below):
- **Verify Phase (`iwish qa run`):** Runs `.iwish/skills/verify-<app>/` freshness pre-check first, then chains `qa-doctor`, Feature Map `v3.0`, `verify-surface-parity` (`G-FE-SURFACE-PARITY`), `compile-scenarios`, `QACrawler --mode exhaustive` (`.webm`, `.har`, recursive `button-crawl-graph.json`), `verify-theme-i18n` (`G-QA-07`), `verify-schema` (`G-QA-09`), `verify-evidence` (`G-QA-01..09`), and dual-compatible acceptance bundling.
- **Closeout Phase (`iwish qa closeout`):** Packages final acceptance evidence, sweeps retention media (`post_approve_retention_days` when `--approved`), and prints the exact SSOT promotion step.
- **Honest Live vs Mocked Classification:** Whenever live backend traffic is absent or `page.route()` intercepts `/api/**`, report **`FE_MOCKED_PREVIEW`** explicitly — NEVER claim `LIVE_E2E PASS`.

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
