# `/incident-ops` AIOps Rubric: Alert Storm Dedup, `_prisma_migrations` Rollback Veto, Blameless 5-Whys & PII-Safe Alerting

> **Purpose:** Reference rubric for `/incident-ops` (`incident-response`, `postmortem`, `hotfix-triage`), combining alert-storm log deduplication, pre-command secret redaction, telemetry-grounded rollback safety (`_prisma_migrations` `SCHEMA_ROLLBACK_DETECTED` Hard Veto), 5-Whys Blameless Post-Mortem, PII-safe security alerting, `reflect` RCA capture, and conditional hotfix handoff to `fast-patch`.

---

## 1. Alert Storm Log Deduplication & Pre-Command Secret Redaction

### 1.1. Alert Storm Log Deduplication
Raw outage logs can flood agent context with thousands of repeated stack traces. Before analyzing root cause:
1. Normalize timestamps, UUIDs, request IDs, and ephemeral memory addresses into canonical placeholders (`<TS>`, `<UUID>`, `<REQ_ID>`).
2. Group identical error signatures into a bounded frequency map:
   - `Signature`: `<ErrorClass>: <NormalizedMessage> @ <Module>:<Line>`
   - `Count`: e.g. `x412`
   - `Window`: `first_seen` .. `last_seen` UTC
   - `Sample Stack`: top `1` representative stack frame cluster per unique signature.

### 1.2. Pre-Command Secret & PII Redaction Gate (Non-Negotiable)
Before loading log dumps into LLM context, writing `.iwish/state/incidents/<inc_id>-postmortem.md`, dispatching Slack/PagerDuty alerts, or calling `reflect`:
- Strip all API keys (`sk-*`, `AIza*`, `ghp_*`, `xox*`), JWTs (`eyJ...`), Bearer headers, PEM private keys, database connection strings (`postgres://user:pass@`), cookies, email addresses, phone numbers, and raw user tokens via `redact_secrets_from_state()` (zero raw credential persistence).

### 1.3. Runtime & Trace Forensics (`pstack/runtime-forensics` & `trace-forensics`)
When outages involve CPU saturation, event-loop stalls, memory leaks, or latency tail spikes:
- Never load raw multi-megabyte `.cpuprofile` or JSONL trace files directly into agent context.
- Run deterministic Plane B triage via `iwish ops triage-profile --profile <path> --top-k 10` (`iwish_ops_qa_doctor(sub_action="triage_profile")`), which summarizes top self-time frames, p95/p99 latency spans, and error bursts in `< 2KB` with full secret redaction.

---

## 2. Telemetry Timeline Correlation & Database Schema Rollback Safeguard

### 2.1. Telemetry-Grounded Tag Selection (No Blind `N-1`)
- Correlate error-rate / latency inflection timestamps against deployment commit SHAs, Canary metrics, and error budgets to identify the last **telemetry-verified healthy tag** — NEVER select `N-1` blindly without verifying that `N-1` itself had clean error/latency baselines.

### 2.2. `_prisma_migrations` Hard Veto (`SCHEMA_ROLLBACK_DETECTED`)
Before delegating any deployment rollback (`ship-verify --rollback`):
1. Diff `prisma/migrations/**` and inspect `_prisma_migrations` (or Alembic/Flyway migration history) between the running release SHA and the candidate rollback SHA.
2. If **any forward database migration** was applied after the target rollback tag:
   - **EMIT HARD VETO `SCHEMA_ROLLBACK_DETECTED` (`exit` / halt immediately).**
   - **NEVER** execute `git revert`, `prisma migrate reset`, or drop columns automatically.
   - Escalate to Human-on-the-Loop via **`Unified Inline Ask`** (`ops.destructive_migration`) presenting safe forward-fix vs expand-and-contract mitigation options (plus pause-to-read option and native free-text input).

---

## 3. Blameless 5-Whys Root-Cause Analysis & PII-Safe Alerting

### 3.1. 5-Whys Blameless Post-Mortem Structure (`.iwish/state/incidents/<inc_id>-postmortem.md`)
Every post-mortem MUST answer `>= 5` causal "Why" layers focusing strictly on systems, invariants, observability, and tooling gaps (zero individual human blame):
1. **Incident Summary & Impact:** `inc_id`, environment (`staging | prod`), blast radius, detection latency (`MTTD`), and mitigation latency (`MTTR`).
2. **Deduplicated Signal Timeline:** UTC chronological sequence of alerts, deploys, and containment actions.
3. **5-Whys Causal Chain (`Why 1` -> `Why 5`):** Trace symptom -> immediate technical trigger -> missing runtime guard -> missing static/CI gate -> systemic process/invariant gap.
4. **Actionable Follow-Ups & `reflect` Admission:** Each action item owns a concrete target (`PROMOTE_TO_GATE`, `UPDATE_SKILL`, `fast-patch` regression test, or monitoring alert) and is admitted via `iwish_memory_admit` (`iwish evolve admit`).

### 3.2. PII-Safe Security & Operational Alerting (`#239`)
- Classify alert severity (`SEV-1 CRITICAL | SEV-2 HIGH | SEV-3 MEDIUM`) with redacted symptom summary, impacted tenant/service count (aggregated counts only, zero PII), active containment status, and runbook link.

---

## 4. Conditional Hotfix Handoff to `/fix-bug` (or `/fast-patch` for `CS <= 2`)
- When code remediation is required after containment + 5-Whys diagnosis, emit a structured **Hotfix Brief** (`inc_id`, verified causal chain `A -> B -> C -> Bug`, redacted reproducer, and affected files/anchors) to **`/fix-bug`** (or `/fast-patch` when `CS <= 2`) so the patch executes under `RED -> GREEN` regression testing, 3-Hop Sibling Sweep, and `iwish verify static --changed`.
