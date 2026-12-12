---
name: skill-architect-and-migrator
version: "2.10.0"
category: capability-governance
aliases: [skill-architect, skill-migrator, create-skill, migrate-skill]
description: "Authors, audits, and migrates modular I-Wish 2.0 domain skill capsules and composite flow bindings into validated `SKILL.md` artifacts. Use when creating or refactoring skills. For repo cloning use absorb-repo."
use_when:
  - "User wants to create, package, migrate, customize, or audit an Atomic Skill, 2-Layer Composite Skill, Custom Tool (`tool.yaml`), Lazy Pack, or Binding into I-Wish V10 standards"
  - "User wants to refactor an existing skill to strip operational routing keys from `SKILL.md`, enforce `exposure: jit_only` (within the `3,600`-char Tier-0 cap), H2/H3 reference slicing, and `>= 100%` business parity"
  - "Evaluating overlap (`SOI`), complexity (`CWI`), or 6-Unit Capability placement before creating or consolidating assets in Framework Dev Mode or Project Mode"
do_not_use_when:
  - Diagnosing execution friction or deciding whether evolution is needed (use `self-evolve` first)
  - Synchronizing product/architecture/data specs into the 8 Macro Hubs (use `sync-hub`)
  - Executing domain product discovery or research (use `discover-and-research`, `deep-research`, or `idea-challenger`)
reads_hubs:
  - AGENTS.md
  - specs/index.yaml
  - .iwish/skill-registry.yaml
  - .iwish/bindings.yaml
  - .iwish/runtime-governance.yaml
mutates_hubs:
  - .iwish/bindings.yaml
  - templates/runtime/bindings.yaml
required_anchors:
  - '[@adr:ADR-01]'
provides_contracts:
  - schema:skill-package.v2.10
  - file:.iwish/bindings.yaml
consumes_contracts:
  - file:.iwish/skill-registry.yaml
  - file:schemas/skill-frontmatter.schema.json
  - file:schemas/tool-manifest.schema.json
  - file:schemas/memory-record.v2.schema.json
default_tools:
  - Native workspace search, inspection, web research, and inline user-question tools (`ask_question` / `AskUserQuestion` / `request_user_input` / `chat_prompt`)
  - "Dual-Surface Plane B tools: `iwish_discover`, `iwish_brief`, `iwish_verify`, `iwish_asset_call`, `iwish_asset_manage`, `iwish_tool_list`, `iwish_tool_exec`, `iwish_flow_route`, `iwish_flow_step`, `iwish_sync_ssot`, `iwish_verify_static_check`, `iwish_verify_gates_run`, `iwish_eval_rubric_run`, `iwish_reference_slice`, `iwish_context_jit_bundle` (Interactive V10 MCP) or `iwish discover`, `iwish brief`, `iwish verify`, `iwish asset create|customize|evolve|promote|deprecate|upgrade`, `iwish tool list|exec|scaffold|smoke-test`, `iwish skill analyze-group|route|validate|compare-lineage|sync`, `iwish eval-rubric`, `iwish check` (Headless CLI)"
outputs:
  - skills/<skill-id>/SKILL.md
  - .iwish/bindings.yaml
---

# `skill-architect-and-migrator` — V10 Unified 6-Unit Asset Architect, Packager & Auditor

