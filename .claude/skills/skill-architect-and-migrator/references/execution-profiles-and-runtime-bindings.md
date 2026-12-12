# Reference: SOI/CWI Triage, V10 6-Unit Lineage Audit, Dynamic Binding Modes & Dual-Axis Precedence

## 1. Bottom-Up Intake, Quantitative Overlap & Trigger Testing (`SOI` & `CWI`)
Before authoring or merging any skill or tool, consult `src/iwish/protocol/skill-flow-and-binding-spec.md` (`iwish://protocol/skill-flow-and-binding-spec.md`), inspect physical contents (`SKILL.md`, `references/`, `scripts/`, `tool.yaml`, `platform_native_skills` in `.iwish/skill-registry.yaml`), and run quantitative diagnostics:
- **Quantitative Engine Commands:**
  - `iwish skill analyze-group --group <id>`: Computes **Complexity Weighted Index (`CWI`)**, pairwise **Semantic Overlap Index (`SOI` Jaccard)**, `scripts/` & `modules/` inventory, and `lexical_misplacement_warning`.
  - `iwish skill route --query "<prompt>"` / `iwish_discover`: Tests positive and negative routing queries against the unified L3 > L2 > L1 JIT catalog without colliding with neighbor skills.
- **Scope & Overlap Index (`SOI`) Decision Thresholds:**
  - `SOI < 0.30`: Low overlap -> author a distinct skill cleanly isolated by `use_when` / `do_not_use_when` (default `exposure: jit_only` in `.iwish/bindings.yaml`).
  - `0.30 <= SOI <= 0.75`: Shared sub-boundary -> extend or refactor existing canonical skill.
  - `SOI > 0.75`: High duplication -> reject duplicate skill; consolidate or wrap natively.
  - **Gray Zone (`0.40 <= SOI <= 0.60`) or High Complexity (`CWI >= 0.70`):** Invoke `party-mode` (`evolution.capability_bounty_socratic_gate`) for adversarial review before writing live files.

---

## 2. Canonical V10 Architecture & 6-Unit Packaging Triage

### 2.1. Three-Layer Ontology & 6 Capability Units
- **Plane A — `Cognitive & Orchestration Plane (Native Harness First + Cross-CLI)`:** Host Harness Native Superpowers (`/swarm`, `ccd_session`/`Task(worktree)`, `spawn_agent`, `background_agent`) -> Cross-CLI Delegated Runner -> Plane B Fallback.
- **Plane B — `Thin Deterministic SSOT, Flow-Contract & Gate Kernel`:** Unified JIT Index (`iwish_discover`), Wave-Stepped Turn-Tail Feeder (`iwish_brief`), Composite Verify (`iwish_verify`), Unified Asset Caller (`iwish_asset_call` / `iwish_asset_manage`), Custom Tool Sandbox (`iwish_tool_exec`), Reference Slicer (`iwish_reference_slice`), SSOT Sync (`iwish_sync_ssot`), RubricShield Evaluator (`iwish_eval_rubric_run`), and Memory Lifecycle (`iwish_memory_admit`, `iwish_memory_promote`).
- **6 Capability Units:**
  1. `Atomic Skill` (`skills/<id>/SKILL.md` in Dev Mode or `.iwish/skills/<id>/SKILL.md` / `~/.iwish/skills/<id>/SKILL.md` in Project Mode)
  2. `Composite Skill + Flow` (`binds_flow` + `.iwish/flows/<id>.yaml`)
  3. `Native Tool (tool.yaml)` (conforming to `schemas/tool-manifest.schema.json`, executed via `iwish_tool_exec`)
  4. `Lazy Skill Pack` (`.iwish/skill-packs/`, `baseline_prompt_tokens: 0`)
  5. `4-Level Bindings` (`.iwish/bindings.yaml`, `exposure`, `tier0_priority`, `hitl_flags`, `sentinel_flags`, `rubric_mode`)
  6. `Portable Lesson & Reference` (`schemas/memory-record.v2.schema.json` + H2/H3 byte-offset `references/*.md`)

### 2.2. Branch A / B / C Packaging Standard

