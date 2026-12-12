---
name: idea-challenger
version: "2.9.0"
category: product-discovery
description: "Audits product premises via Working Backwards PR/FAQ, unit economics, moat defense, and ERRC anti-goals into challenge artifacts. Use when stress-testing viability before PRD lock. For brainstorming use diverge-idea."
do_not_use_when:
  - Running initial Stage D1 5-Lens user elicitation or convergent intent sharpening -> use `idea-elicitor-and-brainstormer` or `clarify-intent`
  - Gathering raw external market, competitor, or technical evidence -> use `deep-research`
provides_contracts:
  - file:specs/product/d3-challenge-and-prfaq.md#d3
  - file:specs/research/ae-rounds/AE-R01-initial.md
  - anchor:[@strategy:PR-HEADLINE]
outputs:
  - specs/product/d3-challenge-and-prfaq.md
  - specs/research/ae-rounds/AE-R01-initial.md
---

# `idea-challenger` — Working Backwards PR/FAQ, `Biz-Stack` & Red-Team Challenger

## 1. Primary Goal, Candor Principle & Standalone-First Parity
Stress-test product or pivot theses into `specs/product/d3-challenge-and-prfaq.md` (`[@spoke:d3-challenge-and-prfaq]`) and `specs/research/ae-rounds/AE-R01-initial.md`, enforcing **`candor over sycophancy` (`No is an acceptable answer`** whenever unit economics, differentiation, or evidence crack under scrutiny).
- **Standalone-First Parity:** Works `100%` standalone on any direct thesis, pitch, or Brownfield pivot; when Stage D1/D2 leaves are absent, record `degraded_inputs: ["missing_d1_or_d2_leaves"]` and flag unverified premises in `[@epistemic:d3-challenge-and-prfaq]` (`NEEDS_HEAT`) rather than inventing citations.

## 2. Working Backwards `PR/FAQ`, `ERRC Grid` & `>= 3-persona` Red-Team Protocol
1. **Archetype Calibration (`Greenfield` vs. `Brownfield`):** Frame objections around `COMMERCIAL_SAAS | INTERNAL_PLATFORM | OPEN_SOURCE_TOOL | BROWNFIELD_FEATURE_OR_PIVOT` (testing switching/CAC/LTV for `0-to-1` vs tenant migration, backward compatibility, and cannibalization for `Brownfield`).
2. **Evidence-Anchored `PR/FAQ`, Competitor Blind-Spot Exploitation, `Biz-Stack` & `ERRC Grid` (`[@pattern:HIGH-BAR-EXEMPLARS]`):**
   - Author `specs/product/d3-challenge-and-prfaq.md` (`templates/spokes/product/d3-challenge-and-prfaq.template.md`): Press Release (`[@strategy:PR-HEADLINE]`, `[@strategy:PROBLEM]`, `[@strategy:VALUE-PROP]`), hard Customer FAQ, and hard Internal Builder FAQ citing `[@research:MKT-*]`, `[@research:COMP-*]`, and `[@research:TECH-*]`.
   - Explicitly map **Competitor Blind-Spot Exploitation**: how the product exploits unaddressed structural weaknesses from the 7–10 Competitor Matrix while circumventing incumbents' distribution channels.
   - Map the Blue Ocean **ERRC Grid** (`Eliminate / Reduce / Raise / Create`), the 5-Layer `Biz-Stack` moat, Kim & Mauborgne's 4-step **commercial sequence** (`Buyer Utility -> Strategic Price -> Target Cost -> Adoption Hurdles`), and peak-usage Reverse Cost-Pricing margin resilience.
3. **`>= 3-persona` Adversarial Round (`AE-R01`), Epistemic Contract & Checkpoint D3 Verdict:**
   - Run a `>= 3-persona` Red-Team debate in `specs/research/ae-rounds/AE-R01-initial.md` (`templates/spokes/research/ae-round.template.md`) wired to **`Core-5 + Lenses`** (*Skeptical Customer/Competitor PM* via `iw-planner` + `product-analyst`, *Systems & FinOps Architect* via `iw-planner` + `system-architect`, and *Pre-Mortem Feasibility Auditor* via `iw-auditor` + `eng-manager` / `ddd-security`) challenging `>= 3` fatal failure hypotheses and promoting mitigations in `promoted_to` (`G-DECISION-PROMOTION`).
   - Update the 5-column Epistemic Ledger (`[@epistemic:d3-challenge-and-prfaq]`) using the exact `iwish epistemic` row syntax:
     `| \`EP-01\` | <Claim statement> | \`[USER_CONFIRMED | USER_AWARE_ASSUMPTION | AGENT_INFERRED]\` | <Source or citation> | <Clarification Question for User or —> |`
   - **Post-Challenge YAGNI Scope-Pruning Check:** After Red-Team rounds finish, run an explicit pruning pass removing speculative "just-in-case" subsystems or premature abstractions added defensively during debate before locking `D3_FORGED_READY_FOR_PRD`.
   - Present the candid verdict (`FORGED | NEEDS_HEAT | CRACKED`) for user confirmation at Checkpoint D3 before locking `D3_FORGED_READY_FOR_PRD`.

## 3. References
- [prfaq-and-biz-stack-rubric.md](references/prfaq-and-biz-stack-rubric.md)
