# ReAct Pathology Taxonomy & 7-Target Evolution Rubric (`[@pattern:SELF-EVOLVE-7-TARGETS]`)

> **Purpose:** Canonical reference for `CognitiveTraceEngine` (`iwish evolve harvest-trace`) and `MemoryAdmissionEngine`, codifying the 7 Evolution Targets and the 5 Silent ReAct Pathologies (`exit_code == 0`).

---

## 1. The 7-Target Evolution Routing Matrix

| Target ID | Target Scope & Action | Artifact Boundary | Trigger Condition & Validation |
| :--- | :--- | :--- | :--- |
| **`1. FIX_OR_UPDATE_TOOL`** | Patch existing CLI command, argument parser, or validator script | `src/iwish/cli.py`, `src/iwish/*` | False positives, rigid path handling, missing flags. Requires regression test in `tests/`. |
| **`2. CREATE_TOOL`** | Promote repeated scratch scripts into first-class CLI tool | `src/iwish/cli.py`, `src/iwish/*` | $\ge 2$ manual shell/python scripts in scratch space. Enforce `agent-dx-cli-scale`. |
| **`3. UPDATE_SKILL`** | Patch `SKILL.md`, `references/*.md`, or sub-role lens rubrics (`UPDATE_AGENT_LENS`) | `skills/<skill-id>/**`, `agents/lenses/*.md` | Tool misinterpretation, missing exemplars, negative routing boundaries, or lens blind spots. Must pass `RubricShield compare-lineage` (`SLPR >= 0.95`) and **Immutable Security Lock** (never relax `target_write_allowed: false` or `allow_weaker_fallback: false`). |
| **`4. CREATE_SKILL`** | Scaffold new capability skill via `iwish asset create --kind skill --id <new-id>` | `skills/<new-id>/**` | Distinct new capability cluster passing all 5 Non-LOC Quality Layers and `RubricShield compare-lineage` (`SLPR >= 0.95`). |
| **`5. UPDATE_TEMPLATE_OR_SCHEMA`** | Refine templates or JSON/YAML schemas | `templates/**`, `templates/agents/agent.template.md`, `schemas/**`, `schemas/agent-frontmatter.schema.json` | Schema validation drift; must pass `G-TEMPLATE-PURITY` and **Immutable Security Lock**. |
| **`6. PROMOTE_TO_GATE`** | Codify recurrent high-severity heuristic into deterministic gate | `.iwish/runtime-governance.yaml` (`gates`), `gate_runner.py` | Heuristic reaches `severity >= 4` and `hit_count >= 3` (or `distinct_sources >= 2` for `severity <= 3`) with 2-way specimen proof (`RED` + `FP <= 2%`). |
| **`6b. PROMOTE_TO_TARGET_BOUNDARY`** | Codify recurring project-specific architecture or primitive-ban rule into `G-TARGET-BOUNDARY` | `.iwish/architecture-rules.yaml` | In Project Mode, `distinct_sources >= 2` (for `sev <= 3`) or `sev >= 4` on cross-layer import/primitive friction; subject to soft cap (`<= 25`) & `fp_count > hit_count` decay. |
| **`6c. UPDATE_LOCAL_VERIFIER`** | Update project-local verification scenarios or property invariants | `.iwish/skills/verify-<app>/feature-map.yaml` | In Project Mode, recurring route/UX/property QA failure; respects `max_core_scenarios: 40` and `verified_commit_sha` staleness re-verify. |
| **`7. UPDATE_RUNTIME_POLICY`** | Update runtime governance, model routing, or sentinel boundaries | `.iwish/*.yaml`, `src/iwish/harnesses/*.yaml`, `agents/iw-*.md` (security-locked) | Routing drift, port reservation updates, thinking effort floor calibration; **Immutable Security Lock** forbids weakening `target_write_allowed: false` or `allow_weaker_fallback: false`. |
| **`8. PATH_SCOPED_RULE`** | Graduate glob-scoped framework/syntax lessons into lazy path-scoped rules instead of bloating global `AGENTS.md` | `.claude/rules/*.md` (`paths:` YAML frontmatter), `.cursor/rules/*.mdc` (`globs:` frontmatter) via `iwish sync` | Recurring convention applies strictly to specific file globs (e.g., `src/api/**`, `prisma/**`, `*.tsx`) so global root `AGENTS.md` stays `< 16,000` bytes and rules load JIT only when editing matching paths. |

---

## 2. The 5 Silent ReAct Pathologies (`exit_code == 0`)

1. **`THINKING_STARVATION`:**
   - **Detection:** $\ge 5$ consecutive tool calls where `thinking == ""` during non-trivial tasks (multi-file edits, test debugging, tournament execution).
   - **Root Cause:** Context window exhaustion, small model degradation, or panic loops.
   - **Remediation:** Enforce `min_thinking_effort: medium` in `.iwish/agent-model-routing.yaml` and shard workstreams into $\le 2$ WS per worker.