## 1. Primary Goal & Protocol SSOT Pre-Read (`Framework Dev Mode` vs `Project Mode`)
Package, migrate, and audit every capability across the **6-Unit Capability Matrix** (**Atomic Domain Skill**, **2-Layer Composite Skill + `GL-4` FlowSpec**, **Native Tool (`tool.yaml`)**, **Lazy Skill Pack (`.iwish/skill-packs/`)**, **4-Level Bindings**, and **Portable Lesson & Reference**) with strict Plane A / Plane B / Domain Skill separation and `>= 100%` business-rule parity:
- **Mandatory Protocol SSOT Pre-Read:** Consult `src/iwish/protocol/skill-flow-and-binding-spec.md` (`iwish://protocol/skill-flow-and-binding-spec.md`) BEFORE designing or auditing any asset so naming, MCP V10 surfaces, `exposure` policy, and H2/H3 reference slicing align 100% with kernel reality.
- **Mode-Awareness (`Framework Dev Mode` vs `Project Mode`):**
  - In **Framework Dev Mode** (editing `Iwish-2.0` itself), canonical L1 skills, agents, and templates live in `skills/`, `agents/`, and `templates/`; run `iwish_sync_ssot` (`iwish skill sync`) to refresh derived `.agents/`, `.claude/`, `.cursor/`, and `.codex/` mounts (never edit dot-dirs directly).
  - In **Project Mode** (user projects consuming I-Wish), author custom or overridden skills, tools, references, lessons, and packs strictly inside **`L3 .iwish/`** (`project_local`) or **`L2 ~/.iwish/`** (`user_global`) via `iwish_asset_manage` (`iwish asset create|customize|promote`)—never write project assets into L1 framework `skills/`.
- **Standalone-First Parity:** Works cleanly on any single target skill, custom tool, external skill repository, or batch group without requiring pre-generated batch artifacts (`degraded_inputs: [...]`).

## 2. Default Tools & V10 8-Gate Asset Packaging Workflow
1. **Mandatory `Agent Usage Flow Pre-Flight` (Required Before `analyze-group` on External Skill/Agent Repos):**
   - Never reduce an external skill repository or plugin collection to blind static file counts or raw lexical Jaccard scores. See [Agent Usage Flow Pre-Flight for External Skill & Agent Repositories](references/agent-usage-flow-audit.md) whenever evaluating an external skill library, prompt pack, or multi-agent repo.
   - Enforce the 3-step intake check: **(1) Check `/awesome-re` & `iwish_reference_slice` (plus project `specs/_index/library.yaml` when initialized) first** -> **(2) Route compiled/bundled artifacts to `/rea`, or on readable source/skill repos (`Raw Source-Repo Skip Guard`) inspect root orchestration manifests (`CLAUDE.md`, `AGENTS.md`, `.cursorrules`, `.claude-plugin/marketplace.json`, `.well-known/agent-skills/index.json`, IDE sync/build scripts, and `docs/ARTIFACT-REGISTRY.md`)** -> **(3) Document all `>= 4` behavioral pillars before choosing integration topology**:
     - **a) Context Loading & Prompt Hygiene:** Global System Prompt vs. Tier-0 Entrypoints (`<= 3,600` chars) vs. On-Demand `jit_only` `SKILL.md` vs. H2/H3 Byte-Offset `references/*.md` + 4th-sentence Negative Sibling Routing (`15..45` words, `<= 250` chars).
     - **b) Runtime State Machine & Cross-Skill Artifact Contracts:** Session resume trackers (`pending | in-progress | awaiting-evidence | done | deferred | skipped`), generated IDE projections, and shared `docs/* -> specs/*` section-heading contracts.
     - **c) HITL & Empirical Evidence Pause Mechanics:** Anti-silent-decision rules (`silent decision = defect`) and `awaiting-evidence` hard pauses for profiler traces, characterization tests, or customer past-fact evidence.
     - **d) 5-Topology Integration Trade-Off Matrix + First-Person Agent Ergonomics Verdict:** Evaluate **`ABSORB_KNOWLEDGE` vs. `ENRICH_EXISTING` vs. `LAZY_SKILL_PACK` (`.iwish/skill-packs/`) vs. `COMPOSITE_FLOW_ADAPTER` vs. `FULL_MERGE`** from the agent's runtime perspective, and confirm the chosen topology with the user via **`ask_question`** (`Unified Inline Ask`) BEFORE mutating canonical `skills/`.
