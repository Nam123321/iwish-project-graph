---
name: market-domain-research
version: "2.9.0"
category: product-discovery
description: "Evaluates TAM/SAM/SOM sizing, buyer willingness-to-pay, and regulatory compliance into `market-domain-research.md` artifacts. Use when quantifying domain demand pre-PRD. For rival teardowns use competitor-teardown."
do_not_use_when:
  - Executing 9-dimension competitor teardowns and GTM attack vectors after players are known -> use `competitor-teardown`
  - Screening OSS libraries, frameworks, or architectural options via the 5-stage solution funnel -> use `tech-solution-research`
provides_contracts:
  - file:specs/research/market-domain-research.md
  - anchor:[@spoke:market-domain-research]
outputs:
  - specs/research/market-domain-research.md
---

# `market-domain-research` — Empirical Market, Unit Economics & Domain Landscape

## 1. Primary Goal & Standalone-First Parity
Quantify market demand, verify `Value Chain` `Margin Pool` capture and willingness-to-pay against Reverse Cost-Pricing floors, map domain/regulatory invariants, and emit an empirically grounded player roster into `specs/research/market-domain-research.md` (staging raw dumps in `.iwish/state/scratch/research/market-domain-*`).
- **Standalone-First Parity:** Works `100%` standalone without a Stage D1 baseline (`degraded_inputs: ["missing_d1_baseline"]`) by grounding geography, buyer segment, and COGS baselines from the user prompt and `iwish.config.yaml` rather than fabricating figures.

## 2. Cognitive Methodology & Epistemic Rigor (`measured | inferred | guess`)
1. **Anti-Bias Evidence Channel Selection:** Select `>= 3` domain-authentic classes from the **Evidence Channel Taxonomy** (never forcing B2B SaaS review sites onto DevTools, CLIs, or mobile utilities), and tag every quantitative claim explicitly as **`measured | inferred | guess`** with primary-source citations.
2. **Demand Sizing, Non-Customers & Unit Economics (`[@research:MKT-*]`, `[@research:REVERSE-COST-PRICING]`):**
   - Triangulate bottom-up and top-down TAM/SAM/SOM with `>= 2` explicit adoption/demand headwinds, and size non-consumption across Kim & Mauborgne's **Three Tiers of Non-Customers** (`Soon-to-be`, `Refusing`, `Unexplored`).
   - Map the industry **Value Chain** and enforce the **`> 40%` Addressable Margin Pool** Gate (flagging commodity traps at `<= 40%`), compute the **Value-Uplift Multiplier** (`Output Value / Total Buyer Input Cost`, flagging `< 3x` switching wedges), and cross-check WTP against COGS floors (`< 70%` SaaS/token gross margin warning).
3. **Domain Invariants, `DOM-*` Failure Modes & Verified Roster:**
   - Map mandatory compliance boundaries (`GDPR`, `SOC2`, `PCI-DSS`, `HIPAA`, residency, RBAC/PBAC) and historical catastrophic failure classes (`DOM-*`: rounding/idempotency, tenant IDOR/SSRF, AI rate-limit/OOM/`IDPI`, split-brain sync).
   - Export `>= 7` verified players/substitutes across `Tier 1`, `Tier 2`, and `Tier 3` aligned with `specs/QUALITY_AND_RELEASE.md` (`[@pattern:HIGH-BAR-EXEMPLARS]`).
4. **Escalation Focus:** Surface ambiguous geography/ICP, `< 70%` margin / `<= 40%` Margin Pool mismatches, or compliance perimeter uncertainty with clear evidence-ranked options before locking the dossier.

## 3. References
- [evidence-channels-and-compliance-rubric.md](references/evidence-channels-and-compliance-rubric.md)
