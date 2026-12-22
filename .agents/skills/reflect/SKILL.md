---
name: reflect
version: "2.9.0"
aliases:
  - admit-memory
  - retro
  - retrospective
  - memory-admission
category: capability-governance
description: "Scores operational lessons, reflections, and epic retros into .iwish/memory/ artifacts. Use when persisting lessons. For evolution use self-evolve."
triggers:
  - /reflect
  - /retro
  - /retrospective
  - /admit-memory
use_when:
  - "Reflecting at Story/Epic closeout or scoring an operational experience, RCA lesson, or harness discovery into `.iwish/memory/{experiences,heuristics,lessons-ledger}.jsonl`"
  - "Running automated retrospective analysis across sprint outcomes, defect ledgers, and KPI telemetry (`harvest-trace --kpi`) before routing candidates to `self-evolve`"
do_not_use_when:
  - "Executing full 7-target framework capability mutation loops across skills, gates, or tools (use `self-evolve`)"
  - "Assembling 5-slot CGC JIT context bundles from already-admitted heuristics (use `slice-cgc`)"
  - "Appending or auditing append-only runtime decisions in `decisions.tsv` (use `audit-trail`)"
reads_hubs:
  - .iwish/memory/experiences.jsonl
  - .iwish/memory/heuristics.jsonl
  - .iwish/runtime-governance.yaml
mutates_hubs:
  - .iwish/memory/experiences.jsonl
  - .iwish/memory/heuristics.jsonl
  - .iwish/memory/lessons-ledger.jsonl
required_anchors:
  - '[@pattern:SELF-EVOLVE-7-TARGETS]'
provides_contracts:
  - file:.iwish/memory/experiences.jsonl
  - file:.iwish/memory/heuristics.jsonl
  - file:.iwish/memory/lessons-ledger.jsonl
consumes_contracts: []
default_tools:
  - "Dual-Surface Plane B tools: `iwish_memory_admit`, `iwish_memory_promote`, `iwish_verify`, `iwish_verify_gates_run` (Interactive MCP) or `iwish evolve admit|admit-lesson|check-trigger|harvest-trace|deduplicate`, `iwish gate` (Headless CLI)"
  - "Native workspace read and inspection tools (`read_file` / `Read`, `rg`)"
outputs:
  - .iwish/memory/experiences.jsonl
  - .iwish/memory/heuristics.jsonl
  - .iwish/memory/lessons-ledger.jsonl
  - .iwish/state/epics/retrospective.md
---

# `reflect` — Story/Epic Reflection, Retrospective & 8-Dimension Memory Admission (`[@pattern:SELF-EVOLVE-7-TARGETS]`)

> Absorbs the legacy `admit-memory` admission governor and `/retrospective` ceremony into one standalone reflection + scoring skill (`aliases: [admit-memory, retro, retrospective, memory-admission]`).

## 1. Reflection & Lifecycle Architecture
- **Episodic & Heuristic Memory (`.iwish/memory/`):** Records concrete RCA findings, HITL decisions, Story/Epic reflections, and harness discoveries into `experiences.jsonl`, `heuristics.jsonl`, and `lessons-ledger.jsonl` for CGC Slot 4 (`slice-cgc`) and `self-evolve`.
- **Standalone Reflection Modes (`story` | `epic-retro` | `incident` | `admit`):**
  1. **Story / `/approve-qa` / `/reject-qa` Reflection:** Captures clean delivery heuristics, QA defect root causes (`qa-defects-ledger.json`), and cognitive trace KPIs (`src_peeks`, `cli_syntax_errs`, `hook_denies`, `defect_recall`) via `iwish evolve harvest-trace --kpi` + `iwish evolve admit-lesson`.
  2. **Epic Retrospective (`build-epic` Node 3 / `/retro`):** Distills cross-sprint blockers, merge conflicts, and test gaps into `.iwish/state/epics/<epic_id>/retrospective.md`, flags recurring patterns (`hit_count >= 3`) for `PROMOTE_TO_GATE`, and forwards `self_evolve_check` triggers to `/self-evolve`.
  3. **3-Layer Knowledge Connection:** Links project heuristics (L3 `.iwish/memory/`), `~/.iwish/memory/` cross-project stack tags (L2), and L1 portable `templates/portable-memory/records.jsonl` + curated references via `iwish_discover(kind="reference")` / `iwish://references/*` (plus project `specs/_index/library.yaml` if initialized) through CGC Slot 4 without orphaned memory silos.
- **Lifecycle Transitions (`ACTIVE | STALE_NEEDS_REVERIFY | SUPERSEDED`):** Scores >= `0.80` (`>= 8.0/10` or `severity >= 4`) become `ACTIVE`; drifted SHA-256 or `confidence < 0.50` / `harmful_count > helpful_count` demotes to `STALE_NEEDS_REVERIFY`; promoted gates or replaced rules transition to `SUPERSEDED`.

## 2. Mandatory Pre-Write PII/Secret Redaction & 8-Dimension Floor
1. **Strict Secret & PII Scrubbing First:** Never write raw traces, API keys (`sk-*`, `AIza*`, `ghp_*`, `xox*`), JWTs, DB URLs, cookies, or PII directly to `.iwish/memory/*.jsonl`. Always parse traces via `harvest-trace` and apply `redact_secrets_from_state()`.
2. **8-Dimension Admission Floor (`>= 0.80`):** Evaluate every candidate on `severity`, `reproducibility`, `generalizability`, `root_cause_clarity`, `actionability`, `non_redundancy`, `safety_impact`, and `verification_evidence` (see [Admission Scoring Rubric, PII Redaction & Lifecycle Governance](references/admission-scoring-rubric.md)).
3. **3+1 Scope Graduation & Deterministic Rule Induction:** Route validated heuristics up the graduation ladder (`Heuristic -> AST Gate -> CLI/Python Tool -> Skill`), mark repeating defect classes discovered by `party-mode` or configured external CLIs with `deterministic_candidate: true` (+ `candidate_pathology_id`) inside `.iwish/memory/lessons-ledger.jsonl`, and trigger `iwish evolve check-trigger --auto-ingest` whenever `hit_count >= 3`.

## 3. Atomic Persistence, Unified Inline Ask & Verification
- Persist under `exclusive_file_lock` + atomic `.jsonl.tmp` replace (`iwish evolve deduplicate` on convergence).
- Escalate supersession or gate-promotion conflicts via `Unified Inline Ask` (`(Recommended)` first, `"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt"` / `"Pause so I can read the detailed file first"`, and Manual Input).
- Reference: [Admission Scoring Rubric, PII Redaction & Lifecycle Governance](references/admission-scoring-rubric.md)
