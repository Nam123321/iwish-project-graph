# Agent Usage Flow & Runtime Mechanics Dissection Rubric

## 1. Mandatory 3-Step External Intake & Triage Sequence
Before absorbing any external repository, skill library, CLI tool, or software product into I-Wish 2.0, execute this deterministic intake sequence:

1. **Prior-Art Catalog & Community Caveat Triage (`/awesome-re` First):**
   - Query `/awesome-re`, project reference slices (`iwish_reference_slice` / `specs/_index/library.yaml`), and community telemetry (GitHub Issues/Releases/GoodAIList maintenance caveats) before cloning or re-implementing protocols, SDKs, or workflow frameworks to surface curated OSS equivalents and `ADOPT_PRIOR_ART` candidates.
2. **Deterministic `invocation_surface` Zero-Bias Classifier & Hybrid `/rea` Routing:**
   - Run `RepoAbsorberEngine.classify_invocation_surface_track()` first to defeat confirmation bias toward `MERGE_MODULES`: classify into `MODE_A_ENGINE_CANDIDATE` (route to `/rd-evaluate` benchmark first), `SKILL_PACK_MERGE`, `TIER_3_ADAPTER`, `APP_PATTERN_EXTRACT`, `MODULE_EXTRACT`, or `REFERENCE_ONLY`.
   - **Compiled / Binary / Bundled / Large JS/TS (`>= 25` files or `> 30KB`):** Route pure binaries/captures to **`/rea`**; on external JS/TS source repos where `js_ts_rea_recommended == true` and `rea` MCP is available, invoke read-only `analyze_javascript_application` / `trace_application_feature` / `compare_javascript_export_shapes` alongside `absorb-repo`'s 4-Pillar Behavioral Dissection.
   - **Mandatory Stage-3 Value & Gap Gate + `/party-mode` Socratic Challenge:** Every non-`REFERENCE_ONLY` proposal MUST specify concrete **`pain_addressed`**, **`iwish_gap_closed`**, and **`expected_measurable_outcome`** (demoting vague module-merge proposals to `REFERENCE_ONLY`) and survive a `/party-mode` Socratic challenge before touching canonical `src/` or `skills/`.
3. **5-Topology Integration Decision (Before Any Canonical Mutation):**
   - Select the target integration topology grounded in behavioral ergonomics and token economics:
     - **`ABSORB_KNOWLEDGE`:** Distill patterns, formulas, and architecture trade-offs into `specs/library/absorbed/<slug>/repo-dna.md` (`[@lib:dna-<slug>]`) with zero changes to `skills/` or `src/`.
     - **`ENRICH_EXISTING`:** Graft high-signal rubrics, diagnostic scorecards, or point-of-need `references/*.md` into existing canonical `skills/<id>/` capsules without expanding the top-level skill roster.
     - **`LAZY_SKILL_PACK`:** Mount curated, SSOT-adapted domain cognitive lenses and guided journeys under `.iwish/skill-packs/` (`loading_mode: lazy_on_demand`, `baseline_prompt_tokens: 0`) so agents pull specialized mental models only when triggered without bloating global system prompts.
     - **`COMPOSITE_FLOW_ADAPTER`:** Map multi-phase external metaskills or stateful workflows into a 2-Layer I-Wish Composite Skill (`skills/<id>/SKILL.md` + declarative `.iwish/flows/<id>.yaml`) with Pattern 5.1 leaf-vs-outcome separation.
     - **`FULL_MERGE`:** Port standalone non-overlapping capabilities (`SOI < 0.30`) into first-class canonical `skills/<id>/` capsules via `skill-architect-and-migrator` after explicit user approval.
   - Hybrid multi-layer combinations (such as `ENRICH_EXISTING` + `LAZY_SKILL_PACK`) are encouraged when an external repository mixes overlapping foundational rubrics with rich specialized domain lenses.

---

## 2. Root Orchestration & Distribution Manifest Checklist
Static folder counts and lexical Jaccard similarity miss how an agent ecosystem actually loads context, enforces state transitions, and coordinates human gates at runtime. Always inspect every root orchestration and distribution artifact present in the repository:

| Artifact Class | Candidate Files to Inspect | Behavioral Mechanics Revealed |
| :--- | :--- | :--- |
| **Root Agent Instructions** | `CLAUDE.md`, `AGENTS.md`, `.cursorrules`, `.windsurfrules`, `.github/copilot-instructions.md` | Global authoring laws, prompt-hygiene rules, negative routing conventions, and forbidden anti-patterns |
| **Collection & Plugin Manifests** | `.claude-plugin/marketplace.json`, `plugin.json`, `package.json`, `pyproject.toml` | Bundle groupings, versioned skill taxonomies, metaskill vs. atomic leaf separation, and SPDX licensing |
| **Machine Discovery Indexes** | `.well-known/agent-skills/index.json`, `registry.yaml`, `index.json` | Content digests (`sha256`), entrypoint URIs, progressive disclosure asset graphs, and lazy fetch contracts |
| **Projection & Sync Scripts** | `scripts/generate-plugins.sh`, `scripts/sync-ide-skills.sh`, `scripts/build-*.mjs`, `Makefile` | Canonical SSOT vs. derived IDE symlink/copy projections (`.claude/`, `.cursor/`, `.agents/`, `.windsurf/`, `.pi/`) |
| **Cross-Skill State Registries** | `docs/ARTIFACT-REGISTRY.md`, `specs/index.yaml`, `STATE.md`, schema contracts | Shared artifact ownership, section-heading contracts, private journey trackers, and conflict-resolution rules |

---

## 3. Four Mandatory Dissection Pillars (`a..d`)
Every `repo-dna.md` (and pre-migration dossier) for an agent, skill, prompt, or workflow repository MUST document all `>= 4` behavioral pillars with `File Path + Line Number` citations:

### Pillar (a): Context Loading & Prompt Hygiene
- **3-Tier Token Footprint:** Separate what loads into the **Global Always-On System Prompt** (`baseline_prompt_tokens`), what loads **On-Demand in `SKILL.md`** upon skill activation, and what stays deferred in **Point-of-Need `references/*.md`**.
- **Point-of-Need Linking vs. Reference Dumps:** Check whether `SKILL.md` links `references/<file>.md` inline at the exact decision step (*when to open + what unique rubric it adds*) rather than dumping uncontextualized link lists at the bottom.
- **Negative Sibling Routing (4th-Sentence Trigger Guard):** Inspect skill `description` and `do_not_use_when` fields to verify how neighboring skills repel misrouted prompts (e.g., placing explicit sibling handoff triggers in the 4th sentence of `description` so semantic routers separate discovery, architecture, optimization, and debt remediation cleanly).
- **Reproducible Scoring Formulas:** Extract deterministic self-check formulas (such as `score = round(passed / N * 10)` Quick Diagnostics with explicit band thresholds) that prevent subjective self-grading.

### Pillar (b): Runtime State Machine & Cross-Skill Artifact Contracts
- **Session Resume & Phase Status Machine:** Trace how multi-turn workflows persist state across context compactions (e.g., private journey trackers `docs/<SKILL>-PLAN.md` vs. I-Wish `.iwish/flows/*.yaml` + `.iwish/state/`), including phase transition states (`pending | in-progress | awaiting-evidence | done | deferred: <reason> | skipped: <reason>`).
- **Shared Artifact Ownership & Section Contracts:** Document how multiple skills read and mutate shared project documents without clobbering sibling sections (e.g., soft ownership with required `##` section-heading contracts in `docs/ARTIFACT-REGISTRY.md` mapped to I-Wish canonical `specs/*.md` + `[@adr:*]`/`[@fr:*]`/`[@entity:*]`/`[@pattern:*]` anchors).
- **Generated Projection Discipline:** Identify which directories are generated projections so absorption never ingests duplicated plugin copies or breaks canonical SSOT invariants.

