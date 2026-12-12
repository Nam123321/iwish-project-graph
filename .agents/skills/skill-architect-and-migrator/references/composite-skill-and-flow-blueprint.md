# V10 Composite Skill, Wave-Stepped Turn-Tail Feeder & Two-Layer Flow Blueprint (`composite-skill-and-flow-blueprint.md`)

> **Purpose:** Canonical `V10` (`v2.10`) design specification for **Atomic & 2-Layer Composite Skills** (`Layer 1: SKILL.md Interaction Layer` + `Layer 2: GL-4 FlowSpec YAML`), featuring the **`InlineDecisionPresenter` Lean Setup Wizard**, **`Unified Inline Ask` (`Autonomous Epistemic Ask`)**, **Native-First Parallel Intent**, **Pattern 5.1 Leaf-vs-Outcome Separation**, **Pattern 5.2 RubricShield Gates**, and **Pattern 5.3 Wave-Stepped Turn-Tail Feeder**.

---

## Part 1 — Escalation Triggers (When to Split into a 2-Layer Composite)
Promote an atomic skill to a **2-Layer Composite Skill** whenever ANY of the following triggers holds:
1. **Multi-Phase Causal DAG (`>= 2` Phases/Waves):** Execution crosses distinct causal stages (e.g., `D1 -> D2 -> D3`, or `Wave 1 -> Wave 2 -> Wave 3`).
2. **Multi-Artifact Synthesis (`> 1` Output):** Multiple specialist leaves must be produced and later synthesized into a composite outcome artifact.
3. **Graph Control Primitives Required:** Execution needs `parallel_wave` multi-agent fan-out, `bounded_loop` keep/discard iterations, `adaptive_wave_skip`, or 1-door `council_and_hitl_gate` checkpoints.

*(Bloated pseudo-atomic skills combining multiple phases and multiple output files without `binds_flow` are flagged as structural defects by `SkillArchitectEngine`.)*

---

## Part 2 — Lean Setup Wizard via `InlineDecisionPresenter` (Atomic & Composite)
When creating or refactoring either an **Atomic Skill** or a **2-Layer Composite Skill**, invoke `InlineDecisionPresenter.present_skill_setup_wizard` (`iwish_flow_route` / `setup_skill_wizard`). Every question is ranked in 1 batch call via the **3-Tier Decision Cascade (`1. Native Harness Decision Engine -> 2. Google gemini-decision-1 / TypeSafe JEV -> 3. Offline Local Deterministic MCDA`)**, prefixes the top choice with `(Recommended)`, and preserves free-text Manual Input:

1. **Shared Setup Questions (Both Atomic & Composite Skills):**
   - **`binding_mode`:** `dynamic_per_request | inherit_session | pinned_archetype` (`(Recommended) dynamic_per_request` adapts `model_tier`, `effort`, and `concurrency_mode` per request while enforcing `allow_weaker_fallback: false` on `auditor`, `security`, and `sentinel`).
   - **`exposure`:** `jit_only | entrypoint` (`(Recommended) jit_only` for custom, project-local, or specialized skills; `entrypoint` + `tier0_priority: 1..N` only for curated workflow entrypoints fitting inside the `<= 3,600`-char Tier-0 budget).
   - **`rubric_mode`:** `hard_fact_and_anti_gaming | full_paired_eval | none` (controls deterministic Hard-Fact AND-gates and paired `Q_pos` / `Q_trap` RubricShield grading).
2. **Composite-Only Additions (`is_composite: true`):**
   - **`rubric_scope`:** `outcome_only | leaf_and_outcome` (grade only `composite_outcome_artifact` vs. both `leaf_artifacts` and final outcome).
   - **`default_hitl_profile`:** `milestone | interactive | autonomous` (governs checkpoint cadence across `council_and_hitl_gate` and `Autonomous Epistemic Ask`).
   - **Pattern 5.1 Leaf-vs-Outcome Templates:** Map intermediate `leaf_artifacts` to specialist leaf templates and `composite_outcome_artifact` to the composite template.
   - **`bounded_loop` Triple Bounds (`has_bounded_loop: true`):** Require `max_iterations` (`>= 1`), `stall_streak_limit` (or `stall_limit`, `>= 1`), and `exit_predicate`.

