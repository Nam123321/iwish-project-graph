---
name: audit-trail
version: "2.9.0"
aliases: []
category: capability-governance
description: "Logs and audits immutable agent decisions into decisions.tsv ledger artifacts. Use when tracing decisions. For PR CI babysitting use babysit-pr."
triggers:
  - /audit-trail
  - inspect decisions ledger and trail audit
use_when:
  - "Recording append-only Story/Epic/Loop/QA decisions into `.iwish/state/decisions.tsv` or cross-family auditing `Attention` rows after execution"
  - "Verifying TSV schema integrity, formula-injection safety, and decision accountability across parallel agent turns"
do_not_use_when:
  - "Executing pre-merge dual-truth diff reviews across code files (use `code-review`)"
  - "Scoring operational lessons or running sprint retrospectives into `.iwish/memory/` (use `reflect`)"
  - "Polling GitHub PR checks and fixing CI failures (use `babysit-pr`)"
reads_hubs:
  - .iwish/state/decisions.tsv
  - .iwish/runtime-governance.yaml
mutates_hubs: []
default_tools:
  - "Dual-Surface Plane B tools: `iwish trail append|audit`, `iwish_verify` / `iwish_verify_gates_run` (CLI / MCP)"
  - "Native workspace read and cross-family subagent inspection tools (`read_file` / `Read`, `rg`)"
provides_contracts:
  - file:.iwish/state/decisions.tsv
  - file:.iwish/state/scratch/audit-trail-report.json
consumes_contracts: []
outputs:
  - .iwish/state/decisions.tsv
  - .iwish/state/scratch/audit-trail-report.json
---

# `audit-trail` — Append-Only Decision Accountability Ledger & Cross-Family Trail Audit

## 1. Primary Goal
Provide an immutable, tamper-resistant decision ledger at `.iwish/state/decisions.tsv` (`iwish trail append` / `iwish trail audit`) so parallel agents, HITL approvals, loop pivots, and QA rejections remain explainable across turns, and flag any unverified `Attention` decisions for cross-family audit.

## 2. Append-Only TSV Ledger & Cross-Family Audit Protocol
1. **Canonical 7-Column TSV Contract (`decisions.tsv`):**
   - Header: `ts_utc`, `actor_model`, `actor_family`, `scope_id`, `action`, `outcome_status`, `rationale_or_evidence`.
   - Enforce atomic lock + newline-escaped fields and **CSV/TSV Formula-Injection Defense** (prefix leading `=`, `+`, `-`, `@`, `\t`, `\r` with `'`) inside Plane B (`iwish trail append`).
2. **Automatic & Manual Recording Triggers:**
   - Flows/engines (`party`, `hitl`, `review_pack`, `qa_media`, `loop`, `setup-verification`) record critical decisions automatically or via `iwish trail append --actor-model <model> --actor-family <family> --scope <id> --action <action> --status <OK|Attention|Blocked> --rationale "<summary>"`.
3. **Cross-Family `Attention` Audit (`iwish trail audit`):**
   - Inspect `.iwish/state/decisions.tsv` (`iwish trail audit --json`), verify same-family implementers did not self-certify risky `Attention` overrides without independent cross-family review, and emit `.iwish/state/scratch/audit-trail-report.json`.
   - Surface contested `Attention` rows via `Unified Inline Ask` (`(Recommended)` first, `"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt"` / `"Pause so I can read the detailed file first"`, and Manual Input).
