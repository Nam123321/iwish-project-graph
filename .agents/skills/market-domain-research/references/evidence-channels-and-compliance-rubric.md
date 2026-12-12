# Reference: Anti-Bias Evidence Channel Taxonomy, Compliance & Failure Prompts

## 1. Anti-Bias Multi-Source Discovery: Evidence Channel Taxonomy
Select evidence channels by **evidence class**, matching platforms strictly to the target product's real industry and user workflow. Platform names below are **parenthetical industry-specific examples only**—never force a B2B SaaS review portal onto Developer Tools, SDKs, or consumer mobile utilities.

| Channel Class | Analytical Signal Captured | Industry-Contextual Examples (Parenthetical Only) |
| :--- | :--- | :--- |
| **1. Verified Customer & Buyer Reviews** | Purchase triggers, ROI complaints, renewal pushback, support friction | B2B SaaS `(e.g., G2, Capterra, Gartner Peer Insights)`; Ecommerce/Consumer `(e.g., Trustpilot, Amazon Reviews)` |
| **2. Developer Issues, Engineering Forums & Maintainer Threads** | Integration bugs, breaking changes, latency bottlenecks, missing primitives | DevTools/OSS/SDKs `(e.g., GitHub Issues/Discussions, Hacker News, Discord, Stack Overflow, Reddit engineering subs)` |
| **3. App Store & Marketplace Usage Signals** | Mobile UX crashes, battery/offline pain, paywall backlash, permission anxiety | Mobile/Extensions `(e.g., Apple App Store, Google Play, Chrome Web Store, VS Code Marketplace)` |
| **4. Regulatory, Standards & Domain Filings** | Mandatory compliance controls, certification timelines, statutory penalties | Regulated Finance/Health/Enterprise `(e.g., PCI-DSS, HIPAA/FDA guidance, GDPR DPAs, SOC2/ISO27001 controls, RFCs)` |
| **5. Pricing, Procurement & Org Disclosures** | Public tier limits, hidden enterprise add-ons, seat vs usage friction, hiring focus | All Commercial Categories `(e.g., vendor pricing/changelog pages, SEC/public filings, job boards, RFPs)` |

### Channel Selection Guardrail
- **DevTools / CLI / Libraries:** Prioritize Channel Classes `2`, `4`, and `5` (`>= 3` classes total); do NOT fabricate or force B2B SaaS G2 scores if the product lives on GitHub/npm/PyPI.
- **Consumer / Mobile Apps:** Prioritize Channel Classes `3`, `1`, and `5`.
- **B2B / Enterprise SaaS:** Prioritize Channel Classes `1`, `4`, `5`, and `2` (for technical buyers).

---

## 2. Domain Invariants & Edge-Case Failure Mode Prompts (`[@research:DOM-*]`)
Proactively search historical catastrophic failures and domain invariants in the target vertical:
- **Financial, Billing & Commerce:** Webhook idempotency keys, floating-point vs integer-minor-unit monetary precision, grace periods, partial refunds, multi-jurisdiction tax/VAT rules.
- **Multi-Tenant SaaS & Authorization:** Cross-tenant IDOR, RBAC/PBAC policy bypass, JWT/session revocation latency, SSRF on user-provided webhooks/URLs.
- **AI, Agents & Async Pipelines:** Provider rate-limit starvation, streaming OOM, silent partial job failure, indirect prompt injection (`IDPI`) inside ingested documents.
- **Offline, Mobile & Real-Time Sync:** Optimistic split-brain conflicts, clock skew, stale edge cache invalidation, background OS process termination.

---

## 3. Reverse Cost-Pricing, Value Chain Margin Pool & Value-Uplift Sanity Check (`[@research:REVERSE-COST-PRICING]`)
Verify that Stage D1 (or standalone baseline) unit-economics assumptions align with real market procurement ceilings and industry profit pools:
1. **Current Workaround Cost:** What buyers currently pay in fragmented tools, manual labor, or internal maintenance.
2. **COGS Floor Validation:** Token/inference, compute, storage, and third-party API pass-through costs per active unit.
3. **Target Gross Margin & Packaging Fit:** Verify whether the category norm is per-seat, usage-metered, outcome-tiered, or BYOK/open-core, flagging any margin compression risk (`< 70%` SaaS/token gross margin warning).
4. **Value Chain & `> 40%` Addressable Margin Pool Gate:** Map the end-to-end industry Value Chain and margin pool distribution; confirm whether the product sits at a defensible choke point capturing **`> 40%` of the addressable margin pool** (flag commodity-trap risk if `<= 20%` or `<= 40%` without a structural wedge, and escalate via `Unified Inline Ask` if unresolved).
5. **Value-Uplift Multiplier Sanity Check:** Compute `Value-Uplift Multiplier = Output Value Delivered / Total Buyer Input Cost (Price + Switching Friction)` relative to the status-quo workaround (`>= 3x` expected for voluntary switching; flag `< 3x` as weak adoption velocity unless backed by mandatory regulatory pull).
