---
name: devops-ci
version: "2.9.0"
category: operations
binds_flow: devops-ci
control_mode: outer_wall_free_loop
default_hitl_profile: milestone
aliases: [ci-cd, canary-deploy]
composes_skills:
  - audit-codebase-drift
  - babysit-pr
description: "Generates SHA-pinned CI workflows, canary gates, and release checks into devops-ci-report.json. Use when releasing or deploying. For PR triage use babysit-pr."
outputs:
  - .iwish/state/devops-ci-report.json
  - .iwish/receipts/latest.devops-ci.receipt.json
references:
  - references/m0-m6-cicd-watchpr-and-canary-rubric.md
---

# Composite DevOps, CI/CD & Release Orchestrator: `/devops-ci` (`M0 .. M6`)

## 1. Primary Goal
Guarantee hardened, supply-chain-pinned CI/CD pipelines, deterministic pull-request readiness, and SLO-gated Canary/Production promotions (`binds_flow: devops-ci`, `default_hitl_profile: milestone`) backed by `DevOpsOpsEngine` (`src/iwish/runtime/devops_ops_engine.py`), operating with **Standalone-First Parity** across `--setup-ci`, `--audit-ci`, `--babysit-pr`, `--deploy-staging`, `--canary`, `--deploy-prod`, and `--rollback`.
- **Wave-Stepped Dispatch (`Pattern 5.3`):** Run `iwish brief devops-ci` to load the active CI/PR/Canary wave into the Turn-Tail Recency Zone, require concise `mode:return-to-caller` worker receipts (record 1-line `skip_rationale` if skipped), and advance fail-closed via `iwish brief devops-ci --wave next`.

## 2. Three-Node Execution Spine (`.iwish/flows/devops-ci.yaml`)

1. **Node 0 (`ci_skeleton_and_supply_chain_audit` — `M0..M2`):**
   - Materialize 4-job `.github/workflows/ci.yml` via `iwish ops scaffold-ci` (`iwish_ops_qa_doctor(sub_action="scaffold_ci")`) or delegate full toolchain/cache bootstrapping to `setup-verification` — enforcing 40-char SHA-pinned actions, `permissions: { contents: read }`, concurrency cancellation, and explicit test + `iwish gate` steps (`G-CI-VERIFICATION-READY`).
   - Run `ToolchainAdapter v2` (`osv-scanner`, `gitleaks`, `ast-grep`, `actionlint`, `knip`) via `iwish ops audit-ci` + `audit-codebase-drift` (`CI-FAKE-GREEN-01`), rejecting `|| true`, `continue-on-error: true`, unpinned `@v*`/`@main` actions, and `pull_request_target` untrusted fork checkouts (`PwnRequest`).

2. **Node 1 (`pr_gate_and_bounded_babysit_pr_loop` — `M4`):**
   - Resolve `dev_execution_bindings.pr_github_gate` (`manual_only | per_story | per_epic_sprint | per_epic | per_roadmap_stream | per_roadmap_wave`), embed the Squash-safe **PR-Body Provenance Footer** (`<!-- iwish-provenance -->` listing `Spec-Anchor:` + `1–3` line `Decision-Summary:` so rationale survives `.iwish/state/` gitignore and Squash & Merge), and delegate live PR monitoring to `babysit-pr` (`iwish ops watch-pr`: Tier-Major precedence, fork filter, `[skip ci]` ban, `<= 3` strike cap, `iwish trail append`).

3. **Node 2 (`canary_slo_and_prod_hotl_gate` — `M5..M6`):**
   - Require `@sha256:` image digests (never `:latest`), block destructive DB resets (`prisma migrate reset` / `dropdb`), step Canary weights (`5% -> 25% -> 50% -> 100%`) against error/latency/FinOps budgets, require `Unified Inline Ask` (`(Recommended)` first + VI/EN pause-to-read + Manual Input) before `100%` Production promotion, and emit `SCHEMA_ROLLBACK_DETECTED` when forward `_prisma_migrations` / `.sql` migrations exist between tags.
   - **Auto-Triggered Standalone ARTEX Hook (`.iwish/artex.yaml` `hook_points.release`):** When `.iwish/artex.yaml` exists with `enabled: true` and `hook_points.release: true` (`release_mode: full_staging`), automatically run `/artex-verify` (`trigger_point=release`) prior to production promotion (pause fail-closed for SOW HITL confirmation; `0ms` skip when absent/disabled).
   - **Opt-In `REA -> BLA` Client Bundle Exposure Gate:** Before releasing Desktop/Mobile/WASM client packages, run `iwish ops release-exposure` (`/rea` inspect -> `BLA` harden -> `/rea` re-verify); server-only API/SaaS deployments cleanly return `NOT_WARRANTED`.

## 3. Point-of-Need References
- [M0–M6 CI/CD, Tier-Major `watch-pr`, Canary SLO & Rollback Veto Rubric](references/m0-m6-cicd-watchpr-and-canary-rubric.md)