2. **Quantitative Overlap, Trigger & Capability Scan (`SOI` & `CWI`):**
   - Inspect `skills/`, `.iwish/skills/`, `.iwish/skill-packs/`, `references/`, `scripts/`, `platform_native_skills`, and `specs/` directly (see [SOI/CWI Triage, V10 6-Unit Lineage Audit, Dynamic Binding Modes & Dual-Axis Precedence](references/execution-profiles-and-runtime-bindings.md) when scoring overlap and configuring bindings).
   - Run `iwish skill analyze-group --group <id>` and `iwish skill route --query "<sample_prompt>"` (or `iwish_discover`), verifying `SOI` thresholds (`SOI < 0.30` distinct asset, `0.30 <= SOI <= 0.75` enrich/lazy pack, `SOI > 0.75` reject duplicate, Gray Zone `0.40..0.60` or `CWI >= 0.70` -> `party-mode`).
3. **Pre-Creation Solution-Source Gate & `SLPR` Lineage Audit:**
   - **Pre-Creation Solution-Source Gate (`/deep-research` + GoodAIList `artifact_type=skill`):** Before creating a brand-new skill or tool (`CREATE_SKILL`), query `iwish_reference_slice` (and project `specs/_index/library.yaml` if present), check existing community skills via `iwish radar shortlist --artifact-type skill --search "<topic>"`, and run `/deep-research` (`tech-solution-research` / `awesome-re`) to confirm no official SDK, OSS prior art, or platform-native capability already covers the need.
   - **Rule Preservation Ledger (`Logic Parity >= 100%`):** Compare against legacy/base counterparts using the **7 Curator Dispositions (`keep | pin | patch | merge | split | archive | rewrite`)** and run `iwish_eval_rubric_run` (`iwish skill compare-lineage`). Require `SLPR >= 0.95`.
   - **Dual-Track `SkillEvaluatorBridge`:** Run `iwish skill benchmark-routing` and `iwish skill deep-eval <skill_id>` alongside lineage checks.
4. **Semantic 6-Unit Packaging Triage (`Atomic | Composite | Tool | Lazy Pack | Bindings | Lesson/Ref`):**
   - **Atomic Domain Skill (`skills/<id>/SKILL.md` or `.iwish/skills/<id>/SKILL.md` + H2/H3 `references/`):** Pure domain playbooks, rubrics, intrinsic scratch staging, and output contracts with `0` operational routing/token-budget boilerplate. Default `exposure: jit_only` in `.iwish/bindings.yaml`.
   - **2-Layer Composite Skill + `GL-4` FlowSpec (`binds_flow` + `.iwish/flows/<id>.yaml`):** Orchestrates multi-stage DAGs, `parallel_wave` (`topology` + `isolation`), triple-bounded `bounded_loop`, 1-door `council_and_hitl_gate`, Pattern 5.1 leaves->outcome, and Pattern 5.3 wave-stepped `iwish brief <id>` dispatch (see [V10 Composite Skill, Wave-Stepped Turn-Tail Feeder & Two-Layer Flow Blueprint (Patterns 5.1, 5.2 & 5.3)](references/composite-skill-and-flow-blueprint.md)).
   - **Native Tool (`tool.yaml`):** Deterministic scripts/wrappers conforming to `schemas/tool-manifest.schema.json` (`iwish tool scaffold|exec|smoke-test` / `iwish_tool_exec`), isolated from Plane A LLM prose.
   - **Lazy Domain Lens Pack (`.iwish/skill-packs/<domain>/*.md` + `pack-registry.yaml`):** Zero-baseline-token (`loading_mode: lazy_on_demand`) domain mental models pulled via `iwish_reference_slice` / `iwish_context_jit_bundle`.
   - **4-Level Bindings (`.iwish/bindings.yaml` + `schemas/bindings.schema.json`):** Governs `exposure` (`jit_only` default; explicit `entrypoint` + `tier0_priority: 1..N` within `<= 3,600`-char Tier-0 overflow budget), `manual_only: true` (ONLY for side-effect commands requiring `disable-model-invocation: true`), `cognitive_posture`, `hitl_flags`, `sentinel_flags`, `companion_native_skills`, and `rubric_mode`.
   - **2026 5-Layer Native JIT & 3-Case Skill Ownership:** Mount **100% of active canonical/merged skills** across `.agents/skills/` and `.claude/skills/` up to the **`32,000`-char** full-catalog auto budget (spilling to Tier-0 `<= 3,600` chars + `jit-index.db` + `.claude/commands/` only beyond `32K`); reserve `disable-model-invocation: true` strictly for `manual_only: true` commands; support Selective Capability Profiles via `.agents/skills.json` and lazy glob-scoped rules via `.claude/rules/*.md` (`paths:` frontmatter) + `.cursor/rules/*.mdc`; enforce **3-Case Skill Ownership** (`L1/L2/L3` I-Wish skills mounted cleanly vs `L0` external host/CLI skills kept strictly read-only, deduplicated in `jit-index.db`, and 4-Gate Quarantined); and package the portable multi-provider bundle at `plugins/iwish/` + `.claude-plugin/marketplace.json`.
   - **Portable Lesson & Reference (`schemas/memory-record.v2.schema.json` + H2/H3 `references/*.md`):** Unified memory records (`schema_version: "2.10"`, L3 > L2 > L1) and H2/H3 byte-offset reference sections retrieved cleanly via `iwish_reference_slice` & `iwish_discover`.
   - **Plane B Core Infrastructure (`src/iwish/`):** `Type C1` deterministic AST/static validators inside `iwish_verify_static_check` / `iwish_verify_gates_run`, `Type C2` stateful Plane B actions with V10 MCP + CLI parity, or `Type C3` external MCP registrations in `.iwish/tooling-registry.yaml`.
