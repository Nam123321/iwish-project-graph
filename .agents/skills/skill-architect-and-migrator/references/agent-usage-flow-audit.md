# Agent Usage Flow Pre-Flight for External Skill & Agent Repositories

## 1. Why Static File Counts & Lexical `SOI` Alone Fail on External Skill Repos
Running `iwish skill analyze-group` without a behavioral pre-flight produces two systematic blind spots on external skill collections (such as book-derived skill libraries, plugin marketplaces, or multi-agent prompt packs):
1. **Cross-Taxonomy Vocabulary Drift (`SOI -> 0.0` Illusion):** External skills written in author/book terminology (*"Mom Test", "Write Skew", "Sprout Class", "Circuit Breaker", "Van Westendorp"*) often score near-zero lexical Jaccard overlap against I-Wish operational terms (*"Stage D1 Leaf", "Hub #2 Phasing", "Epistemic Ledger"*) even when governing the exact same SDLC decision point. Blindly treating `SOI < 0.30` as *"create 50+ standalone canonical skills"* floods `.iwish/skill-registry.yaml` and degrades routing precision.
2. **Pseudo-Atomic Metaskills:** External skills frequently bundle 5–6 sequential phases, private plan trackers (`docs/<SKILL>-PLAN.md`), and cross-document mutation rules inside a single `SKILL.md` with zero declarative flow spec. Importing them raw as Branch A atomic skills violates `G-ANTI-PSEUDO-ATOMIC` and bypasses Plane B SSOT gates.

---

## 2. Mandatory 3-Step Pre-Flight Gate (Before `analyze-group` Disposition Lock)
Whenever `skill-architect-and-migrator` evaluates an external repository, plugin pack, or multi-skill bundle:

1. **Step 1 — Prior-Art, Protocol & Binary/Source Triage:**
   - Check `/awesome-re` and `iwish_reference_slice` (plus project `specs/_index/library.yaml` when initialized in the target repository) first; consult `iwish://protocol/skill-flow-and-binding-spec.md` for V10 6-Unit placement (`Framework Dev Mode` vs `Project Mode`).
   - Route compiled/bundled/obfuscated artifacts to `/rea`; for readable source/skill repos (`Raw Source-Repo Skip Guard`), require `/absorb-repo`'s **`Agent Usage Flow & Runtime Mechanics Dissection`** (or execute it inline here if invoked standalone) before locking any `CREATE_SKILL` / `MERGE` disposition.
2. **Step 2 — Root Orchestration & Runtime Mechanics Audit (Pillars `a..d`):**
   Inspect `CLAUDE.md`, `AGENTS.md`, `.cursorrules`, `.claude-plugin/marketplace.json`, `.well-known/agent-skills/index.json`, build/symlink projection scripts (`scripts/generate-plugins.sh`, `scripts/sync-ide-skills.sh`), and cross-skill artifact registries (`docs/ARTIFACT-REGISTRY.md`):
   - **(a) Context Loading & Prompt Hygiene:** Measure always-on token cost vs. on-demand `SKILL.md` vs. point-of-need `references/*.md` pointers, reproducible `0-10` diagnostic rubrics, and 4th-sentence Negative Sibling Routing in `description`.
   - **(b) Runtime State Machine & Cross-Skill Artifact Contracts:** Map private journey trackers (`pending | in-progress | awaiting-evidence | done | deferred | skipped`) and shared `docs/*.md` section-heading contracts onto I-Wish canonical `specs/*.md` Hubs/Spokes + semantic anchors (`[@fr:*]`, `[@adr:*]`, `[@entity:*]`, `[@pattern:*]`).
   - **(c) HITL & Empirical Evidence Pause Mechanics:** Preserve hard empirical gates (*"silent decision = defect"*, `awaiting-evidence` pauses for missing profiler traces, characterization tests, or real customer facts) by binding them to I-Wish **`Unified Inline Ask`** (`ask_question`) and the 3-Tier Epistemic Ledger.
   - **(d) 4-Way+ Integration Trade-Off Matrix & First-Person Agent Ergonomics Verdict:** Compare full merge, reference-only, core enrichment, lazy skill-packs, and hybrid topologies from the executing agent's runtime perspective.
3. **Step 3 — 5-Topology Packaging Selection & Mandatory `ask_question` Gate:**
   - Route external capabilities across the 5 canonical topologies instead of forcing a binary keep/drop choice:
     | Topology | Target Location | When to Choose | Baseline Prompt Cost |
     | :--- | :--- | :--- | :--- |
     | `ABSORB_KNOWLEDGE` | `specs/library/absorbed/<slug>/repo-dna.md` | Reference architecture / research benchmark only | `0` tokens |
     | `ENRICH_EXISTING` | `skills/<existing-id>/SKILL.md` + `references/*.md` | High semantic overlap with an existing Core-30 I-Wish skill; sharpens domain rubrics | `0` extra skill slots |
     | `LAZY_SKILL_PACK` | `.iwish/skill-packs/<domain>/*.md` + `pack-registry.yaml` | Specialized domain mental models (DDIA, DDD, Legacy Seams, Pricing, UX Hierarchy) needed only on specific tasks | `0` tokens until pulled |
     | `COMPOSITE_FLOW_ADAPTER` | `skills/<id>/SKILL.md` (or `.iwish/skills/`) + `.iwish/flows/<id>.yaml` | Multi-phase stateful engineering journeys with `awaiting-evidence` gates (`exposure: jit_only` by default) | `0` tokens (if `jit_only` / pack) |
     | `FULL_MERGE` | `.iwish/skills/<new-id>/SKILL.md` (or `skills/` in Dev Mode) + `.iwish/bindings.yaml` | Genuinely orthogonal capability (`true semantic SOI < 0.30`) packaged as `exposure: jit_only` (only core Tier-0 entrypoints use `tier0_priority` inside the `<= 3,600`-char budget) | `0` Tier-0 chars (`jit_only`) |
   - **Mandatory `ask_question` Confirmation:** Present the Topology Trade-Off Matrix and First-Person Agent Ergonomics Verdict via **`Unified Inline Ask`** (`ask_question` with `(Recommended)` first, pause-to-read choices, and Manual Input) BEFORE mutating any file under canonical `skills/`.