| Branch / Type | When to Use | Canonical Target Location | Anti-Pattern Guard |
| :--- | :--- | :--- | :--- |
| **Branch A: Portable Domain Capability Module** | Requires domain reasoning, synthesis, discovery, UX empathy, RE judgment, or adversarial review | `skills/<id>/SKILL.md` (Dev Mode) or `.iwish/skills/` / `~/.iwish/skills/` (Project Mode) + H2/H3 `references/` | Zero `model_tier`, `cognitive_posture`, `role`, `effort`, `min_effort`, `runtime_bindings`, `cli_commands`, `post_hook`, `execution_profile`, `exposure`, `cgc_budget_profile`, or `party_token_budgets` in `SKILL.md` |
| **Branch B: Composable FlowSpec** | Orchestrates multiple skills across waves, loops, and HITL/Council gates | `templates/runtime/flows/<id>.yaml` + `.iwish/flows/` (+ thin composite `SKILL.md` with `binds_flow` + `default_hitl_profile`) | Zero duplicate gate overrides (`rely on hitl_flag`), zero token-budget keys, abstract `topology` + `isolation` on `parallel_wave` |
| **Branch C — `Type C1` (Deterministic Validator / AST Rule / Eval Metric)** | Pure 0-LLM static checks, AST/structural rules, or sandboxed eval metrics | `src/iwish/core/`, `templates/runtime/ast-grep-rules/`, or `eval_policy.metrics` in `runtime-governance.yaml` | Auto-runs inside `iwish_verify_static_check` / `iwish_verify_gates_run` (`iwish_verify`); **ZERO** new MCP tools |
| **Branch C — `Type C2` (Stateful Plane B Action)** | Stateful orchestration, SSOT sync, flow/loop state machine, rubric evaluation, or memory admission | `src/iwish/{state,runtime,sync_engine}/` -> `PlaneBFacade` -> V10 `iwish-mcp` (`PlaneBToolCatalog`) + `cli_schema.py` | Must maintain `PlaneBToolCatalog` + `cli_schema.py` parity (`G-MCP-CLI-PARITY`) |
| **Branch C — `Type C3` (Custom Tool `tool.yaml` or External 3rd-Party MCP)** | Custom repo scripts (`tool.yaml`) or external toolchains (`rea`, `stitch`, `chrome-devtools-mcp`) | `.iwish/tools/<id>/tool.yaml` or `.iwish/tooling-registry.yaml` | Custom scripts use `tool.yaml` (`iwish_tool_exec`); **ZERO** double-MCP wrapping of 3rd-party MCPs |

---

## 3. `1.0 -> 2.7 -> 2.10` (V10) Three-Way Lineage Audit & 7 Curator Dispositions

When creating, merging, or migrating a skill, execute a **Rule Preservation Ledger** (`Logic Parity >= 100%`) across `I-Wish 1.0`, `I-Wish 2.7`, and `V10`:
1. **Inventory Every Legacy Rule:** Extract every analytical rubric, edge-case prompt, formula, script, template, and safety guardrail from all `1.0` fragments and `2.7` skills being consolidated.
2. **Assign One of the 7 Curator Dispositions (`keep | pin | patch | merge | split | archive | rewrite`):** Preserve `>= 100%` domain analytical depth (`SLPR >= 0.95` Zone 1) while offloading deep rubrics to `references/*.md` and retiring obsolete procedural/token-budget boilerplate.
3. **External Benchmark Upgrade:** Search external OSS tools, academic/industry frameworks, and modern agentic patterns for the skill's goal to lift real capability beyond `1.0` and `2.7`.
4. **Intrinsic Scratch/Sandbox & Output Self-Containment Check:** Confirm the skill explicitly documents its scratch staging path (`.iwish/state/scratch/`), canonical output files/anchors, and any domain soft guardrails.
5. **Draft Staging & Lineage for Autonomous Creations:** Skills synthesized autonomously (via `self-evolve` or friction detection) MUST be staged at `.iwish/state/scratch/generated-skills/<id>/` with provenance `lineage` (`parent_id`, `source_refs`, `holdout_result`) and gated by `evolve.on_bounty_promotion` before entering canonical `skills/`.

