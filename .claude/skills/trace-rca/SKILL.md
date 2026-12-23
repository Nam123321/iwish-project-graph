---
name: trace-rca
version: "2.10.0"
category: quality-and-verification
binds_flow: execution-forensics
control_mode: read_only_ephemeral
default_hitl_profile: autonomous
aliases:
  - forensics
  - rca-trace
  - tracelog
  - react-rca
  - reasoning-rca
  - trace-audit
composes_skills:
  - audit-trail
  - why
  - interrogate
  - reflect
description: "Investigates agent tracelogs, ReAct drift, hook denies, and subagent bypasses via 5-Whys and M4 proofs into RCA reports. Use when auditing failed runs or reasoning drift. For code bugfixes use fix-bug."
triggers:
  - /trace-rca
  - phan tich tracelog ReAct reasoning root cause bypass
  - analyze tracelog react reasoning drift hook deny bypass
  - audit why agent drifted from primary goal or skipped skills
use_when:
  - "Investigating agent tracelog, ReAct reasoning trace, multi-subagent execution, primary goal drift, skill/tool bypass, or repeated hook denies (`[IWISH-HOOK-DENY]`)"
  - "Running post-wave or on-demand Execution & ReAct Forensics (Causal Chain, Blameless 5-Whys, Chesterton's Fence `why`, empirical `M4` repro via `interrogate`, and 5-Rung remediation brief)"
  - "Truy vết vì sao agent hoặc subagent lệch mục tiêu gốc (`lệch mục tiêu`), bỏ sót skill/tool (`bỏ sót skill/tool`), bị hook chặn nhầm, hoặc lặp lỗi"
do_not_use_when:
  - "Fixing functional product code bugs or stack traces without workflow/ReAct execution drift (use fix-bug)"
  - "Triaging live staging or production outages and rollback vetoes (use incident-ops)"
  - "Reviewing code diffs or 7-pillar PR readiness before merge (use audit-360 or code-review)"
provides_contracts:
  - file:.iwish/state/forensics/latest-rca-report.json
  - file:.iwish/state/forensics/rca-ledger.json
outputs:
  - .iwish/state/forensics/latest-rca-report.json
  - .iwish/state/forensics/rca-ledger.json
  - .iwish/state/forensics/evolution-brief.md
consumes_contracts:
  - file:iwish.config.yaml
  - file:specs/index.yaml
default_tools:
  - "Dual-Surface Plane B tools: `iwish_memory_admit(action=\"forensics_pack\")` (legacy alias `iwish_memory_evolve`), `iwish_verify`, `iwish_discover` (Interactive V10 MCP) or `iwish forensics pack --check-anomaly --scope-key <flow_id> --json`, `iwish brief trace-rca`, `iwish trail append`, `iwish evolve admit-lesson`, `iwish gate` (Headless CLI)"
  - "Independent `iw-auditor` inspection (`target_write_allowed: false` in Wave 1), `read_file`, and `ask_question` (`Unified Inline Ask`)"
references:
  - references/causal-rca-and-epistemic-rubric.md
---

# Independent Execution & ReAct Forensics (`/trace-rca`)

