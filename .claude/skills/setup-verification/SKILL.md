---
name: setup-verification
version: "2.9.0"
aliases:
  - verify-setup
category: operations
binds_flow: setup-verification
control_mode: outer_wall_free_loop
default_hitl_profile: milestone
composes_skills:
  - worktree
  - run-eval-suite
  - devops-ci
description: "Generates verification toolchains, CI specs, and caches into .github/workflows/ artifacts. Use when setting up repo CI. For merges use devops-ci."
triggers:
  - /setup-verification
  - /verify-setup
  - bootstrap ci and verification toolchain
use_when:
  - "Onboarding a repo or fixing empty/missing CI, security scanners, adversarial overlays, E2E runners, or worktree build caches before coding or `/babysit-pr`"
  - "Reconciling stack drift (`--reconcile`) when repo dependencies or languages change"
do_not_use_when:
  - "Polling an already-configured PR's remote CI checks (use `babysit-pr`)"
  - "Deploying to Staging/Canary/Prod (use `devops-ci`)"
reads_hubs:
  - iwish.config.yaml
  - .iwish/stack-profile.yaml
  - .iwish/adversarial-profile.yaml
mutates_hubs:
  - .iwish/stack-profile.yaml
  - .iwish/adversarial-profile.yaml
default_tools:
  - "Dual-Surface Plane B tools: `iwish_ops_qa_doctor(sub_action=\"scaffold_ci\")`, `iwish_verify_static_check`, `iwish_verify` (Interactive MCP) or `iwish ops scaffold-ci`, `iwish verify static`, `iwish consult`, `iwish gate` (Headless CLI)"
  - "Native stack probe & file tools (`read_file`, `edit_file`, `rg`, package/lockfile inspection)"
provides_contracts:
  - file:.github/workflows/ci.yml
  - file:.iwish/stack-profile.yaml
  - file:.iwish/adversarial-profile.yaml
  - file:.iwish/qa-runtime.yaml
consumes_contracts:
  - file:iwish.config.yaml
outputs:
  - .github/workflows/ci.yml
  - .iwish/stack-profile.yaml
  - .iwish/adversarial-profile.yaml
  - .iwish/state/devops-ci-report.json
---

# Composite Verification Stack & CI Bootstrapper: `/setup-verification` (`verify-setup`)

## 1. Primary Goal
Ensure every repo (empty greenfield or multi-stack brownfield) has real local & GitHub verification infrastructure before development or PRs (`binds_flow: setup-verification`, `default_hitl_profile: milestone`), eliminating "empty GitHub repo = meaningless green CI" while blocking fake-green bypasses (`G-CI-VERIFICATION-READY` Gate 69).
- **Wave-Stepped Dispatch (`Pattern 5.3`):** Run `iwish brief setup-verification` to load active stack detection, toolchain/cache setup, CI scaffolding, and verification reconciliation waves (concise `mode:return-to-caller` receipts; record 1-line `skip_rationale` if skipped; step via `iwish brief setup-verification --wave next`).

## 2. Four-Node Verification Infrastructure Spine (`.iwish/flows/setup-verification.yaml`)
1. **Node 0 (`stack_fingerprint_and_profile_reconcile`):**
   - Detect project stacks (`python`, `node_ts`, `rust`, `go`, `mobile`, `docker`) from lockfiles/manifests (`--reconcile` refreshes existing profiles), populate `.iwish/stack-profile.yaml` and `.iwish/adversarial-profile.yaml` (`stack_overlays` + `project_custom_rules`), run a **6-Station `harness-audit` diagnostic** (instructions minimalism, hook latency, MCP hygiene, mount parity, rule scoping, and CI parity; pruning redundant instruction bloat), and record initial baseline via `iwish trail append`.
2. **Node 1 (`toolchain_scanners_and_worktree_cache`):**
   - Probe elevated static/security tools (`ToolchainAdapter v2`: `osv-scanner`, `gitleaks`, `ast-grep`, `actionlint`, `knip`, plus delegated ecosystem anti-slop tools: `oxlint` with `@cloudflare/oxlint-config` for JS/TS, `tach` for Python module boundaries, `squawk` for zero-downtime Postgres migration linting, and stack linters/typecheckers such as `ruff`) via `iwish verify static --changed` and inspect active Host MCP/Plugin slots (including `notebooklm-mcp` for `/absorb-book` Type C book intake) via `iwish harness inventory` without hard-crashing on missing optional binaries (honestly log `degraded_inputs`).
   - Optionally run an empirical read-only 8-area readiness audit (`iwish ops readiness-audit [--scope <dir>] [--run-timings]`) to gather `git log` churn hotspots and measured check timings, and scaffold a project-local SHA-stamped verifier (`iwish ops scaffold-verifier --app <slug>`) inside `.iwish/skills/verify-<app>/` paired with `.iwish/qa-runtime.yaml` (`iwish qa init-runtime`; for external Payment/Auth/Email/local-bridge integrations, declare isolated localhost DTU twins with `role: stub` + `replaces_external: [...]` on a dedicated non-app port so frontend + backend run real HTTP calls without `page.route()` spoofing), opt-in `.iwish/architecture-rules.yaml` (starter template: `templates/runtime/architecture-rules.example.yaml` for `G-TARGET-BOUNDARY`), and `iwish ops qa-crawl --mode property`.
   - Configure isolated build caches via `worktree` (`CARGO_TARGET_DIR` / `sccache` for Rust, shared cache dir safety for JS/Python, E2E Playwright/Chrome harness checks, and `eval_policy` runner wiring for `run-eval-suite`).
3. **Node 2 (`four_job_walking_skeleton_ci_setup`):**
   - Scaffold `.github/workflows/ci.yml` via `iwish ops scaffold-ci` (`build-lint-unit`, `security-supply-chain`, `e2e-and-contracts`, `iwish-gates`) with `permissions: { contents: read }`, SHA-pinned 40-char actions, concurrency cancellation, and **0** `|| true` / `continue-on-error: true` / `@main` escapes (always consult via `Unified Inline Ask` before overwriting existing custom CI).
4. **Node 3 (`gate_69_readiness_and_trail_record`):**
   - Run `iwish ops audit-ci` + `iwish gate` verifying Gate 69 (`G-CI-VERIFICATION-READY`) passes, write `.iwish/state/devops-ci-report.json`, and record completion via `audit-trail` (`iwish trail append`).