---

## 4. Dual-Axis Precedence, Dynamic Binding Modes & Execution Profiles (`v2.8.2`)

### 4.1. Dual-Axis Precedence (Semantic Governance vs. Execution Infrastructure)
1. **Axis A — `semantic_governance_precedence`:**
   $$\textbf{Event-Driven (Flow Node / Loop / Runtime Event)} \;\succ\; \textbf{Sparse Skill Default (.iwish/bindings.yaml)} \;\succ\; \textbf{Project Governance / Harness Session (inherit / auto)}$$
2. **Axis B — `execution_infrastructure_precedence`:**
   $$\textbf{Native Harness Superpowers} \;\succ\; \textbf{Cross-CLI Delegated Runner} \;\succ\; \textbf{I-Wish Plane B Fallback}$$
   - On Antigravity 2.0 (`v2.35.1+`, `primary_primitive: swarm` + `invoke_subagent` + `run_workflow` Python VM + `.agents/hooks.json` `PreInvocation`/`PreToolUse`/`Stop` hooks), multi-agent waves dispatch via `invoke_subagent` or `/swarm`, keeping `AGENTS.md` strictly `< 24,000` bytes (`G-AGENTS-MD-BUDGET`) and mapping `Core-5` postures via `topology_role_labels`.
   - On Claude Code (`ccd_session_or_task_worktree` + `.claude/settings.json`), Codex (`spawn_agent_multi_v2` + `.codex/hooks.json`), and Cursor (`background_agent_worktree` + `.cursor/hooks.json`), native worktree/agent primitives and `4/4` lifecycle hooks execute ahead of Cross-CLI or Plane B fallbacks.
   - **Scoped Research Scout Archetype (`scoped_research_scout`):** Empirical research leaves (`market-domain-research`, `competitor-teardown`, `tech-solution-research`, `curate-references`) bind to `scoped_research_scout` (`model_tier: scout`, `role: scout`, `cognitive_posture: GENERATOR`, `scoped_write_globs: ["specs/research/**", "specs/library/**", ".iwish/state/**", ".iwish/receipts/**"]`), preserving `READ_ONLY` safety on `src/**` while authoring deep citations in `specs/research/**`.

### 4.2. Binding Modes, Auto-Derived CGC Budgets & Execution Profiles
- **`binding_mode` (`dynamic_per_request | inherit_session | pinned_archetype`):**
  - Default `dynamic_per_request` evaluates request context via the **3-Tier Decision Cascade (`1. Native Harness Decision Engine -> 2. Google gemini-decision-1 / TypeSafe JEV -> 3. Offline Local Deterministic MCDA`)** to adapt `model_tier`, `effort`, and `concurrency_mode` dynamically while strictly preserving `allow_weaker_fallback: false` on `auditor`, `security`, and `sentinel`.
- **Unified `rubric_mode` & `rubric_scope`:**
  - `rubric_mode`: `hard_fact_and_anti_gaming | full_paired_eval | none` (supported on both Atomic and Composite skills).
  - `rubric_scope`: `outcome_only | leaf_and_outcome` (for Composite flows/skills).
- **Zero Per-Skill CGC Budget Boilerplate:** `resolve_cgc_budget` derives token budgets automatically from `cognitive_posture` / `role` (`READ_ONLY_SCOUT` / `scout` -> `24,000` `compact_scout`; `SYNTHESIZER` / `INDEPENDENT_VERIFIER` / `ADVERSARIAL_CHALLENGER` / `planner` / `auditor` / `architect` -> `80,000` `deep_synthesis`; `GENERATOR` / `DETERMINISTIC_GUARD` / `builder` -> `48,000` `standard_jit`).
- **6 Canonical Execution Profiles:** `outcome_autonomous`, `conversational_co_creation` (co-creative `Unified Inline Ask` cadence), `epistemic_temporal`, `causal_phase_gated`, `zero_trust_precheck` (used by `adversarial_challenger` and security/audit gates), and `resource_lifecycle_raii`. Out-of-band `sentinel` locks `execution_mode: out_of_band_parallel` and `target_write_allowed: false`.