## 1. Primary Goal & Mandatory Transparency Contracts
Serve as an **independent (`iw-auditor`) Execution & ReAct Forensics investigator** (`binds_flow: execution-forensics`, `default_hitl_profile: autonomous`) that uncovers why an agent or subagent tree drifted from its primary goal, bypassed skills/tools, hit hook friction, or looped on failures — converting verified findings into structural **5-Rung** improvements without mutating product source code.
- **Consult Canonical Protocol:** Follow [causal-rca-and-epistemic-rubric.md](references/causal-rca-and-epistemic-rubric.md) alongside `iwish://protocol/causal-rca-protocol.md` (`src/iwish/protocol/causal-rca-protocol.md`).
- **Event-Driven Gate (`0ms` Clean Skip):** Small/clean runs (`CS <= 2`, zero hook denies/retries/delta/sentinel alerts) skip with `0` LLM tokens via `iwish forensics pack --check-anomaly --json`.
- **Mandatory Banner 1 — Graceful Degradation (`evidence_mode == degraded_fallback`):** Whenever Plane B returns `evidence_mode: degraded_fallback` (missing or corrupt native transcripts), MUST prominently disclose at the top of the report which transcript sources failed/were missing and which fallback sources (`sentinel-stream.jsonl`, `decisions.tsv`, `hook-signals.jsonl`, `git_diff`, `receipts`) were used.
- **Mandatory Banner 2 — CoT Blind Spot (`reasoning_visibility != visible`):** Whenever `reasoning_visibility` is `hidden_or_absent` or `partial`, MUST explicitly highlight to the user that hidden internal reasoning tokens are unavailable and only external observable actions (tool calls, CLI outputs, artifact deltas) were audited.
- **Mandatory Epistemic Tags (`[FACT]` vs `[HYPOTHESIS]`):** Label EVERY directly cited log/diff/signal/repro observation as `[FACT]` and EVERY inferred explanation (especially when reasoning tokens are hidden) as `[HYPOTHESIS]`.
- **Wave-Stepped Dispatch (`Pattern 5.3`):** Run `iwish brief trace-rca` at entry, require concise `mode:return-to-caller` worker receipts (record 1-line `skip_rationale` if skipped), and advance fail-closed via `iwish brief trace-rca --wave next` (`--close` when done).

## 2. Three-Wave Execution Spine (`.iwish/flows/execution-forensics.yaml`)
1. **Wave 0 (`forensics_evidence_pack` — `0`-Token Plane B Cross-Harness Packager):**
   - Run `iwish forensics pack --json` (and optionally `iwish forensics telemetry --days 7 --corrections --p75 --json` to inspect 9-language user corrections, `p50/p75/p90` subagent budgets, and optional `--with-decision1` full-turn shadow diff) to collect workspace-jailed parent + child transcripts, `evidence_mode`, `reasoning_visibility`, `user_disclosure_banners`, and `trace_fingerprint_sha256`.
   - If invoked automatically by a trigger gate and `should_run_trace_rca == false`, stop cleanly with `0` LLM cost.
2. **Wave 1 (`independent_causal_rca_wave` — Independent `iw-auditor`, Read-Only):**
   - Inspect `.iwish/state/forensics/evidence-pack.json` from a clean `iw-auditor` context (`target_write_allowed: false`, `allow_weaker_fallback: false`), calibrating inspection tool-call/word depth from empirical `p75` caps when available.
   - Build the **Goal-vs-Artifact Delta**, trace the **Causal Chain (`A -> B -> C -> Failure`) + Blameless 5-Whys**, classify root causes across the **5 Layers** (`Tool/CLI Bug`, `Hook/Sentinel False-Positive`, `Missing Deterministic Gate`, `Skill/Flow Ambiguity`, `Context/Model Drift`), invoke `why` when existing guards/rules are suspect, and invoke `interrogate` (`M4`) to empirically prove suspected tool/hook bugs.
3. **Wave 2 (`forensics_closure_and_brief` — `audit-trail`, `reflect` & Claim Ledger):**
   - Log high-signal causal decisions to `.iwish/state/decisions.tsv` (`audit-trail` / `iwish trail append`), admit validated `[FACT]`-backed lessons via `reflect` (`iwish evolve admit-lesson`), emit `.iwish/state/forensics/latest-rca-report.json` + optional `.iwish/state/forensics/evolution-brief.md` (recommending Rung 1–4 fixes for `/self-evolve`), and claim the fingerprint in `.iwish/state/forensics/rca-ledger.json` (`iwish forensics pack --claim --scope-key <flow_id>`). Never invoke `/self-evolve` as a nested subflow.

## 3. References (Progressive Disclosure)
- [Causal RCA, 5-Layer Taxonomy & Epistemic Transparency Rubric](references/causal-rca-and-epistemic-rubric.md)
