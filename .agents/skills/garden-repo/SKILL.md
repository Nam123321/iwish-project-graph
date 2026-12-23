---
name: garden-repo
version: "2.10.0"
aliases: [garden]
category: maintenance
binds_flow: garden-repo
control_mode: outer_wall_free_loop
default_hitl_profile: milestone
composes_skills:
  - why
  - refactor-code
description: "Prunes dead code, God files, stale specs, and prose bloat via zero-token scans into gardening plans. Use when pruning repos periodically. For read-only audits use diagnose-system; for single refactors use refactor-code."
triggers:
  - /garden-repo
  - /garden
  - prune dead code and god files
  - repo gardening cleanup
use_when:
  - "Running periodic repo or subsystem gardening (`--mode micro` after stories/epic closeout, `--mode deep` Via Negativa zero-redundancy challenge, or `--self` on I-Wish framework modules)"
  - "Identifying and safely pruning dead private helpers, >1500 LOC God-file churn hotspots, stale scratch/story markers, or bloated AGENTS.md prose with Chesterton's Fence verification"
do_not_use_when:
  - "Running a strictly read-only 8-area agent-readiness or --lens simplicity diagnosis without code mutations (use diagnose-system)"
  - "Executing a behavior-preserving Feathers refactor scoped to one already-identified module or completed Story (use refactor-code)"
  - "Fixing a runtime bug or failing regression test (use fix-bug)"
  - "Running automated structural evolution across framework skills and gates (use self-evolve)"
reads_hubs:
  - AGENTS.md
  - iwish.config.yaml
  - specs/ARCHITECTURE.md
mutates_hubs: []
required_anchors:
  - '[@adr:*]'
  - '[@pattern:*]'
default_tools:
  - "Dual-Surface Plane B tools: `iwish_brief`, `iwish_verify_static_check`, `iwish_verify`, `iwish_ops_qa_doctor(sub_action=\"garden_scan\")` (Interactive MCP) or `iwish garden scan --mode micro|deep --self`, `iwish brief garden-repo`, `iwish verify static --changed`, `iwish gate` (Headless CLI)"
  - "Native codebase tools (`why`, `refactor-code`, `arena`, isolated worktree execution, and test suite)"
provides_contracts:
  - file:.iwish/state/gardening-plan.json
consumes_contracts:
  - file:iwish.config.yaml
outputs:
  - .iwish/state/gardening-plan.json
references:
  - references/gardening-rubric-and-chestertons-fence.md
---

# Periodic Repo & Framework Gardening: `/garden-repo` (`/garden`)

## 1. Primary Goal & Via Negativa Discipline
Execute low-ceremony periodic codebase & spec pruning (`--mode micro | deep`, `--scope <dir>`, `--self`) backed by **zero-token deterministic scanning** (`iwish garden scan`) and **Chesterton's Fence proof gates** (`SAFE_PRUNE` vs `NEEDS_PROOF`), optimizing for *total moving parts eliminated* without losing invariants.
- **Wave-Stepped Dispatch (`Pattern 5.3`) & `Explain-or-Run`:** Run `iwish brief garden-repo` to step through zero-token scan + Chesterton's Fence inspection (`why`), bounded pruning or worktree Via Negativa subtraction (`refactor-code` / `arena`), and independent static + behavioral verification (concise `mode:return-to-caller` receipts; record 1-line `skip_rationale` if skipped; advance via `iwish brief garden-repo --wave next`).

## 2. Three Thin-Node Gardening Modes (`.iwish/flows/garden-repo.yaml`)
1. **Node 1 (`garden_scan` — Zero-Token Detect & Chesterton's Fence Triage):**
   - Run `iwish garden scan [--mode micro|deep] [--scope <dir>] [--self] --summary` to generate `.iwish/state/gardening-plan.json` (plus `stale_rule_candidates` from executable read-only `verify_check` assertions and 0-LLM `unused_skills_30d` / `high_correction_skills` telemetry).
   - Separate deterministic **`SAFE_PRUNE`** candidates from **`NEEDS_PROOF`** candidates (files with safety/fix/RLS/auth git history or active churn), calling `/why` before touching any `NEEDS_PROOF` symbol or God-file.
   - When `project-graph` is available (`project_graph_bridge.available`), optionally enrich target ranking with caller/impact centrality.
2. **Node 2 (`prune_or_arena_worktree` — Execute Pruning Under Behavioral Lock):**
   - **`--mode micro` (End of Epic / Maintenance Cadence):** Remove verified dead helpers, stale scratch entries, stale spec markers, and linter-duplicable `AGENTS.md` prose via `/refactor-code` while keeping invariants intact.
   - **`--mode deep` (Subsystem Via Negativa / Zero-Redundancy Challenge):** Target ONE subsystem in an isolated worktree (`/arena`), challenging candidate branches to eliminate unnecessary layers, wrappers, and indirections while passing 100% of hidden/behavioral tests (measuring net simplification post-hoc).
   - **`--self` (I-Wish Framework Self-Gardening):** Audit skills, flows, gates, and internal God files when invoked directly or from `/self-evolve` Node 0.
3. **Node 3 (`garden_verify_gate` — Human Gate & Outer Verification Walls):**
   - Enforce `iwish verify static --changed --summary`, full unit/behavioral tests, and `iwish gate` before presenting the net-deletion diff & Chesterton's Fence proofs for human sign-off (`milestone_pause`).

## 3. References (Progressive Disclosure)
- [Chesterton's Fence Rubric, Micro vs Deep Modes & Anti-Code-Golf Guardrails](references/gardening-rubric-and-chestertons-fence.md)