5. **Lean Setup Wizard via `InlineDecisionPresenter` (Atomic & Composite Skills):**
   - Run `iwish_flow_route` (`InlineDecisionPresenter.present_skill_setup_wizard` / `setup_skill_wizard`), ranking choices via the 3-Tier Decision Cascade with `(Recommended)` first and Manual Input preserved:
     - **Shared (`Atomic` & `Composite`):** `binding_mode` (`dynamic_per_request` recommended), `exposure` (`jit_only` recommended for custom/new skills; `entrypoint` + `tier0_priority` only if core Tier-0 budget `<= 3,600` chars allows), `rubric_mode` (`hard_fact_and_anti_gaming | full_paired_eval | none`).
     - **Composite Additions (`is_composite: true`):** `rubric_scope` (`outcome_only | leaf_and_outcome`), `default_hitl_profile` (`milestone | interactive | autonomous`), Pattern 5.1 leaf-vs-outcome templates, and triple-bounded `bounded_loop` (`max_iterations`, `stall_streak_limit`, `exit_predicate`).
6. **`Unified Inline Ask`, V10 8-Gate Audit Floor & Draft Verification:**
   - **Unified Inline Ask (`conversational_co_creation`):** Ask via `InlineDecisionPresenter.present_epistemic_ask` with UCLI density scaling, `(Recommended)` first, `"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt"` / `"Pause so I can read the detailed file first"` when an artifact exists, and Manual Input.
   - **Mandatory 8-Gate V10 Asset Audit Floor:** Verify every created or migrated asset against: **(1)** Protocol SSOT alignment; **(2)** Mode-aware scope placement (`L1` vs `L2` vs `L3`) & 3-Case Ownership; **(3)** 4-Part concise description (`15..45` words, `<= 250` chars, negative sibling routing); **(4)** 100% Full-Catalog Mount Parity (`<= 32,000`-char auto cap; `<= 3,600`-char Tier-0 spill subset) & `0` unintended `disable-model-invocation: true` (strictly `manual_only: true` only); **(5)** H2/H3 reference slicing & capsule purity (`0` orphan refs, `0` parent-relative escapes); **(6)** Tool/Memory schema parity (`tool-manifest.schema.json` / `memory-record.v2.schema.json`) + `provides_contracts`/`outputs`; **(7)** `0` stale `legacy_8` MCP names, `0` anti-ceiling traps, `0` silent `except Exception: pass` blocks; **(8)** Dual-Surface Parity, Multi-Provider `plugins/iwish/` manifest parity, + `SLPR >= 0.95`.
   - **Gate 9 — Tech-Volatility, 3-Source Knowledge Coupling & Upstream Repo Watchlock Classification:** For every newly authored or upgraded domain skill or pack, classify `tech_volatility` (`high | medium | low`), `spec_baseline`, `assumptions`, `last_reviewed_at`, `consumes_knowledge_tiers` (`packs_fts5 | curated_library_nlm | memory_slot4`), and `upstream_repo` inside `.iwish/bindings.yaml` (and `pack-registry.yaml` for packs). Register a topic and/or watchlock inside `.iwish/radar/skill-subscriptions.yaml` (`iwish radar upsert-topic --scope skills ...` / `iwish radar register-upstream --scope skills ...`) whenever ANY of these 3 criteria holds: **(a) Intrinsic Tech-Volatility (`high | medium`)** — embeds fast-moving external protocols, AST/linter toolchains, browser/harness APIs, W3C DTCG/CSS/UI specs, CI supply-chain rules, AI FinOps/RAG, or regulatory standards; **(b) 3-Source Managed Knowledge Consumption** — consumes tech-volatile domain guidance at runtime from I-Wish 2.0's 3 Managed Knowledge Sources (`packs_fts5`: `.iwish/skill-packs/` + `.iwish/knowledge_packs/*.db` + L2 packs; `curated_library_nlm`: `specs/library/{notebooks,absorbed,rd-benchmarks,playbooks,design-refs}/` + `awesome-re` catalog; `memory_slot4`: `.iwish/memory/` heuristics/lessons); or **(c) Direct Upstream Repo Dependency (`upstream_watchlocks`)** — directly tracks an external GitHub/GitLab repository with a pinned `pinned_ref` commit SHA/tag so `/radar --scope skills` detects upstream releases and routes `SKILL_KNOWLEDGE_DRIFT` proposals to `/self-evolve` -> `/eval-skill`.
   - **Stage, Index & Verify:** Verify via `iwish_verify_static_check`, `iwish_sync_ssot`, `iwish_discover`, and `iwish_verify_gates_run` (or `iwish skill validate --file "<path>"`, `iwish skill sync`, `iwish discover`, and `iwish check` in headless CLI).
   - **NLM-Grounded Hybrid Skill Packaging & Anti-GIGO Gate:** Enforce the 7-Step NLM Protocol (`NB-T0..NB-T3`), `3+1 Scope` placement, 5-Axis Anti-GIGO gate, and `/radar` upstream registration (see [NLM-Grounded Hybrid Skill Packaging, 3+1 Scope Placement & 5-Axis Anti-GIGO Audit Gate](references/nlm-grounded-packaging-and-anti-gigo-rubric.md)).
   - **Gate 10 — MCP Wrapper Operational & Security Governance Gate (`MCP-WRAPPER-GOV-v1`):** Distinct from `mcp-architect` (which builds/hardens MCP servers), whenever authoring or auditing a skill that wraps an external MCP server for project consumption, enforce the 8-pillar `MCP-WRAPPER-GOV-v1` standard grounded in **OWASP MCP Top 10 (`MCP01`–`MCP10`)**, **MCP Spec 2025-2026 (`readOnlyHint`/`destructiveHint`, Elicitation, `RFC 9728`)**, **NIST AI RMF**, and **SLSA**: **(1)** Fail-closed opt-in (`exposure: jit_only`, `require_user_installed: true`, `0ms` skip when absent); **(2)** Supply-chain & schema pinning via `/radar` watchlock (anti-rug-pull halt on schema drift); **(3)** Least-privilege 2-tier tool allowlist (read-only audit tier vs HITL-gated active/open-world tier, `0` direct `src/**` edits); **(4)** Secret & path redaction + zero token passthrough; **(5)** Path/CIDR/`PROHIBITED PORTS` argument sandboxing; **(6)** IDPI data-only firewall & `<= 5,000`-char context cap; **(7)** Fail-closed HITL (`Unified Inline Ask`) & honest `degraded_inputs`/`## Not tested` reporting; **(8)** Immutable receipt in `.iwish/receipts/` + `iwish sync --from-code` / `iwish gate` SSOT closeout (see [MCP Wrapper Operational & Security Governance Standard (`MCP-WRAPPER-GOV-v1`)](references/mcp-wrapper-operational-governance-standard.md)).