---

## Part 3 — Layer 1: `SKILL.md` Interaction Layer & `Unified Inline Ask`
A Composite Skill's `SKILL.md` owns **domain intent, `conversational_co_creation` coaching, causal synthesis logic, and user checkpoints**—with **0%** Flow DAG choreography or token-budget boilerplate:
1. **Pure V10 (`v2.10`) Frontmatter:**
   - Declare `binds_flow: <flow-id>`, `default_hitl_profile: interactive | milestone | autonomous`, and `composes_skills: [<child-skill-1>, ...]` alongside `name`, `version`, `category`, `description`, `use_when`, `do_not_use_when`, `provides_contracts`, `consumes_contracts`, and `default_tools`.
   - **Strictly Zero Operational or Budget Keys:** Never include `model_tier`, `cognitive_posture`, `role`, `effort`, `min_effort`, `runtime_bindings`, `cli_commands`, `post_hook`, `execution_profile`, `cgc_budget_profile`, or `party_token_budgets`.
2. **`Unified Inline Ask` & `Autonomous Epistemic Ask` (`InlineDecisionPresenter.present_epistemic_ask`):**
   - Replaces legacy premature halts with a single inline question surface: `UCLI` / reading volume adjusts `summary_density` (`compact_bullets` vs `structured_tradeoff_summary`) while keeping options inline with `(Recommended)` first and native free-text Manual Input enabled.
   - Whenever a detailed physical artifact path exists, automatically include the friendly review choice: **`"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt"` / `"Pause so I can read the detailed file first"`**.
   - Respect `subagent_question_routing` (`board_attention_plus_coordinator_relay` on Antigravity, `direct_child_pane_or_parent_relay` on Claude, `strict_parent_relay` on Codex, `direct_child_pane_supported` on Cursor).
   - Under `hitl_profile: autonomous` on non-mandatory gates, auto-select the `(Recommended)` option and record `[AGENT_INFERRED]` in `EpistemicLedger` with `0` float leakage.
3. **Standalone-First Parity:** Every composite skill remains runnable standalone (recording `degraded_inputs` transparently if optional leaves are absent) while honoring 1-Way Door `hitl_flag` checkpoints from `runtime-governance.yaml`.

---

## Part 4 — Layer 2: Lean Flow YAML Operational Layer (`.iwish/flows/<id>.yaml`)
The FlowSpec YAML (mirrored byte-for-byte between `.iwish/flows/<id>.yaml` and `templates/runtime/flows/<id>.yaml`) owns declarative orchestration:
1. **Lean Primitives & Native-First Parallel Intent:**
   - `skill_node`: Single capability step with optional Event-Driven `capability_route`.
   - `parallel_wave`: Expresses abstract Native-First intent via `topology` (`parallel_authors_with_verifier | parallel_scouts | parallel_slices`) and `isolation` (`isolated_workspace | shared_disjoint`) without mandatory per-member `scoped_write_globs` choreography. Dispatches via **`Native Harness Superpowers First (`/swarm`, `ccd_session`/`Task(worktree)`, `spawn_agent`, `background_agent`) -> Cross-CLI Delegated Runner -> Plane B Worktree Fallback`**.
   - `bounded_loop`: Declares triple bounds (`max_iterations`, `stall_streak_limit` / `stall_limit`, `exit_predicate`).
   - `council_and_hitl_gate`: Delegates 1-door to `hitl_manager.check_or_request_gate(hitl_flag, ...)`—relying on `policy_tier: mandatory_non_bypassable` in `runtime-governance.yaml` with **zero duplicate gate flags** inside Flow YAML and issuing real cryptographic `nonce` locks in `.iwish/state/hitl-locks.json`.
