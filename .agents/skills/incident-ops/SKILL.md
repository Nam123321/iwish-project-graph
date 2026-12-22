---
name: incident-ops
version: "2.10.0"
category: operations
binds_flow: incident-ops
control_mode: outer_wall_free_loop
default_hitl_profile: milestone
aliases:
  - incident-response
  - postmortem
  - hotfix-triage
description: "Triages live outages via log dedup, runtime profile forensics, schema-rollback vetoes, and 5-whys post-mortems into incident artifacts. Use when handling live outages. For bug fixes use fix-bug."
use_when:
  - "Deduplicating alert-storm outage logs (`iwish ops dedup-logs`), triaging `.cpuprofile`/JSONL latency hotspots (`iwish ops triage-profile`), and redacting secrets during live `--env staging | prod` incidents"
  - "Enforcing `SCHEMA_ROLLBACK_DETECTED` Hard Veto (`iwish ops rollback-check`), writing blameless 5-Whys post-mortems, and handing verified Hotfix Briefs to `/fix-bug`"
do_not_use_when:
  - "Implementing code bugfixes or `RED -> GREEN` patches after incident containment (use `fix-bug` or `fast-patch`)"
  - "Scaffolding CI/CD pipelines, babysitting PRs, or running scheduled Canary/Prod promotions (use `devops-ci`)"
  - "Performing a comprehensive 7-pillar static/security audit across a repository (use `audit-360`)"
reads_hubs:
  - iwish.config.yaml
  - specs/SECURITY_AND_OPS.md
  - specs/QUALITY_AND_RELEASE.md
  - .iwish/memory/heuristics.jsonl
mutates_hubs: []
required_anchors:
  - '[@hub:SECURITY_AND_OPS]'
  - '[@hub:QUALITY_AND_RELEASE]'
provides_contracts:
  - file:.iwish/state/incidents/latest-postmortem.md
consumes_contracts:
  - file:iwish.config.yaml
default_tools:
  - "Dual-Surface Plane B tools: `iwish_ops_qa_doctor(sub_action=\"dedup_logs\"|\"triage_profile\"|\"rollback_check\")`, `iwish_verify`, `iwish_memory_admit`, `iwish_context_impact` (Interactive V10 MCP) or `iwish ops dedup-logs|triage-profile|rollback-check`, `iwish evolve admit-lesson|check-trigger`, `iwish impact <id>`, `iwish gate` (Headless CLI)"
  - "Native log/profile inspection, git/migration diff inspection, and `ask_question` (`Unified Inline Ask`)"
outputs:
  - .iwish/state/incidents/latest-postmortem.md
composes_skills:
  - reflect
references:
  - references/alert-dedup-and-5whys-postmortem-rubric.md
---

# Composite SRE Incident Orchestrator: `/incident-ops`

## 1. Primary Goal
Stabilize `--env staging | prod` incidents without destructive DB rollbacks or credential leaks (`binds_flow: incident-ops`, `default_hitl_profile: milestone`), producing a PII-redacted 5-Whys post-mortem and reasoning-lesson RCA entry before handing off a bounded Hotfix Brief to **`/fix-bug`** (or `/fast-patch` for `CS <= 2`).
- **Wave-Stepped Dispatch (`Pattern 5.3`):** Run `iwish brief incident-ops` to load the active triage/rollback/postmortem wave into the Turn-Tail Recency Zone, require concise `mode:return-to-caller` receipts (record 1-line `skip_rationale` if skipped), and step fail-closed via `iwish brief incident-ops --wave next`.

## 2. Three-Node Execution Spine (`.iwish/flows/incident-ops.yaml`)
1. **Node 0 (`alert_storm_log_dedup_and_redaction` — Log Dedup, Runtime Forensics & Secret Scrubbing):**
   - Run `iwish_ops_qa_doctor(sub_action="dedup_logs")` (`iwish ops dedup-logs`) to scrub secrets and collapse alert storms into `< 2,000` tokens (`[x400] ErrorSignature`).
   - When `.cpuprofile`, heap, or JSONL trace dumps exist (`pstack/runtime-forensics`), run `iwish_ops_qa_doctor(sub_action="triage_profile", profile_path=...)` (`iwish ops triage-profile --profile <path>`) to extract top-K CPU/latency hotspots (`< 2KB`, secret-scrubbed) without flooding context.
2. **Node 1 (`migration_safe_rollback_veto_gate` — `SCHEMA_ROLLBACK_DETECTED` Hard Veto):**
   - Correlate 5xx/p99 spikes against release tags and run `iwish_ops_qa_doctor(sub_action="rollback_check")` (`iwish ops rollback-check`) across `prisma/migrations/`, `_prisma_migrations`, and `migrations/*.sql`.
   - If forward migrations exist between HEAD and the rollback target, **EMIT HARD VETO `SCHEMA_ROLLBACK_DETECTED`** and escalate via **`Unified Inline Ask`** (`ops.destructive_migration`).
3. **Node 2 (`blameless_5whys_and_lesson_closeout` — Post-Mortem, `reflect` & `/fix-bug` Hotfix Handoff):**
   - Write `.iwish/state/incidents/<inc_id>-postmortem.md` (mirrored to `.iwish/state/incidents/latest-postmortem.md`) with 5 systemic causal layers (`5-Whys`, zero human blame).
   - Persist RCA heuristics via `reflect` (`iwish_memory_admit`), and emit a verified Hotfix Brief (`inc_id`, causal chain `A -> B -> C -> Bug`, redacted reproducer) for **`/fix-bug`** (read-only on `src/**` inside `incident-ops`).

## 3. References (Progressive Disclosure)
- [Alert Storm Dedup, Runtime Forensics, Rollback Veto & 5-Whys Post-Mortem Rubric](references/alert-dedup-and-5whys-postmortem-rubric.md)
- Canonical Causal Kernel & Epistemic Standard: `iwish://protocol/causal-rca-protocol.md` (`[FACT]` vs `[HYPOTHESIS]` tagging; use `/trace-rca` when investigating agent workflow drift)
