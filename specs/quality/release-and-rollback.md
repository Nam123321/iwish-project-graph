---
id: "spoke:release-and-rollback"
type: "spoke"
hub: "QUALITY_AND_RELEASE.md"
status: "ACTIVE"
summary: "Expand-Contract DB Migration Safety, Progressive Canary Rollout, Quantitative SLO Triggers & <5-Min Rollback Runbook"
applies_when: "Preparing production deployments, reviewing DDL schema migrations, configuring canary stages, or executing incident rollbacks"
tags: ["quality", "release", "rollback", "migrations", "canary", "sre"]
links_to:
  - "[@hub:QUALITY]"
  - "[@spoke:quality-gates]"
---
# 🚀 Release Readiness, Migration Safety & Rollback Runbook (`[@spoke:release-and-rollback]`)

## 1. Pre-Release & Expand-Contract Schema Migration Checklist
- [x] `iwish gate` passes with 0 blockers
- [x] Unit & integration tests pass
- [x] Epic/Story READMEs confirmed
- [x] Stack-synced test suite (`cargo test --workspace`) and production build (`cargo build --release`) pass with `0` regressions
- [x] Database migrations follow **Expand-and-Contract** compatibility (`N-1` running app instances survive new DDL without downtime; destructive column/table drops require `ops.destructive_migration` HITL sign-off)
- [x] All `RPN >= 120` FMEA failure modes have verified automated tests and residual `RPN <= 100`

## 2. Progressive Canary Rollout & Quantitative Rollback Triggers
- **Canary Traffic Progression:** `Stage 1 (5% canary / internal tenants, 15m observation)` -> `Stage 2 (25% traffic, 30m observation)` -> `Stage 3 (100% general availability)`.
- **Automatic Halt & Rollback Triggers:**
  - Gate failure (`iwish gate` exit code != 0) or error-rate regression > threshold.
  - HTTP `5xx` or unhandled worker exception rate `> 1.0%` sustained over `5` minutes
  - Endpoint `p95` latency `> 2.0x` pre-deploy baseline or DB connection pool saturation `> 85%`
  - **Zero-Tolerance Security Trigger (`> 0` events):** Any tenant RLS isolation anomaly, unauthorized `403` bypass, or PII/secret egress alert triggers immediate traffic drain + rollback.

## 3. Deterministic `< 5 Minute` Rollback Runbook
1. **Drain & Revert Compute (`T + 0..2m`):** Shift `100%` load-balancer/router traffic back to immutable previous artifact tag (`N-1`) and pause newly introduced async queue consumers (retaining payloads safely in durable queue/outbox).
2. **Preserve Additive Schema (`T + 2..3m`):** Because Expand-Contract migrations keep `N-1` schema columns readable/writable, **never run destructive down-migrations during live incident recovery**; disable feature flags gating the new code path.
3. **Post-Rollback Verification (`T + 3..5m`):** Verify health probes, synthetic auth/tenant smoke checks, error-rate recovery, and record incident timeline + follow-up FMEA entry.