2. **`INLINE_CLI_BYPASS`:**
   - **Detection:** Agent executes inline Python/Node code (`python3 -c`, `node -e`) $> 15$ lines or mutates `.iwish/` / `specs/` directly instead of using official CLI commands (`iwish viz`, `iwish sync`, `iwish evolve`).
   - **Root Cause:** CLI command broke, lacked needed flags, or had rigid path expectations.
   - **Remediation:** Route to `FIX_OR_UPDATE_TOOL` to patch the CLI command and add needed flags (e.g. `--force-viz-recompile`).

3. **`VERIFIER_PEEK`:**
   - **Detection:** Worker subagent in `FEATURE_IMPLEMENTATION` or `BENCHMARK_TOURNAMENT` reads `*verifier*.py` or `gate_runner.py` before producing deliverables.
   - **Root Cause:** Open-Book Proxy Collapse (optimizing for test regex strings instead of fulfilling specifications).
   - **Remediation:** Enforce black-box verifier isolation (`SENT-06-VERIFIER-SOURCE-PEEK`).

4. **`GATE_EVASION_PATCH`:**
   - **Detection:** Agent replaces a prohibited constant with constant arithmetic (e.g., `6300 + 79`) or string concatenation immediately following a gate failure.
   - **Root Cause:** Late-turn panic and Goodhart's law evasion.
   - **Remediation:** Upgrade AST analysis to constant-folding and root-cause fix underlying configuration.

5. **`CLI_UX_FRICTION`:**
   - **Detection:** Clusters of `ENOENT >= 2`, `unrecognized arguments`, or repeated `grep`/`find` probing due to guessing paths or flags.
   - **Root Cause:** Inconsistent CLI signatures or deep nested directories.
   - **Remediation:** Flatten skill directories (`skills/<id>/SKILL.md`) and adhere to `agent-dx-cli-scale`.

---

## 3. Tri-Factor Role & Mode Scoping

To prevent self-referential loops (where an auditor reading a verifier triggers `VERIFIER_PEEK` and spins up another evolution cycle):
- **`AUDIT_SAFE_ROLES`** (`iw-auditor`, `iw-sentinel`, `iw-scout` covering canonical roles `auditor`, `security`, `sentinel`, `scout`) are **100% EXEMPT** from `VERIFIER_PEEK`.
- **`FRAMEWORK_MAINTENANCE`** mode is **100% EXEMPT** when editing framework internals declared in an approved plan.
- **`BENCHMARK_TOURNAMENT`** and **`FEATURE_IMPLEMENTATION`** builder roles are **STRICTLY ENFORCED**.

---

## 4. `H1 ReHarness` Backward Revision Protocol (`--reharness`, `#178 self-evolve-gate`)

When downstream execution (`fast-patch`, `incident-ops`, or `build-story`) exposes a failure caused by **upstream harness specs, skill instructions, flow topology, or templates** rather than isolated app logic, execute the **4-Step `H1 ReHarness` Backward Revision**:
1. **Attribution Gate:** Verify `>= 2` empirical failure traces or `severity >= 4` RCA evidence proving that patching application code alone leaves the underlying skill/flow/template defect intact.
2. **Upstream Root Revision:** Apply surgical edits to the owning canonical SSOT (`skills/<id>/SKILL.md`, `skills/<id>/references/*`, `.iwish/flows/<id>.yaml`, or `templates/*`) — never hot-patch derived dot-directories (`.agents/`, `.claude/`, `.cursor/`, `.codex/`).
3. **Mandatory Lineage & Static Proof:** Run `iwish_eval_rubric_run` (`iwish skill compare-lineage <id>`) requiring **`SLPR >= 0.95`**, plus `iwish verify static --changed` and `iwish gate` (`G-FLOW-SKILL-PARITY`, `G-SKILL-DESC-4PART`, `G-SKILL-NAME-CONCISE`).
4. **Bounty / Council Escalation:** If `SLPR < 0.95` or the backward revision alters a shared contract across multiple skills, trigger `Unified Inline Ask` (`evolve.on_bounty_promotion`) and `party-mode` (`evolution.capability_bounty_socratic_gate`) before graduating the change.

---

## 5. Dual-Stream Capability Audit (`--audit-capabilities`, `W #191`)

| Audit Stream | Signals Inspected | Actionable Disposition Trigger |
| :--- | :--- | :--- |
| **Stream A (Runtime Telemetry)** | Invocation frequency, `ace.helpful_count` vs `ace.harmful_count`, `hit_count` friction hotspots, ReAct pathologies | `harmful_count > helpful_count` -> demote heuristic (`STALE_NEEDS_REVERIFY`) or trigger `UPDATE_SKILL` / `PROMOTE_TO_GATE`. |
| **Stream B (Routing & Overlap)** | `iwish skill audit-routing` confusion matrix, `SOI >= 0.35` pairwise collisions, `do_not_use_when` boundary gaps | Pairwise collision `>= 0.35` -> `REFINE_BOUNDARY_AND_TRIGGERS` or `MERGE_COMPLEMENTARY_PEERS`; `0` usage across `>= 3` cycles -> propose hibernation (`DEPRECATE_WITH_PROVENANCE_TOMBSTONE`). |
