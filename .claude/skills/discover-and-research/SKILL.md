---
name: discover-and-research
version: "2.9.0"
category: product-discovery
binds_flow: discovery-and-elicitation
control_mode: stage_gated_epistemic
default_hitl_profile: interactive
composes_skills: [absorb-repo, clarify-intent, idea-elicitor-and-brainstormer, deep-research, idea-challenger]
description: "Orchestrates Stage 1 product discovery from intent clarification and deep research through PR/FAQ challenge into verified artifacts. Use when taking a new idea to PRD readiness. For brownfield repos use bootstrap."
use_when:
  - Taking a greenfield product premise or brownfield feature/pivot initiative through stage-gated discovery (`D0 -> D1 -> D2 -> D3`)
  - Synthesizing validated problem baselines, empirical research deltas, and Working Backwards PR/FAQ into `specs/product/strategy-and-discovery.md`
do_not_use_when:
  - Fast standalone intent sharpening on a bounded request without multi-wave research or PR/FAQ forging (use `clarify-intent`)
  - Standalone repository absorption or post-discovery PRD/Epic roadmap decomposition (use `absorb-repo` or `sync-prd-roadmap`)
provides_contracts: [file:specs/product/strategy-and-discovery.md, schema:epistemic-ledger.v2]
consumes_contracts: [file:iwish.config.yaml, file:specs/research/repo-dna-baseline.md, file:specs/product/d1-elicitation-and-brainstorm.md, file:specs/research/deep-research-synthesis.md, file:specs/product/d3-challenge-and-prfaq.md, file:specs/research/ae-rounds/AE-R01-initial.md]
outputs: [specs/product/strategy-and-discovery.md, specs/PRODUCT.md]
---

# `discover-and-research` — Stage 1 Master Discovery Orchestrator (`D0 -> D3`)

## 1. Pattern 5.1 Leaf-to-Outcome Orchestrator (`binds_flow: discovery-and-elicitation`)
Coordinates Stage 1 leaf capabilities into the single canonical strategy outcome **`specs/product/strategy-and-discovery.md`** (`[@spoke:strategy-and-discovery]`, instantiated from `templates/spokes/product/strategy-and-discovery.template.md`) and promotes locked product baselines to `specs/PRODUCT.md`:
- **Wave-Stepped Dispatch (`Pattern 5.3`):** Run `iwish brief discover-and-research` (or `iwish_brief(flow_id="discovery-and-elicitation")`) to load Active Wave `1` into the Turn-Tail Recency Zone, require concise `mode:return-to-caller` worker receipts (record 1-line `skip_rationale` if skipped), and advance fail-closed via `iwish brief discover-and-research --wave next` (`0` unresolved `STOP_BLOCKER` findings or missing wave artifacts).
- **Orchestrator `Floor + Freedom` Rule:** Coordinate waves, pass frozen upstream context digests, and reconcile `Explicit Assumptions Made` across subagents — never substitute orchestrator summaries for reading leaf `SKILL.md` contracts (`absorb-repo`, `clarify-intent`, `idea-elicitor-and-brainstormer`, `diverge-idea`, `curate-references`, `deep-research`, `idea-challenger`). At `CS >= 7` or high uncertainty, freely expand with `diverge-idea` lateral exploration and `curate-references` library hygiene so zero placeholder stubs remain active in `specs/library/`.
1. **D0 Brownfield / Greenfield Grounding (`absorb-repo`):** Resolves `project_mode` from `iwish.config.yaml` / `specs/index.yaml`. Brownfield extracts verified facts from existing hubs/code into `specs/research/repo-dna-baseline.md` as `[USER_CONFIRMED]` (`Brownfield Verified (<file_path>)`) scoped to the **Initiative Delta & Blast Radius**; Greenfield seeds from user-stated facts.
2. **D1 Intent Framing & Divergent Brainstorm (`clarify-intent` -> `idea-elicitor-and-brainstormer`):** Sharpens convergent scope and synthesizes `>= 2` orthogonal approaches, Anti-Goals, Reverse Cost-Pricing, and Coaching Notes into `specs/product/d1-elicitation-and-brainstorm.md`.
   - **Idempotent `USER_ALIGNED` Reuse Guard:** When a fresh `USER_ALIGNED` intent brief (`.iwish/state/scratch/intent-brief.md`) or D1 leaf (`specs/product/d1-elicitation-and-brainstorm.md`) with matching scope already exists, reuse confirmed decisions directly and skip redundant Checkpoint #1 re-interrogation.
3. **D2 Causal Empirical Research (`deep-research`):** Executes `market-domain-research`, `competitor-teardown`, `awesome-re`, `rea`, `absorb-repo`, and `tech-solution-research` into `specs/research/deep-research-synthesis.md`.
4. **D3 Adversarial Hardening (`idea-challenger`):** Stress-tests the D1+D2 thesis via Working Backwards PR/FAQ (`[@strategy:PR-HEADLINE]`), `Biz-Stack` moat, ERRC Grid, and counter-evidence into `specs/product/d3-challenge-and-prfaq.md` & `specs/research/ae-rounds/AE-R01-initial.md`.
- **Standalone-First Parity:** Can enter mid-stream when partial leaves already exist on disk, recording absent upstream inputs under `degraded_inputs` while enforcing 3-tier epistemic provenance (`[USER_CONFIRMED] | [USER_AWARE_ASSUMPTION] | [AGENT_INFERRED]`, where every `[AGENT_INFERRED]` item carries a concrete user clarification question).

## 2. Stage-Gated Anti-Steamroller Checkpoints (`D1 -> D2 -> D3`)
- **Checkpoint #1 (`discovery.d1_brainstorm_checkpoint` — D1 Lock):** Confirm user alignment (`USER_ALIGNED`) on `>= 2` orthogonal options, Anti-Goals, Reverse Cost-Pricing (`[@strategy:REVERSE-PRICING]`), and `[AGENT_INFERRED]` questions before dispatching D2 external research (skipped idempotently when already `USER_ALIGNED` for the active scope).
- **Checkpoint #2 (`discovery.d2_research_checkpoint` — Evidence Delta):** Consult project reference slices (`iwish_reference_slice` or `specs/_index/library.yaml` when present) first; surface the **Evidence Delta Summary** distinguishing `[VALIDATED BY [@research:*]]` vs `[REFUTED BY [@research:*]]` (`Keep with Pivot | Modify Scope | Drop`), 3-tier competitor gaps, and build-vs-adopt trade-offs before D3 challenge.
- **Checkpoint #3 (`discovery.d3_prfaq_forged_checkpoint` — Forged Strategy Lock):** Present Challenge Verdict (`FORGED | NEEDS_HEAT | CRACKED`), Working Backwards PR/FAQ, `Biz-Stack` moat, and `AE-R01-initial.md` counter-evidence. Lock `D3_FORGED_READY_FOR_PRD` and synthesize `specs/product/strategy-and-discovery.md` (`[@epistemic:strategy-and-discovery]`) only after explicit user confirmation with zero unresolved `[AGENT_INFERRED]` blockers.

## 3. Canonical Templates & Standards
- Composite Strategy Template: `templates/spokes/product/strategy-and-discovery.template.md`
- High-Bar Depth Scaling & Exemplar Standards: `specs/QUALITY_AND_RELEASE.md` (`[@pattern:HIGH-BAR-EXEMPLARS]`)