2. **Rubric & Wave Metadata:**
   - Declare `rubric_pack` and `rubric_scope` (`outcome_only | leaf_and_outcome`) on composite flows so Plane B grades artifacts automatically via `RubricShieldEvaluator`.
   - Use `adaptive_wave_skip: true` for waves that skip cleanly when preconditions are absent, and `deferred_group: "<wave_tag>"` when composite skill pairing is intentionally scheduled for a later wave.
3. **Causal Consume-After-Produce Validation (`G-FLOW-CAUSAL-ORDER`), Nested Visual Trigger Guard & Mirror Parity:**
   - **Causal Wave Ordering (`G-FLOW-CAUSAL-ORDER`):** Every foundation producer (`sync-prd-roadmap`, `brand-asset-intake`, `absorb-repo`) MUST complete in an ancestor wave before downstream domain or cross-cutting waves declare `HARD_BLOCK` required consumption on its newly created artifacts; sibling `parallel_members` inside a single `parallel_wave` must never race on overlapping `scoped_write_globs` or consume an artifact created for the first time by a peer in the same wave.
   - **Read-Only Auditor & Scout Write-Jail (`target_write_allowed: false`):** Lock `target_write_allowed: false` on every `auditor` / `INDEPENDENT_VERIFIER` / `ADVERSARIAL_CHALLENGER` / `READ_ONLY_SCOUT` flow node and parallel member unless explicit write permission is required for a scout inventory step.
   - **`standalone_only: true` Nested Visual Trigger Guard:** Mark `visual_triggers` entries on reusable specialist flows (such as `architect.yaml` and `sync-prd-roadmap.yaml`) with `standalone_only: true` so `FlowSpecEngine.resolve_effective_visual_triggers()` fires workbenches when invoked standalone while skipping redundant nested workbench compilations inside parent orchestrators (`bootstrap`, `sync-hub`).
   - **Byte-Identical Runtime Flow Mirrors:** Keep `.iwish/flows/<id>.yaml` and `templates/runtime/flows/<id>.yaml` byte-for-byte identical, and maintain `1:1` `composes_skills` parity with all non-self `skill_id` entries across flow nodes and `parallel_members` (`G-FLOW-SKILL-PARITY`).

---

## Part 5 — Pattern 5.1 Separation & Pattern 5.2 RubricShield Gates
1. **Pattern 5.1 Leaf vs. Composite Outcome Separation (`leaf_artifacts` -> `composite_outcome_artifact`):**
   - Child skills write dedicated **Leaf Artifacts** (`leaf_artifacts` in Flow YAML) inside isolated paths or `.iwish/state/scratch/`—never overwriting another stage's prose.
   - The Composite Skill reads verified leaves and synthesizes `composite_outcome_artifact` with `<!-- BEGIN IWISH-SECTION: <id> --> ... <!-- END IWISH-SECTION: <id> -->` section markers for `0ms` UTF-8 pointer slicing.
2. **Pattern 5.2 RubricShield 8 Anti-Cheat Layers & Parity Gates:**
   - **Sealed Rubrics & Quarantine:** Immutable `tests/eval/sealed/rubrics/*.yaml` verified against `tests/eval/sealed/eval-locks.json`, evaluating TOC + Top-3 slices inside `<untrusted_artifact_bytes>`.
   - **Hard-Fact AND-Gate + Paired `Q_pos` / `Q_trap`:** Deterministic AST facts must pass before semantic rubric evaluation; `SignalTransducer` blinds all raw floats into discrete `DIAGNOSTIC:*` codes (`TRAP_TRIGGERED -> FAIL`).
   - **3-Zone Lineage Router (`iwish_eval_rubric_run` / `iwish skill compare-lineage`):** `Zone 1` (`SLPR >= 0.95`) -> `PASS`; `Zone 2` (`0.85 <= SLPR < 0.95`) -> `SELF_HEAL`; `Zone 3` (`SLPR < 0.85`) -> `ESCALATE_PARTY_MODE`.
   - **Deterministic Gates:** `G-FLOW-SKILL-PARITY`, `G-COMPOSITE-WAVE-STEPPING`, `G-SHARED-ARTIFACT-COLOCATION` (self-contained skill capsules only; cross-cutting standards belong in canonical `specs/` hubs/spokes), `G-SKILL-REFERENCE-LINKED`, and `G-MCP-CLI-PARITY`.

