---
name: self-evolve
version: "2.10.0"
category: capability-governance
binds_flow: context-catalog-and-async-evolve
control_mode: outer_wall_free_loop
default_hitl_profile: autonomous
description: "Runs branch-isolated structural evolution from telemetry and eval-skill audits into skill, gate, and tool deltas. Use when evolving I-Wish. For single lessons use reflect."
use_when:
  - "User runs `/self-evolve` or `iwish evolve check-trigger` fires after recurring friction (`hit_count >= 3`, `severity >= 4`, or `scratch_scripts >= 2`)"
  - "Upgrading capabilities on an isolated branch using the 5-Rung Structural Correction Ladder (`pstack/correct`), 7-Target matrix, `H1 ReHarness` (`--reharness`), or `--audit-capabilities` (`W #191`)"
do_not_use_when:
  - "Admitting a single experience or story reflection without structural mutation (use `reflect`)"
  - "Authoring or packaging a brand-new skill/tool from scratch (use `skill-architect-and-migrator`)"
  - "Grading a skill read-only without mutating framework files (use `eval-skill`)"
reads_hubs:
  - .iwish/memory/experiences.jsonl
  - .iwish/memory/heuristics.jsonl
  - .iwish/skill-registry.yaml
mutates_hubs:
  - .iwish/memory/heuristics.jsonl
  - .iwish/memory/lessons-ledger.jsonl
  - .iwish/skill-registry.yaml
required_anchors:
  - '[@pattern:SELF-EVOLVE-7-TARGETS]'
provides_contracts:
  - file:.iwish/memory/heuristics.jsonl
  - file:.iwish/skill-registry.yaml
consumes_contracts:
  - file:.iwish/memory/experiences.jsonl
  - file:.iwish/agent-model-routing.yaml
default_tools:
  - "Dual-Surface Plane B tools: `iwish_brief`, `iwish_flow_step`, `iwish_eval_rubric_run`, `iwish_verify_static_check`, `iwish_verify`, `iwish_asset_manage`, `iwish_memory_admit`, `iwish_memory_promote` (Interactive V10 MCP) or `iwish evolve ...`, `iwish asset evolve|promote|deprecate|upgrade`, `iwish upgrade --apply`, `iwish skill compare-lineage`, `iwish skill audit-routing`, `iwish skill sync`, `iwish gate` (Headless CLI)"
  - "Native workspace inspection, surgical `edit_file`, and `iwish test`"
outputs:
  - .iwish/memory/heuristics.jsonl
  - .iwish/memory/lessons-ledger.jsonl
  - .iwish/skill-registry.yaml
composes_skills:
  - eval-skill
  - reflect
references:
  - references/react-pathology-and-7target-rubric.md
---

# Composite Orchestrator: `/self-evolve` (`[@pattern:SELF-EVOLVE-7-TARGETS]`)

## 1. Primary Goal & The 5-Rung Structural Correction Ladder (`pstack/correct`)
Bound to **`.iwish/flows/context-catalog-and-async-evolve.yaml`** (`binds_flow: context-catalog-and-async-evolve`, `default_hitl_profile: autonomous`), `/self-evolve` converts recurring failures (`count >= 2` / `hit_count >= 3` / `severity >= 4` / `H1 ReHarness` `--reharness`) into permanent **structural** fixes on an isolated branch, verified independently by **`eval-skill`**.
- **Wave-Stepped Dispatch (`Pattern 5.3`):** Run `iwish brief self-evolve` to load the active wave into the Turn-Tail Recency Zone, require concise `mode:return-to-caller` receipts (record 1-line `skip_rationale` if skipped; calibrate rubrics via `iwish eval calibrate-rubrics`), and advance via `iwish brief self-evolve --wave next`.
- **5-Rung Structural Correction Priority (Never Jump Straight to Prose Edits!):** Fix recurring failure classes at the highest feasible structural rung: **(1) Architecture / Module Boundary -> (2) Types & Schemas -> (3) Deterministic AST Rule / Watchmen Gate (`PROMOTE_TO_GATE`) -> (4) Behavioral / Regression Test -> (5) Last Resort: Skill Prose (`UPDATE_SKILL`)**.

## 2. Four-Node Evolution Spine & Non-Negotiable Safety Locks
1. **Node 0 (`eval-skill` — Independent Telemetry, Friction & Routing Audit):** Run `eval-skill` (`iwish skill benchmark-routing` + `iwish skill audit-routing` + `Dual-Stream` `W #191` `--audit-capabilities`), run 0-LLM cross-harness telemetry (`iwish forensics telemetry --days 7 --corrections --p75 [--with-decision1] --json`), inspect `.iwish/state/harness-friction.jsonl`, and run `iwish evolve harvest-trace --kpi`. When invoked with `--garden`, run `iwish garden scan --self` / `/garden-repo --self` first to prune stale rules (`verify_check`), unused skills, and prose before adding new rules.
2. **Node 1 (`reflect` — Lesson Admission, Deterministic Induction & ACE Eviction):** Admit verified RCA lessons via `iwish_memory_admit` (setting `deterministic_candidate: true` + `candidate_pathology_id` and attaching an optional read-only `verify_check` predicate whenever repeating `party-mode` / external-CLI defects can be enforced statically in `verify static` / `/audit-360`), cluster duplicates (`iwish evolve deduplicate`), and evict stale rules or rules with `harmful_count > helpful_count`.
3. **Node 2 (`self_evolve_refinement_loop` — Branch-Isolated 7-Target Mutation):** Execute the chosen target (`FIX_OR_UPDATE_TOOL`, `CREATE_TOOL`, `UPDATE_SKILL` including `agents/lenses/*.md` overlays, `CREATE_SKILL`, `UPDATE_TEMPLATE_OR_SCHEMA` including `agent.template.md` & `agent-frontmatter.schema.json`, `PROMOTE_TO_GATE`, `UPDATE_RUNTIME_POLICY`) via `iwish_asset_manage` (`iwish asset evolve|promote|deprecate`), proving the new guard catches the old defect RED->GREEN while preserving the **Immutable Security Lock** (never relax `target_write_allowed: false` or `allow_weaker_fallback: false` on `auditor`/`security`/`sentinel`).
4. **Node 3 (`self_evolve_bounty_gate` — `RubricShield SLPR >= 0.95` & Graduation):** Require `iwish skill compare-lineage <id>` (`SLPR >= 0.95`), `eval-skill` paired lift / routing pass, `iwish test`, `iwish skill sync`, and `iwish gate` (`DEPRECATE_WITH_PROVENANCE_TOMBSTONE` for obsolete skills; 3-way semantic `iwish upgrade --apply` preserves `KEEP_USER_MODIFIED` customizations).

## 3. References (Progressive Disclosure)
- [ReAct Pathology Taxonomy, 7-Target Matrix, `H1 ReHarness` & Dual-Stream `W #191` Rubric](references/react-pathology-and-7target-rubric.md)