### 4.3. Five Orthogonal `CapabilityRouteSpec` Dimensions
| Dimension | Field | Canonical Values (`v2.8.2`) | Runtime Enforcement |
| :--- | :--- | :--- | :--- |
| **1. Core Capability Tier** | `model_tier` | `planner \| builder \| auditor \| scout` | Primary reasoning tier (Core-4 canonical tier names only) |
| **2. Domain Sub-Role** | `role` | `planner` (`planner`, `architect`, `strategic_author`, `learning`), `builder` (`builder`, `default`), `auditor` (`auditor`, `security`, `sentinel`), `scout` (`scout`, `cleanse`, `decision`) | Allows per-role model override; inherits parent `model_tier` automatically when unset |
| **3. Cognitive Posture** | `cognitive_posture` | `GENERATOR \| SYNTHESIZER \| ADVERSARIAL_CHALLENGER \| INDEPENDENT_VERIFIER \| READ_ONLY_SCOUT \| DETERMINISTIC_GUARD` | Controls `counter_evidence_floor`, auto-derived CGC token budget (`24K / 48K / 80K`), and target write policy |
| **4. Effort Autonomy & Floor** | `effort`, `min_effort` | `auto` (default) or `low \| medium \| high \| xhigh \| max \| ultra` | `effort: auto` lets the model self-regulate without ceiling caps; optional `min_effort` raises lower settings |
| **5. Independence & Fallback** | `independence_policy`, `allow_weaker_fallback` | `same_context \| fresh_subagent \| cross_model_or_cli` + `bool` | Locked `allow_weaker_fallback: false` for `auditor`, `security`, `sentinel`, and `INDEPENDENT_VERIFIER` |

---

## 5. Canonical Role Hygiene, Tier-0 Exposure & Dual-Surface Portability Invariants
1. **Core-4 Role & Tier Vocabulary (`G-VOCABULARY-LINT`):** Keep `SKILL.md` free of operational routing keys; inside `.iwish/bindings.yaml`, `.iwish/runtime-governance.yaml`, and `.iwish/flows/*.yaml`, use canonical `V10` (`v2.10`) identifiers (`planner`, `builder`, `auditor`, `scout`, or their 12 canonical sub-roles).
2. **`exposure: jit_only` Default & `tier0_priority` Budget (`<= 3,600` chars):** Custom, project-local, user-global, and leaf skills MUST use `exposure: jit_only` so host startup metadata never overflows. Reserve `exposure: entrypoint` + `tier0_priority: 1..N` in `.iwish/bindings.yaml` for the curated Tier-0 entrypoints fitting cleanly inside the `3,600`-char ceiling.
3. **Dual-Surface Tooling (`G-MCP-CLI-PARITY`):** Prefer cohesive V10 `iwish-mcp` tools (Core 4: `iwish_discover`, `iwish_brief`, `iwish_verify`, `iwish_asset_call` + Deferred 22: `iwish_context_*`, `iwish_reference_slice`, `iwish_sync_*`, `iwish_flow_*`, `iwish_loop_run`, `iwish_verify_*`, `iwish_memory_*`, `iwish_eval_rubric_run`, `iwish_asset_manage`, `iwish_tool_*`, `iwish_harness_*`, `iwish_qa_crawl`, `iwish_ops_qa_doctor`) in interactive sessions, with 1:1 `iwish <subcommand>` CLI fallback in headless CI (`legacy_8` names kept strictly as backward-compat aliases).
4. **Capsule-Local Reference Links (`G-SKILL-REFERENCE-LINKED` & `G-SHARED-ARTIFACT-COLOCATION`):** Link all `references/*.md` files with clean capsule-local Markdown relative links (`references/<file>.md`), zero cross-capsule parent-relative links or shared skill folders, and zero local filesystem URI schemes in prose.
5. **Template Parity (`G-TEMPLATE-PURITY`):** Keep `.iwish/bindings.yaml`, `.iwish/runtime-governance.yaml`, and `.iwish/flows/*.yaml` byte-for-byte identical with `templates/runtime/` and free of broken foreign keys (`G-CONFIG-GRAPH-INTEGRITY`).