7. **The `1–3 Word` Skill & Slash Command Naming Standard (`G-SKILL-NAME-CONCISE`):**
   - Enforce `1` word ideal (`radar`, `rea`, `sentinel`, `architect`), `2–3` words safe (`absorb-repo`, `formal-verify`, `sync-hub`), `4` words ONLY with `aliases` declaring a `1–2` word alias, and reject `>= 5` words (`G-SKILL-NAME-CONCISE`).

## 3. Domain Minimum Floor
1. **Zero Operational/Routing or Token-Budget Frontmatter in V10 `SKILL.md`:** Never embed `model_tier`, `cognitive_posture`, `role`, `effort`, `min_effort`, `runtime_bindings`, `cli_commands`, `post_hook`, `execution_profile`, `cgc_budget_profile`, `exposure`, or `party_token_budgets` inside `SKILL.md`. Declare only semantic identity, triggers, and non-empty `provides_contracts` / `outputs` / `consumes_contracts` / `default_tools` (plus `binds_flow`, `default_hitl_profile`, `composes_skills` on composites).
2. **Minimum Floor, Never Maximum Ceiling (`No Line Cap`) & H2/H3 Slicing:** Never impose domain reasoning caps or closed enumerations (see [Minimum Floor vs. Anti-Ceiling Rubric, Sequential Numbering & Default vs. Reference Tool Rules](references/minimum-floor-anti-ceiling-rubric.md)). Use clean H2/H3 headings in `references/*.md` for `iwish_reference_slice` byte-offset retrieval.
3. **Default Tools vs. Reference Tools & Sequential Numbering:** Keep mandatory V10 tools inside `SKILL.md`; isolate optional/fallback tools in `references/`; maintain sequential numbering without skips or duplicates.
4. **Standalone-First, Native-First Execution & Harness Neutrality:** Never require flow-only IDs for standalone execution; express parallelism via abstract `topology` + `isolation`.
5. **Explicit Contracts, Capsule Purity, Parser Syntax & Script Safety:** Every mutating skill declares `provides_contracts` & `outputs`, links all `references/*.md` locally, embeds 1-row parser syntax examples when emitting Plane B tables, enforces Greenfield/Brownfield + 3-tier epistemic tagging, and avoids `eval()`, shell injection, or `except Exception: pass` (see [AST vs. Regex Selection & Skill Script Security Audit Rubric](references/ast-vs-regex-rubric.md)).

## 4. References (Progressive Disclosure)
- [Agent Usage Flow Pre-Flight for External Skill & Agent Repositories](references/agent-usage-flow-audit.md)
- [V10 Composite Skill, Wave-Stepped Turn-Tail Feeder & Two-Layer Flow Blueprint (Patterns 5.1, 5.2 & 5.3)](references/composite-skill-and-flow-blueprint.md)
- [Minimum Floor vs. Anti-Ceiling Rubric, Sequential Numbering & Default vs. Reference Tool Rules](references/minimum-floor-anti-ceiling-rubric.md)
- [SOI/CWI Triage, V10 6-Unit Lineage Audit, Dynamic Binding Modes & Dual-Axis Precedence](references/execution-profiles-and-runtime-bindings.md)
- [AST vs. Regex Selection & Skill Script Security Audit Rubric](references/ast-vs-regex-rubric.md)
- [NLM-Grounded Hybrid Skill Packaging, 3+1 Scope Placement & 5-Axis Anti-GIGO Audit Gate](references/nlm-grounded-packaging-and-anti-gigo-rubric.md)
- [MCP Wrapper Operational & Security Governance Standard (`MCP-WRAPPER-GOV-v1`)](references/mcp-wrapper-operational-governance-standard.md)
