# Reference: Working Backwards PR/FAQ, Unique Advantage `Biz-Stack` & Cognitive Debiasing Rubric

## 1. Concept-Type Framing Matrix (Avoid Forcing Venture SaaS onto Everything)
| Concept Archetype | Customer FAQ Pressure Focus | Internal FAQ Pressure Focus | Primary Success Signal |
| :--- | :--- | :--- | :--- |
| **`COMMERCIAL_SAAS`** | Willingness to pay, switching cost vs named competitor (`[@research:COMP-*]`), trust/security | Unit economics (inference/infra COGS vs ARPU), distribution wedge, compliance | Revenue / Paid conversion & retention |
| **`INTERNAL_PLATFORM`** | Operator ergonomics, migration from legacy scripts, zero workflow disruption | Maintenance burden, integration with existing auth/DB (`[@adr:*]`), blast radius | Cycle-time reduction & error-rate drop |
| **`OPEN_SOURCE_TOOL`** | 5-minute DX onboarding, zero-config portability, clear plugin/adapter extensibility | Dependency weight, backward compatibility, deterministic test gate coverage | Adoption velocity & contributor/integration friction |
| **`BROWNFIELD_FEATURE_OR_PIVOT`** | Why existing users care now, zero breaking change to current workflows | Schema/API expand-contract safety, tenant isolation, debt vs velocity | Feature activation without core regression |

## 2. Unique Advantage `Biz-Stack` & Blue Ocean ERRC Grid
A feature list is not a strategy. `idea-challenger` MUST evaluate and document:
1. **Blue Ocean ERRC Grid:**
   - **Eliminate:** Which industry-standard bloat or dark pattern do we completely remove?
   - **Reduce:** What over-engineered complexity do we strip down below industry average?
   - **Raise:** Which reliability, speed, or UX dimension do we push 10x above competitors?
   - **Create:** What net-new capability or workflow integration do we introduce?
2. **The 5-Layer `Biz-Stack` (Business Analogue to Tech Stack):**
   - **Acquisition Wedge:** How users discover and adopt the first slice with minimal friction.
   - **Monetization / Value Capture:** How pricing or resource allocation scales with user value.
   - **Workflow Lock-In / Switching Cost:** Why users stay after 90 days (SSOT state, history, integrations).
   - **Compounding Loop:** How usage improves quality, speed, or organizational memory (`experiences.jsonl`).
   - **Moat Erosion Risks:** What technological shift (e.g., foundation model commoditization) could erase the edge, and how we defend against it.

## 3. Cognitive Debiasing & Pre-Mortem Checklist (Consolidated from `cognitive-debias-guardian` & `unknowns-scanner`)
In `specs/research/ae-rounds/AE-R01-initial.md`, explicitly test for:
- **Confirmation Bias:** Did we cherry-pick market research while ignoring a dominant incumbent feature?
- **Sunk-Cost / Ike-Bana Bloat:** Are we keeping a complex subsystem in Phase 1 only because we brainstormed it in Stage D1?
- **Pre-Mortem Tigers vs Paper Tigers:**
  - *Tiger (Real Fatal Risk):* High-probability failure mode (e.g., LLM latency/token cost blowing up multi-tenant margins, or unverified 3rd-party API rate limit) -> MUST promote a concrete mitigation to `[@fr:*]` or `[@adr:*]`.

## 4. Stage D3 Exit Verdicts
- **`FORGED` (`D3_FORGED_READY_FOR_PRD`):** All 4 research tracks align, PR/FAQ survives red-team objections, and all `P0` `[AGENT_INFERRED]` claims in `[@epistemic:d3-challenge-and-prfaq]` have been clarified by the user -> Ready to invoke `sync-prd-roadmap` (via composite outcome `specs/product/strategy-and-discovery.md`).
- **`NEEDS_HEAT` (`Return to Stage D2`):** Critical evidence gap remains -> Route back to `deep-research` or `absorb-repo`.
- **`CRACKED` (`Return to Stage D1 Pivot`):** Core value proposition or unit economics falsified by research -> Route back to `idea-elicitor-and-brainstormer` with pivot options.