### Pillar (c): HITL & Empirical Evidence Pause Mechanics
- **Anti-Silent-Decision Invariant:** Check how the external workflow prevents agents from quietly inventing product positioning, architecture trade-offs, or scope cuts (e.g., *"A decision made silently is a defect"* -> mapped to I-Wish **`Unified Inline Ask`** + `[USER_CONFIRMED] | [USER_AWARE_ASSUMPTION] | [AGENT_INFERRED]` epistemic ledger).
- **Empirical Evidence Gate (`awaiting-evidence`):** Identify hard pauses where execution MUST stop and request real measurements before acting—such as baseline profiler p50/p95/p99 traces before optimization, characterization tests passing before legacy refactoring, or real past-behavior customer facts before locking problem validation.

### Pillar (d): 4-Way Integration Trade-Off Matrix & First-Person Agent Ergonomics Verdict
- **Multi-Option Topology Matrix:** Compare at least `>= 4` concrete integration options (e.g., *Option 1: Blind Full Merge of N skills*, *Option 2: Reference-Only Archive*, *Option 3: Core Skill Enrichment Only*, *Option 4: 3-Layer Hybrid — Core Enrichment + Lazy `.iwish/skill-packs/` + Guided Journey Adapters*) across **Baseline Token Bloat, Routing Confusion Risk (`SOI`), Domain Depth Retained, SSOT Compatibility, and Maintenance Burden**.
- **First-Person Agent Ergonomics Verdict:** Write a candid assessment from the executing agent's perspective answering:
  1. *Will adding these skills improve my sharp decision-making or drown my routing table in overlapping triggers?*
  2. *Which specific rubrics genuinely change my output quality vs. repeat standard LLM priors?*
  3. *What exact `docs/* -> specs/*` path and anchor translations are required so I never pollute root or dot-directories?*
- **Mandatory HITL Gate Before Canonical `skills/` Mutation:** Whenever the recommended topology touches canonical `skills/` (`ENRICH_EXISTING`, `COMPOSITE_FLOW_ADAPTER`, or `FULL_MERGE`) or `.iwish/skill-packs/` (`LAZY_SKILL_PACK`), present the Trade-Off Matrix and First-Person Verdict via **`ask_question`** (`Unified Inline Ask`) and obtain explicit user approval BEFORE creating or editing canonical skill capsules.

---

## 4. Conditional Post-Decision Integration Handoff (`skill-architect-and-migrator` -> `code-tdd` -> `audit-360`)

Never improvise canonical skill/runtime mutations directly inside `absorb-repo`. Route deterministically by user-confirmed topology:

| User-Confirmed Decision | Downstream Handoff Sequence | Key Anti-Pattern Prevented |
| :--- | :--- | :--- |
| **`REFERENCE_ONLY` / `ABSORB_KNOWLEDGE` / `SKIP`** | Stop after `repo-dna.md` + `/radar` watchlock + `iwish sync` + `iwish gate` (`0ms` skip on `H1..H3`) | Unnecessary token spend or speculative skill bloat |
| **Skills / Bindings / Packs Only (`ENRICH_EXISTING`, `LAZY_SKILL_PACK`, `COMPOSITE_FLOW_ADAPTER`, `FULL_MERGE`)** | **`/skill-architect-and-migrator`** (`H1`: 6-Unit Placement + Gate 9 + `bindings.schema.json`) -> **`/audit-360`** (`H3`: `iwish skill validate` + `iwish sync` + `iwish gate`) | Corrupting generic mechanisms (e.g. `/arena`) instead of targeting Composite `step_overrides`, missing Gate 9 metadata |
| **Mixed Skills + Plane B Runtime / Dual-Track (`src/` + `bindings` + `radar`)** | **`/skill-architect-and-migrator`** (`H1`) -> **`/code-tdd`** (`H2`: live `JITBindingResolver`/`FlowSpecEngine`/`ControlPlaneServer` consumers, canonical `mcp:<id>` arm IDs, `RED -> GREEN` installed vs. uninstalled tests) -> **`/audit-360`** (`H3`: full end-to-end verification) | Dead metadata keys in `bindings.yaml`, `armId` mismatch (`<id>` vs `mcp:<id>`), running uninstalled tools |
