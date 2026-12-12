---
name: babysit-pr
version: "2.9.0"
aliases: []
category: operations
description: "Monitors GitHub PR checks and resolves failures into pr-watch/ report artifacts. Use when babysitting open PRs. For CI setup use setup-verification."
triggers:
  - /babysit-pr
  - watch pr checks and triage ci failures
use_when:
  - "Monitoring an open GitHub PR, reading failing CI check logs, resolving bounded CI/review/conflict blockers (<= 3 strikes), or auditing fork PR safety"
  - "Triaging check failures in Tier-Major order (`MERGE_CONFLICTS -> UNRESOLVED_REVIEW_THREADS -> FAILING_CI_CHECKS -> CI_PENDING -> MERGE_GATE_BLOCKED -> READY`)"
do_not_use_when:
  - "Bootstrapping repository verification tools, ci.yml skeletons, or worktree caches for the first time (use `setup-verification`)"
  - "Executing live Canary/Prod deployments or schema-rollback checks (use `devops-ci`)"
  - "Diagnosing live production telemetry outages (use `incident-ops`)"
reads_hubs:
  - iwish.config.yaml
  - .github/workflows/ci.yml
mutates_hubs: []
default_tools:
  - "Dual-Surface Plane B tools: `iwish ops watch-pr`, `iwish_ops_qa_doctor(sub_action=\"watch_pr\")`, `iwish test`, `iwish gate`"
  - "Native git/gh inspection and scoped edit tools (`gh pr checks`, `git diff`, `read_file`, `edit_file`)"
provides_contracts:
  - file:.iwish/state/pr-watch/latest.json
consumes_contracts:
  - file:.github/workflows/ci.yml
outputs:
  - .iwish/state/pr-watch/latest.json
---

# `babysit-pr` — Bounded Pull Request CI Watchdog & Tier-Major Triage

## 1. Primary Goal
Monitor open pull requests cleanly, diagnose failing CI jobs, unresolved review threads, or merge conflicts in deterministic Tier-Major order, apply minimal bounded fixes (`<= 3` strike cap — NEVER bypassing broken checks or `[skip ci]`), and verify real remote CI exists before signing off PR readiness (`G-CI-VERIFICATION-READY`).

## 2. Bounded Tier-Major `watch-pr` Protocol
1. **Real CI Precondition Check (`G-CI-VERIFICATION-READY`):**
   - Before polling `watch-pr`, verify `.github/workflows/ci.yml` defines real test/lint/security jobs without `|| true`, `continue-on-error: true`, or unpinned `@main`/`@v*` tags. If missing/fake-green, delegate to `setup-verification` first instead of rubber-stamping empty PR checks.
2. **Tier-Major Inspection (`iwish ops watch-pr`):**
   - Run `iwish ops watch-pr --pr-file <path> --strike-count 0` (`Exit 2 MERGE_CONFLICTS -> Exit 3 UNRESOLVED_REVIEW_THREADS -> Exit 4 FAILING_CI_CHECKS -> Exit 5 CI_PENDING -> Exit 6 MERGE_GATE_BLOCKED -> Exit 0 READY`).
   - Block untrusted cross-repository fork PRs (`!isCrossRepository`), preserve review verdicts across clean rebases via `git patch-id --stable`, and forbid `[skip ci]` commit suffixes.
3. **Bounded `<= 3` Strike Auto-Fix Cap & Escalation:**
   - Attempt at most `3` bounded remediation cycles for concrete CI test/lint/type errors (`RED -> GREEN` locally first, then push to PR branch).
   - If the same check fails past strike `3` or hits `MERGE_CONFLICTS` / `UNRESOLVED_REVIEW_THREADS` requiring design judgment, STOP and present `Unified Inline Ask` (`(Recommended)` first, `"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt"` / `"Pause so I can read the detailed file first"`, and Manual Input) with `.iwish/state/pr-watch/latest.json`.
   - Record resolved CI failure root causes in `.iwish/memory/` via `reflect` / `iwish trail append` following `iwish://protocol/causal-rca-protocol.md` (`[FACT]` vs `[HYPOTHESIS]` causal tagging; escalate recurring agent workflow friction to `/trace-rca`).