---

## 6. 2026 5-Layer Native JIT, 3-Case Skill Ownership & Multi-Provider Plugin Packaging

### 6.1. 5-Layer 2026 Native Harness JIT Stack
1. **Layer 1 — 100% Full-Catalog Skill Mounting (`<= 32,000` chars auto budget):** Mount 100% of active skills as clean symlinks into `.agents/skills/` and `.claude/skills/` so `/` slash menus AND semantic model auto-invocation stay 100% intact across Antigravity, Claude Code (`1%` context window dynamic listing), and Codex. Spill to Tier-0 (`<= 20` skills / `<= 3,600` chars) + `.claude/commands/` + `jit-index.db` ONLY when total metadata exceeds `32,000` chars (e.g., 150–300+ custom L3 skills) or `mount_tier: tiered` is explicitly requested.
2. **Layer 2 — Strict `manual_only: true` Discipline:** NEVER emit `disable-model-invocation: true` on normal `jit_only` skills (it blocks semantic auto-invocation, subagent preloading, and scheduled tasks). Emit `disable-model-invocation: true` in `.claude/skills/<id>/SKILL.md` ONLY when `.iwish/bindings.yaml` explicitly declares `manual_only: true` for side-effect commands.
3. **Layer 3 — Selective Capability Profiles (`.agents/skills.json`):** Projects needing focused skill subsets declare `capability_profile` (`exclude_categories`, `exclude_skills`) in `iwish.config.yaml`; `iwish sync` writes `.agents/skills.json` only when exclusions are non-empty and removes stale managed files otherwise.
4. **Layer 4 — Path-Scoped Lazy Rules (`.claude/rules/*.md` & `.cursor/rules/*.mdc`):** Keep global `AGENTS.md < 16,000` bytes by graduating glob-scoped syntax/framework conventions via `PATH_SCOPED_RULE` into `.claude/rules/*.md` (official `description:` + `paths:` YAML frontmatter) and `.cursor/rules/*.mdc` (`globs:`).
5. **Layer 5 — Subagent Skill Preloading & H2/H3 Reference Slicing:** Preload minimal targeted skills per wave via `iwish brief` and retrieve deep references strictly by H2/H3 byte-offset (`iwish_reference_slice`).

### 6.2. 3-Case Skill Ownership & Cross-Harness Deduplication
- **Case 1 (I-Wish Canonical `L1` + User `L2` + Project `L3`):** Owned and mounted by `SkillRegistryManager` (`L3 > L2 > L1`) into repo-local mount directories and `plugins/iwish/skills/`.
- **Case 2 (External Host/CLI Native Skills `L0_host_cli`):** Discovered strictly read-only, deduplicated globally by `skill_id` in `UnifiedJITIndex` (`caller_harness` preferred, recording `available_on_harnesses`), and filtered by the 4-Gate Quarantine (`science`, `firebase`, `android`, `novelty` marked `TIER_C_DORMANT_DOMAIN_MISMATCH` when absent from project stack). Never auto-injected into `iwish brief` unless `ACTIVE` + (`TIER_A_HIGH_LEVERAGE` or explicitly whitelisted in `approved_companion_native_skills`).
- **Case 3 (Multi-Provider Plugin Bundle `plugins/iwish/` + `.claude-plugin/marketplace.json`):** Packages `.antigravity-plugin/plugin.json` (`logo: assets/logo.svg`), `.claude-plugin/plugin.json` (`mcpServers: ./mcp_config.json` + inline `hooks`, zero colliding `.mcp.json` or `hooks/hooks.json`), `.codex-plugin/plugin.json`, `.cursor-plugin/plugin.json`, shared `mcp_config.json` (`${PLUGIN_ROOT}` / `${PLUGIN_DATA}`), root `hooks.json`, `skills/` relative symlinks (`../../../skills/<sid>`), Core-5 `agents/iw-*.md` symlinks (zero `lenses/` dir), and `rules/AGENTS.md`. Excluded from self-ingestion in `ToolingRegistryManager._ingest_plugin_dir`.
