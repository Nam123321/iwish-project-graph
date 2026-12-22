---
name: idea-elicitor-and-brainstormer
version: "2.9.0"
category: product-discovery
aliases: [idea-elicit, brainstorm, idea-discover]
binds_flow: idea-elicitation-and-brainstorm
control_mode: stage_gated_epistemic
default_hitl_profile: interactive
composes_skills: [clarify-intent, diverge-idea]
description: "Orchestrates Stage D1 convergent intent clarification and divergent ideation into `d1-elicitation-and-brainstorm.md` artifacts. Use when framing and expanding a greenfield premise. For full Stage 1 discovery use discover-and-research."
use_when:
  - Brainstorming a greenfield 0-to-1 product concept or framing a brownfield feature/pivot initiative before empirical research
  - Synthesizing Stage D1 problem premises, Anti-Goals, divergent solution approaches, Reverse Cost-Pricing, and epistemic claims
do_not_use_when:
  - Quick convergent intent sharpening on a bounded task without divergent ideation or D1 leaf synthesis (use `clarify-intent`)
  - Multi-wave external market, competitor, prior-art, or technical solution research (use `deep-research` or `absorb-repo`)
  - Adversarial Working Backwards PR/FAQ red-teaming or PRD/roadmap decomposition (use `idea-challenger` or `sync-prd-roadmap`)
provides_contracts: [file:specs/product/d1-elicitation-and-brainstorm.md#d1, schema:epistemic-ledger.v2]
consumes_contracts: [file:iwish.config.yaml, schema:idea-survivors-ledger.v1]
outputs: [specs/product/d1-elicitation-and-brainstorm.md]
---

# `idea-elicitor-and-brainstormer` — Stage D1 Premise & Divergent Option Synthesis

## 1. Separated Convergent-then-Divergent Pipeline (`binds_flow: idea-elicitation-and-brainstorm`)
Eliminates convergent-vs-divergent goal conflict by orchestrating three distinct cognitive phases into Pattern 5.1 Stage D1 Leaf **`specs/product/d1-elicitation-and-brainstorm.md`** (`[@spoke:d1-elicitation-and-brainstorm]`, `templates/spokes/product/d1-elicitation-and-brainstorm.template.md`):
- **Wave-Stepped Dispatch (`Pattern 5.3`):** Run `iwish brief idea-elicitor-and-brainstormer` (or `iwish_brief(flow_id="idea-elicitation-and-brainstorm")`) to load the active wave into the Turn-Tail Recency Zone, require concise `mode:return-to-caller` worker receipts (record 1-line `skip_rationale` if skipped), and step fail-closed via `iwish brief idea-elicitor-and-brainstormer --wave next`.
1. **Convergent Premise Framing (`clarify-intent`):** Grounds existing brownfield facts (`[USER_CONFIRMED]` citing `Brownfield Verified (<file_path>)`) or greenfield struggling circumstances, 5 Mom Test Lenses, and explicit Phase-1 **Anti-Goals** (reusing any fresh `USER_ALIGNED` `.iwish/state/scratch/intent-brief.md` without re-asking settled questions).
2. **Divergent Lateral Ideation (`diverge-idea`):** Explores orthogonal mechanisms and Blue Ocean non-customer angles in read-only scratch `.iwish/state/scratch/ideation-*.jsonl` before filtering.
3. **D1 Leaf Synthesis & Alignment:** Converges `>= 2` genuinely orthogonal options (`Option A / Option B / ...`) with trade-offs, **Reverse Cost-Pricing** (`[@strategy:REVERSE-PRICING]`), **Undo / Rollback Plan**, Coaching Notes, and 3-tier Epistemic Ledger for mandatory D1 user alignment (`USER_ALIGNED`).
- **Standalone-First Parity:** Works directly from a raw prompt or brownfield repo without prior artifacts, logging missing context as `[AGENT_INFERRED]` or `degraded_inputs`.

## 2. Domain Minimum Floor
1. **Anti-Compliment Mom Test, 4 JTBD Switch Forces & Non-Customer Demand:**
   - **Greenfield:** Map all **4 JTBD Switch Forces** (`Push + Pull > Anxiety + Inertia`, distinguishing *Big Hire* signup from *Little Hire* repeated usage against status-quo/spreadsheets/non-consumption), analyze **Blue Ocean Three Tiers of Non-Customers** (`Soon-to-be`, `Refusing`, `Unexplored`), and cover all 5 Mom Test Lenses using past-fact behavioral evidence (see [mom-test-and-jtbd-diagnostic.md](references/mom-test-and-jtbd-diagnostic.md) and [mom-test-5-lenses-and-brainstorm.md](references/mom-test-5-lenses-and-brainstorm.md)).
   - **Brownfield:** Skip settled lenses; focus strictly on **Initiative Delta, Blast Radius** (`[@entity:*]`, `[@api:*]`, `[@adr:*]`), **Deletion Test**, **Tracer Bullet Check**, and the 6 architectural red flags.
   - **`awaiting-evidence` Anti-Fabrication Guard:** Never invent customer quotes, interview counts, or synthetic WTP numbers; tag unverified demand as `[USER_AWARE_ASSUMPTION]` or `[AGENT_INFERRED]` with `awaiting-evidence` and `>= 3` past-fact Mom Test verification questions.
2. **Anti-Sycophancy, Pre-Metrics Unknowns & 5 Pushback Templates:** Ban empty praise; surface **Adjacent Spaces to Explore** (`billing`, `RBAC`, `offline sync`, `search`) before locking Lens 5 metrics; stress-test premises across all **5 Pushback Question Templates** (*Strongest Argument Against*, *Most Likely Production Failure*, *Unquestioned Premise*, *Who Suffers*, *Competitor / Status-Quo Counter-Move*) while honoring explicit user *"keep"* overrides.
3. **Reverse Cost-Pricing, Undo Plan, Coaching Notes & `0–10` Rigor Scorecard:**
   - Model `Fixed Base + Variable AI/Queue/Storage Drivers -> Target Margin (e.g., Cost x 2.0–3.0) -> Commercial Packaging (seat-based with fair-use pool | pay-as-you-go credits | hybrid base + usage)` and a concrete **Undo / Rollback Plan** (see [gold-standard-exemplar.md](references/gold-standard-exemplar.md)).
   - Score the **`0–10` Elicitation Rigor Scorecard**, persist rejected paths in `<!-- coaching-notes-stage-1 -->`, and classify claims in the 5-column `[@epistemic:d1-elicitation-and-brainstorm]` table using the exact `iwish epistemic` parser-contract row syntax before Stage D2:
     `| \`EP-01\` | <Claim statement> | \`[USER_CONFIRMED | USER_AWARE_ASSUMPTION | AGENT_INFERRED]\` | <Source or file> | **Clarification Question for User:** <Question?> (or —) |`

## 3. References
- [mom-test-and-jtbd-diagnostic.md](references/mom-test-and-jtbd-diagnostic.md) — Past-fact Mom Test framing, 4 JTBD Switch Forces & `0–10` Rigor Scorecard.
- [mom-test-5-lenses-and-brainstorm.md](references/mom-test-5-lenses-and-brainstorm.md) — 5 Discovery Lenses, Quick Design Check, Brownfield Deletion/Tracer tests & 5 Pushback Templates.
- [gold-standard-exemplar.md](references/gold-standard-exemplar.md) — Exemplar D1 leaf structure, Reverse Cost-Pricing & Coaching Notes.
