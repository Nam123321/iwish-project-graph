# M0–M6 CI/CD Walking Skeleton, Tier-Major `2-Strike watch-pr`, Canary SLO & Rollback Veto Rubric

## 1. Maturity Ladder (`M0 .. M6`)
| Milestone | Gate / Capability | Deterministic Plane B Enforcement |
| :--- | :--- | :--- |
| **`M0` Walking Skeleton** | `.github/workflows/ci.yml` present from Day 1 with deterministic test + `iwish gate` | `DevOpsOpsEngine.generate_walking_skeleton_ci()` |
| **`M1` Supply-Chain Pinning** | 40-char commit SHA on every external `uses: owner/repo@<sha>`, `permissions: { contents: read }` | `DevOpsOpsEngine.audit_ci_workflows()` |
| **`M2` Zero Fake-Green CI** | Forbid `\|\| true`, `continue-on-error: true`, `[skip ci]`, and `pull_request_target` fork checkouts (`PwnRequest`) | `CI-FAKE-GREEN-01` + `audit_ci_workflows()` |
| **`M3` Hermetic Ephemeral Services** | Dynamic localhost port leases (`PortManager`) outside prohibited ports; zero shared mutable dev DBs | `G-ZERO-LEAK` + `PortManager.assign_worktree_bundle()` |
| **`M4` 6-Level PR Gate & `watch-pr`** | Honors `pr_github_gate.checkpoint_rule` + Tier-Major exit codes `0/2/3/4/5/6` + `max_strikes = 2` | `evaluate_pr_gate()` + `evaluate_watch_pr_state()` |
| **`M5` Progressive Canary & FinOps** | `@sha256:` image digest + `5% -> 25% -> 50% -> 100%` gated on 5xx, p99 latency, and `workload-economics-validator` unit cost + CWV (`LCP <= 2.5s`, `INP <= 200ms`, `CLS <= 0.1`) | `evaluate_canary_rollout()` |
| **`M6` Production HOTL, Rollback & `--setup-monitoring`** | Non-bypassable Human-on-the-Loop approval before `100%` Prod + `SCHEMA_ROLLBACK_DETECTED` veto on `_prisma_migrations` + PII-safe RED/USE `/metrics` (`--setup-monitoring`) | `check_rollback_safety()` + `prisma-environment-guardian` |

---

## 2. Tier-Major `watch-pr` Exit Code Contract (`--babysit-pr`)
When monitoring a single PR or stacked PR chain, always resolve higher-priority structural blockers across the entire stack before spending tokens fixing lower-tier noise:
1. **`Exit 2` (`MERGE_CONFLICTS`):** Escalate or rebase cleanly without dropping migrations or lockfiles.
2. **`Exit 3` (`UNRESOLVED_REVIEW_THREADS`):** Address actionable review threads; post replies strictly via `DevOpsOpsEngine.build_safe_gh_api_reply_payload()` (`gh api ... --input -`) to prevent backtick/quote shell injection.
3. **`Exit 4` (`FAILING_CI_CHECKS`):** Inspect redacted failure logs (`redact_secrets_from_state`), apply minimal root-cause fix (`<= 2` strikes; zero `[skip ci]`). Exempt pending human `"Code Review Gate"` status checks from failure loops.
4. **`Exit 5` (`CI_PENDING / STRIKE_LIMIT`):** Wait via non-polling schedule or escalate to user via `Unified Inline Ask` once `strike_count >= 2`.
5. **`Exit 6` (`MERGE_GATE_BLOCKED`):** All automated checks green; awaiting human reviewer approval or branch-protection merge gate.
6. **`Exit 0` (`READY`):** Clean mergeable state, zero unresolved threads, all required CI checks green.

---

## 3. Fork-Spoof & Rebase Patch-ID Continuity
- **Cross-Repo Fork Filter (`!isCrossRepository`):** Never allow an untrusted fork PR whose branch name collides with an internal stack branch to inject commits into `watch-pr` stack traversal.
- **Rebase Continuity (`compute_git_patch_id`):** Compare `git patch-id --stable` before and after pure rebases so unchanged patch hunks retain prior verification receipts without redundant full re-audits.
