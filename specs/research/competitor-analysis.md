---
id: "spoke:competitor-analysis"
type: "spoke"
hub: "PRODUCT.md"
status: "ACTIVE"
summary: "Competitor Landscape, Feature Parity Matrix, UX Benchmarks & Strategic Wedges"
applies_when: "Comparing competitor capabilities, identifying differentiation wedges, or avoiding anti-patterns"
tags: ["research", "competitors", "benchmarks", "differentiation"]
links_to:
  - "[@spoke:strategy-and-discovery]"
---
# ⚔️ Competitor Analysis & Feature Matrix (`[@spoke:competitor-analysis]`)

## 1. Competitor Tear-Down Matrix
| Competitor | Core Strength | Key Weakness / Blind Spot | Our Differentiation Wedge |
| :--- | :--- | :--- | :--- |
| Legacy Static Docs | Manual markdown | High drift | Replaced by Dual-Axis Bidirectional SSOT |

### 1.1. 3-Tier Competitor & Distribution Blind-Spot Matrix (`[@research:COMP-3TIER-GTM]`)
> **Floor Mandate:** Analyze at least 3 distinct competitive tiers (`Tier 1 Incumbent Leaders`, `Tier 2 Funded Challengers`, `Tier 3 Scrappy OSS / DIY Substitutes`) alongside their GTM/distribution channels, CAC traps, and structural blind spots.
| Tier Archetype | Representative Players | Primary Distribution / GTM Channel | Structural / Technical Blind Spot | Our Asymmetric Counter-Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Tier 1: Incumbent Leaders** | Enterprise Suite Vendors | Top-down enterprise sales & lock-in bundles | Slow release cycles, per-seat tax, rigid legacy schemas | Fast time-to-value, zero-seat-tax or usage-aligned pricing |
| **Tier 2: Funded Challengers** | Point AI SaaS Startups | PLG content marketing & paid search (high CAC) | Prompt-wrapper fragility, high token COGS burn, no deep SSOT | Deterministic verification gates + hybrid local/cloud economics |
| **Tier 3: Scrappy OSS / DIY** | Open-source scripts & local CLI tools | GitHub stars, developer communities, HN/Reddit | High setup friction, zero multi-portal governance or audit trail | 1-command onboarding (`iwish init`) with enterprise-grade SSOT |

## 2. Promoted Feature & UX Requirements
- Static docs decay rapidly without deterministic gate enforcement (`G-INDEX-FRESH`, `G-LINK-INTEGRITY`).