---

## Part 6 — Pattern 5.3: Wave-Stepped Turn-Tail Feeder, Fail-Closed Wave Handoff & `mode:return-to-caller` (`G-COMPOSITE-WAVE-STEPPING`)
Every 2-Layer Composite Skill (`binds_flow: <flow-id>`) MUST prevent late-wave Lost-in-the-Middle context decay by coupling **Plane B's Wave Cursor (`.iwish/state/runs/<flow-id>.cursor.json`)** with **Turn-Tail Natural-Language Wave Playbooks**:
1. **Wave-by-Wave Turn-Tail Feeder (`iwish brief <skill-id>` -> `iwish brief <skill-id> --wave next`):**
   - At composite entry, the parent **`SYNTHESIZER`** runs `iwish_brief` (`iwish brief <skill-id>`) to load **ONLY Wave 1's** active leaf `SKILL.md` pointers, `Pre-Read References`, mode-filtered lessons, and Ready-to-Paste `Subagent Turn-1 Prompt` blocks into the **Turn-Tail Recency Zone** — never preloading future waves' `SKILL.md` files upfront.
   - After each wave joins, run `iwish brief <skill-id> --wave next` to advance the cursor and reload the next wave fresh at the tail of context.
2. **Fail-Closed Wave Handoff Gate (`WAVE_HANDOFF_BLOCKED`):**
   - `iwish brief <skill-id> --wave next` refuses to advance (`exit 1`, `WAVE_HANDOFF_BLOCKED`) whenever: **(a)** any current-wave `provides.artifacts` file/glob is missing or `0` bytes; **(b)** `.iwish/receipts/party-*.json` has unresolved `STOP_BLOCKER` findings; or **(c)** a `mandatory_non_bypassable` HITL gate lacks a `RESOLVED` lock in `.iwish/state/hitl-locks.json`.
3. **Concise `mode:return-to-caller` Worker Receipts (`Explain-or-Run` & `Floor + Freedom`):**
   - Every delegated worker reads its `agents/iw-*.md` + `agents/lenses/*.md` + leaf `skills/<leaf>/SKILL.md` + `references/*.md` **as Minimum Floor & Craft Inspiration ONLY (NEVER a rigid template or ceiling)**, writes full prose to disk artifacts, and returns **a concise `mode:return-to-caller` receipt** (`status`, `artifacts_written`, `skills_and_verifiers_run`, `skipped_skills` with 1-line `skip_rationale` if skipped, `explicit_assumptions`, `open_blockers`) so multi-subagent waves never flood parent context.
4. **Canonical `Core-5` + `6 Cognitive Postures` Vocabulary Only (`0` Harness-Specific Role Prose):**
   - Never hardcode harness-specific role labels (`(a) Orchestrator`, `3-Role Floor + Freedom Contract`) inside `SKILL.md` or `AGENTS.md`; express multi-agent coordination strictly through canonical I-Wish `Core-5` containers (`iw-{planner,builder,auditor,scout,sentinel}`) and `6 Cognitive Postures` (`SYNTHESIZER`, `GENERATOR`, `READ_ONLY_SCOUT`, `INDEPENDENT_VERIFIER`, `ADVERSARIAL_CHALLENGER`, `DETERMINISTIC_GUARD`), mapped per-harness via `topology_role_labels` in `src/iwish/harnesses/*.yaml`.
