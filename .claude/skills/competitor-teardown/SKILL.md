---
name: competitor-teardown
version: "2.9.0"
category: product-discovery
description: "Evaluates direct and indirect rivals across 9 empirical dimensions, pricing, and Strategy Canvas into `competitor-teardown.md` artifacts. Use when benchmarking competitors. For market sizing use market-domain-research."
do_not_use_when:
  - Sizing TAM/SAM/SOM or researching regulatory compliance before competitors are mapped -> use `market-domain-research`
  - Running the 5-stage OSS build-vs-buy solution screening pipeline -> use `tech-solution-research`
provides_contracts:
  - file:specs/research/competitor-teardown.md
  - anchor:[@spoke:competitor-teardown]
  - anchor:[@research:STRATEGY-CANVAS]
outputs:
  - specs/research/competitor-teardown.md
---

# `competitor-teardown` — Empirical 9-Dimension Teardown & Strategy Canvas

## 1. Primary Goal & Standalone-First Parity
Dissect `>= 7` competitors or substitutes (`>= 10` in fragmented markets) across `Tier 1` (Incumbent Leaders), `Tier 2` (Funded Challengers), and `Tier 3` (Scrappy OSS / DIY / Status Quo) into `specs/research/competitor-teardown.md` (staging raw notes in `.iwish/state/scratch/research/competitor-*`).
- **Standalone-First Parity:** Dissects any named competitor set directly; when `specs/research/market-domain-research.md` is absent, emit `degraded_inputs: ["missing_wave1_market_baseline"]` and select industry-matched VoC channels first (`specs/QUALITY_AND_RELEASE.md` `[@pattern:HIGH-BAR-EXEMPLARS]`).

## 2. 9-Dimension Empirical Teardown, Strategy Canvas & Under-the-Hood Verification
1. **9-Dimension Matrix & Blue Ocean Strategy Canvas (`[@research:COMP-*]`, `[@research:STRATEGY-CANVAS]`):**
   - Profile primary competitors across all `>= 9` dimensions: *Tier/ICP*, *GTM Motion & CAC traps*, *Pricing & Hidden Limits*, *Workflow Friction*, *Channel-Matched Verbatim VoC*, *Traction/Momentum*, *Real Tech Stack*, *Moat vs. Blind Spots*, and *Asymmetric Attack Vectors*.
   - Plot the industry **Strategy Canvas** (`[@research:STRATEGY-CANVAS]`) across `>= 6` competing factors to forge a divergent value curve rather than feature-parity benchmarking.
2. **Empirical Stack Verification (`awesome-re` Before `rea`, OSS `-> absorb-repo`):**
   - Never guess tech stacks from marketing copy: check `awesome-re` (`<50ms` offline catalog) first, route readable OSS/SDK repos directly to `absorb-repo`, and invoke `rea` strictly on authorized local binaries/bundles/traces under the Clean-Room Firewall.
   - Separate **`Verified Empirical Stack`** (`ev_*`, AST, headers) from **`Unverified/Inferred`** (`unk_*`) and define `>= 1` concrete asymmetric counter-wedge per tier (`[@research:COMP-3TIER-GTM]`).
3. **Decision Checkpoints:** Surface trade-offs explicitly when narrowing rosters (`> 10` players), escalating to deep `rea` probes, or locking `[@research:COMP-3TIER-GTM]` attack wedges.

## 3. References
- [nine-dimension-teardown-and-re-triggers.md](references/nine-dimension-teardown-and-re-triggers.md)
