---
name: deep-research
version: "2.9.0"
category: product-discovery
binds_flow: deep-research
control_mode: stage_gated_epistemic
default_hitl_profile: milestone
composes_skills: [market-domain-research, competitor-teardown, curate-references, tech-solution-research, awesome-re, rea, absorb-repo]
description: "Orchestrates causal 3-wave market, competitor, prior-art RE, and tech-solution research into `deep-research-synthesis.md` artifacts. Use when running comprehensive pre-PRD research. For full Stage 1 discovery use discover-and-research."
use_when:
  - Validating or refuting Stage D1 `[USER_AWARE_ASSUMPTION]` and `[AGENT_INFERRED]` claims across Market, Competitor, RE/Prior-Art, and Tech Solution waves
  - Synthesizing empirical build-vs-adopt verdicts, pricing benchmarks, and compliance constraints before locking architecture or PRD
do_not_use_when:
  - Conversational intent sharpening or Stage D1 problem framing before hypotheses exist (use `clarify-intent` or `idea-elicitor-and-brainstormer`)
  - Standalone prior-art catalog lookup, single-target binary/repo inspection, or PR/FAQ red-teaming (use `awesome-re`, `rea`, `absorb-repo`, or `idea-challenger`)
provides_contracts: [file:specs/research/deep-research-synthesis.md, file:specs/research/market-domain-research.md, file:specs/research/competitor-teardown.md, file:specs/research/re-and-prior-art-evidence.md, file:specs/research/tech-solution-research.md, file:specs/product/strategy-and-discovery.md#d2-delta]
consumes_contracts: [file:specs/product/d1-elicitation-and-brainstorm.md]
outputs: [specs/research/deep-research-synthesis.md, specs/research/market-domain-research.md, specs/research/competitor-teardown.md, specs/research/re-and-prior-art-evidence.md, specs/research/tech-solution-research.md]
---

# `deep-research` — Causal 3-Wave Deep Research & Context-Guarded Synthesis

## 1. Context-Guarded 3-Wave Orchestration (`binds_flow: deep-research`)
Coordinates causal empirical waves (`Pattern 5.1` leaves -> composite outcome `specs/research/deep-research-synthesis.md`, `[@spoke:deep-research-synthesis]`, `[@research:SYNTH-01]`) while enforcing **`guard-the-context-window` isolation**:
- **Wave-Stepped Dispatch (`Pattern 5.3`):** Run `iwish brief deep-research` to load the active empirical wave into the Turn-Tail Recency Zone, collect concise `mode:return-to-caller` scout receipts (`scoped_research_scout`; record 1-line `skip_rationale` if skipped), and advance fail-closed via `iwish brief deep-research --wave next`.
- **Subagent Context Firewall & Mandatory Leaf `SKILL.md` Execution (`guard-the-context-window`):** Heavy raw source reading, scraped pages, GitHub Layer-3 source inspection, and RE probe dumps stay inside wave subagents and `.iwish/state/scratch/research/`. Never collapse all waves into a single summary pass that skips leaf contracts — each wave worker MUST open and execute its dedicated leaf `SKILL.md` (`skills/market-domain-research/SKILL.md`, `skills/competitor-teardown/SKILL.md`, `skills/awesome-re/SKILL.md` / `skills/rea/SKILL.md`, `skills/tech-solution-research/SKILL.md`), returning verified primary-source citations, `[@research:*]` anchors, explicit assumptions, and unresolved gaps to the parent synthesizer while freely expanding with additional searches or `curate-references` when needed.
- **Pre-Search Scope Check & Standalone-First Parity:** Inspect the project reference index (`iwish_reference_slice` or `specs/_index/library.yaml` when present) and D1 baseline first (clarifying ambiguous `Research Depth`, `Target Geography/Market`, or `adaptive_wave_skip` scope inline). When run standalone without Stage D1, emit `degraded_inputs: ["missing_d1_baseline"]` and ground hypotheses directly against primary external sources.
- **Brownfield Fresh-Research + Legacy Merge Rule (`G-NO-WIPE`):** In `mode: brownfield` (or whenever legacy research docs exist in `.iwish/state/brownfield-doc-inventory.json`, `specs/research/**`, or `docs/**`), **never skip research waves just because old research exists**. Run all empirical waves (`Wave 1 -> Wave 2 -> Wave 3 -> Synthesis`) for latest primary-source truth, then compare and merge against prior brownfield research — marking each prior finding **`RETAINED`** (still valid), **`UPDATED` / `SUPERSEDED`** (stale, replaced with dated evidence), alongside **`NET_NEW`** findings so `specs/research/*` always combines latest updates with still-valuable project history.
1. **Wave 1 (`market-domain-research` -> `specs/research/market-domain-research.md`):** Sizes TAM/SAM/SOM, Value Chain `> 40%` Margin Pool, Reverse Cost-Pricing WTP, compliance invariants, category-matched Evidence Channel plan, and verified player roster.
2. **Wave 2 + Empirical RE (`competitor-teardown` -> `specs/research/competitor-teardown.md`; `awesome-re` / `rea` / `absorb-repo` -> `specs/research/re-and-prior-art-evidence.md`):** Evaluates competitors across `>= 9` dimensions and runs Gate 0 `OFFICIAL_API_PREFERRED` -> Gate 1 `awesome-re` prior-art triage (`ADOPT_PRIOR_ART` -> `absorb-repo` vs `ESCALATE_TO_REA` -> `rea` behavioral specs `ev_*`/`unk_*`).
3. **Wave 3 (`tech-solution-research` -> `specs/research/tech-solution-research.md`):** Screens `>= 4` options via the 5-Stage `Solution-Sources` funnel (`discover -> enrich -> trust-check -> deep-dive -> recommend`) into the 6 canonical verdicts under Wave 1/2 constraints.

## 2. Domain Minimum Floor
1. **Causal Dependency & Anti-Bias Channels:** Wave 2 player selection and Wave 3 architectural constraints MUST trace to Wave 1 market/compliance findings and RE evidence; select feedback channels by product category (never force B2B SaaS review sites onto DevTools, SDKs, or local mobile apps).
2. **Hard Solution & Clean-Room Guards:** Enforce Anti-Lazy Early-Stop, Zero `README`-Only Verdicts (require Layer-3 source inspection), `REFERENCE_ONLY` Option, Weak-Candidate-Pool Checkpoint, and Clean-Room Specification Firewall (`rea` emits behavioral contracts only, zero copied decompiled code).
3. **Primary-Source Triangulation & Disconfirming Queries:** Verify pricing, limits, compliance, and API claims against primary docs/RFCs/repos, run explicit disconfirming queries (*why approach fails in production*, *hidden scaling/egress costs*), and escalate hypotheses with confidence `< 0.50`.
4. **Pattern 5.1 Decision Fidelity & Honest Evidence Delta:** Preserve every user-confirmed scope choice, rejected candidate (`rejection-reasons`), and high-impact `[@research:*]` anchor in `specs/research/deep-research-synthesis.md`, and record `[VALIDATED BY [@research:*]]`, `[REFUTED BY [@research:*]]` (`Keep with Pivot | Modify Scope | Drop`), and `[AGENT_INFERRED]` deltas in `specs/product/strategy-and-discovery.md` (`#d2-delta`) when in discovery.

## 3. Pre-Read Craft References (Mandatory Read as Baseline & Inspiration — Never a Rigid Template or Ceiling)
Read these references before authoring to ground minimum empirical floors and draw methodological inspiration, while freely adapting structure and expanding depth to fit the domain:
- [four-track-research-and-solution-sources.md](references/four-track-research-and-solution-sources.md) — Causal 3-Wave topology, RE gates, 5-Stage Solution-Sources funnel & triangulation rules.
- [gold-standard-exemplar.md](references/gold-standard-exemplar.md) — Exemplar `deep-research-synthesis.md` & leaf evidence slices.
