---
name: diagnose-system
version: "2.10.0"
aliases: [diagnose, audit-readiness]
category: diagnostics
binds_flow: diagnose-system
control_mode: read_only_ephemeral
default_hitl_profile: milestone
composes_skills:
  - how
  - audit-codebase-drift
  - unknowns
  - garden-repo
  - setup-verification
description: "Runs empirical read-only system diagnostics across readiness, architecture, performance, and reliability into prioritized report artifacts. Use when diagnosing subsystems or agent-readiness. For diff reviews use audit-360; for bugs use fix-bug."
triggers:
  - /diagnose-system
  - /diagnose
  - audit codebase readiness
  - diagnose system bottlenecks
use_when:
  - "Auditing a full repository or specific subsystem (`--scope src/billing`) for AI coding-agent readiness, architecture boundaries, churn hotspots, performance, or reliability"
  - "Deciding which structural checks, types, or feedback loops deliver the highest ROI before writing code, refactoring instructions out of prose, or marking unwarranted formal checks `NOT_WARRANTED`"
do_not_use_when:
  - "Reviewing an active PR diff or uncommitted changes (use `audit-360` or `code-review`)"
  - "Debugging a single failing test or defect root cause (use `fix-bug` or `trace-rca`)"
  - "Tracing a simple codebase symbol call path without system-wide diagnosis (use `how`)"
  - "Generating or writing CI workflows without diagnostic prioritization first (use `setup-verification`)"
  - "Periodic repository pruning of dead code, God files, or bloated AGENTS.md prose (use `garden-repo`)"
reads_hubs:
  - AGENTS.md
  - iwish.config.yaml
  - specs/ARCHITECTURE.md
  - specs/QUALITY_AND_RELEASE.md
mutates_hubs: []
required_anchors:
  - '[@adr:*]'
  - '[@pattern:*]'
default_tools:
  - "Dual-Surface Plane B tools: `iwish_discover`, `iwish_brief`, `iwish_verify`, `iwish_verify_static_check`, `iwish_reference_slice`, `iwish_ops_qa_doctor(sub_action=\"readiness_audit\")` (Interactive MCP) or `iwish brief diagnose-system`, `iwish ops readiness-audit --lens simplicity --self`, `iwish verify static --changed`, `iwish gate --profile project` (Headless CLI)"
  - "Native read-only codebase inspection (`rg`, `read_file`, bounded `git log` churn/fix queries) and `ask_question` for approval before mutations"
provides_contracts:
  - file:.iwish/state/readiness-audit-report.json
consumes_contracts:
  - file:iwish.config.yaml
  - file:.iwish/skill-packs/code-craftsmanship/empirical-systems-diagnosis.md
outputs:
  - .iwish/state/readiness-audit-report.json
---

# Composite Empirical Systems Diagnostician: `/diagnose-system` (`/diagnose`)

## 1. Primary Goal & Empirical Mindset
Apply **Empirical Poka-Yoke Systems Engineering** (Mistake-Proofing, Parse-Don't-Validate, Code Forensics, Risk-Proportional Rigor with a `"Not warranted"` valve, Low-Noise Feedback Loops, and Via Negativa subtraction) strictly **read-only** across an entire repository or targeted subsystem (`--scope <dir>`, `--lens readiness|arch|perf|reliability|simplicity|all`, `--self`) before proposing edits.
- **Wave-Stepped Dispatch (`Pattern 5.3`) & `Explain-or-Run`:** Run `iwish brief diagnose-system` to step through mechanics (`how`), drift + blind-spot discovery (`audit-codebase-drift`, `unknowns`), readiness forensics (`setup-verification`), and human roadmap approval (concise `mode:return-to-caller` receipts; record 1-line `skip_rationale` if skipped; advance via `iwish brief diagnose-system --wave next`).
- **Lazy Mindset Pack (`0` Baseline Tokens):** Pull `.iwish/skill-packs/code-craftsmanship/empirical-systems-diagnosis.md` via `iwish_reference_slice` on entry, alongside [diagnostic lenses & output rubric](references/diagnostic-lenses-and-rubric.md).

## 2. Read-Only 5-Step Diagnostic Workflow (`.iwish/flows/diagnose-system.yaml`)
1. **Boundaries & Privacy First (Strict Read-Only):**
   - Stay inside the workspace: never read `~/` user configs or `.env` secrets (inspect `.env.example` metadata only). Do NOT modify any code until the user approves selected roadmap items.
2. **Wave 0 — Gather Real Evidence & Forensics (`how` + `iwish ops readiness-audit`):**
   - Run `iwish ops readiness-audit [--scope <dir>] [--run-timings] [--lens simplicity] [--self]` to measure stack configs, `git log` churn/fix/revert hotspots, existing `.iwish/architecture-rules.yaml` / `.github/workflows/` gates, actual check timings/line noise, and (with `--lens simplicity`) advisory `C1..C7` Tool Fragmentation & Unhobbling metrics (`advisory_only: true`, never relaxing security invariants).
   - Trace target subsystem module boundaries (`how`) and note **5–8 concrete strengths that already work** so recommendations never duplicate live checks.
3. **Wave 1 — Parallel Drift & Inverse Trust Pyramid Evaluation (`audit-codebase-drift` + `unknowns`):**
   - Evaluate across all 8 areas (`Codebase shape`, `Static analysis`, `Testing`, `Formal verification`, `Runtime correctness`, `Feedback loops`, `Agent instructions` — separating prose to subtract into lint/hooks from stale contradictions and the small judgment core, and `Historical failures`).
   - Explicitly mark unwarranted layers **`NOT_WARRANTED`** with a one-line cost/risk reason instead of inventing busywork.
4. **Wave 2 — Readiness Synthesis (`setup-verification` read-only):**
   - Synthesize concrete recommendations capped to the highest-ROI **8–12 items**, each with exact `file:line`/SHA/command evidence, mistake prevented, concrete tool or boundary rule (`G-TARGET-BOUNDARY`), effort (`< 1h | half-day | 1-2d | > 2d`), and falsifiable `verify_command`, while preserving every surfaced `STOP_BLOCKER` (and calibrate Decision-1 operational rubrics via `iwish eval calibrate-rubrics` when `--self` runs on I-Wish).
5. **Wave 3 — Prioritized Roadmap & Approval Gate (`council_and_hitl_gate`):**
   - Group output into **Quick Wins (`< 1h`)**, **High-Leverage Foundations (`1-2d`)**, and **Defer / Only If Scaling**, and pause via `ask_question` before executing approved items (`iwish ops scaffold-ci --write`, `iwish ops scaffold-verifier`, `/refactor-code`, `/fast-patch`).

## 3. References (Progressive Disclosure)
- [Lenses, 8-Area Rubric & Output Contract](references/diagnostic-lenses-and-rubric.md)
