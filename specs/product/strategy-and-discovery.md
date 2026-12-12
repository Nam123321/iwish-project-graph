---
id: "spoke:strategy-and-discovery"
type: "spoke"
hub: "PRODUCT.md"
status: "ACTIVE"
discovery_mode: "greenfield"
discovery_stage: "D1_ELICITATION_AND_BRAINSTORM"
consensus_status: "DRAFT_PENDING_ALIGNMENT"
summary: "Composite Discovery Outcome synthesizing D0 Repo DNA, D1 Elicitation & Brainstorm, D2 Deep Research, D3 PR/FAQ & Biz-Stack, and 3-Tier Epistemic Provenance Ledger"
applies_when: "Evaluating product vision, brainstorming options, business model, scope boundaries, or user-confirmed vs agent-inferred claims"
tags: ["strategy", "discovery", "brainstorm", "pr-faq", "vision", "kpi", "moat", "epistemic"]
links_to:
  - "[@hub:PRODUCT]"
  - "[@spoke:d1-elicitation-and-brainstorm]"
  - "[@spoke:d3-challenge-and-prfaq]"
---
# 🧭 Product Strategy & Working Backwards Discovery (`[@spoke:strategy-and-discovery]`)

> **Discovery Mode:** `greenfield` | **Stage Checkpoint:** `D1_ELICITATION_AND_BRAINSTORM` | **User Consensus:** `DRAFT_PENDING_ALIGNMENT`

<!-- BEGIN IWISH-SECTION: stage-d1-elicitation-and-brainstorm -->
## 1. Stage D1 — 5-Lens Problem Elicitation, Context & Divergent Brainstorm
> **Section Contract & Floor:** Owner: `discover-and-research` (synthesizing leaf `specs/product/d1-elicitation-and-brainstorm.md` & `specs/research/repo-dna-baseline.md`) | Minimum Floor: Concrete customer workaround reality, `[@strategy:PROBLEM]` statement, and `>= 2` orthogonal brainstorm options with selected direction and preserved rejected rationale.

- **Target Customer & Workaround Reality (Lens 1 & 2):** Unified 8-Hub SSOT, 2-Tier progressive disclosure, and living interactive HTML workbenches.
- **Core Problem Statement (`[@strategy:PROBLEM]`):** Eliminate specification-to-code drift and multi-harness context loss across the software lifecycle.
- **Divergent Brainstorm Options (`>= 2 Orthogonal Approaches`) & Selected Direction:**
- **Option A ⭐ (Recommended):** Modular 8-Hub Dual-Axis SSOT with stage-gated interactive discovery (`D1 -> D2 -> D3`).
- **Option B (Alternative):** Minimal single-portal MVP scope with deferred secondary portals.
<!-- END IWISH-SECTION: stage-d1-elicitation-and-brainstorm -->

<!-- BEGIN IWISH-SECTION: stage-d3-working-backwards-prfaq -->
## 2. Stage D3 — Executive Vision & Working Backwards PR/FAQ
> **Section Contract & Floor:** Owner: `discover-and-research` (synthesizing leaf `specs/product/d3-challenge-and-prfaq.md` & `specs/research/deep-research-synthesis.md`) | Minimum Floor: Grounded `[@strategy:PR-HEADLINE]`, `[@strategy:VALUE-PROP]`, and research-cited Customer & Internal Strategic FAQs.

- **Press Release Headline (`[@strategy:PR-HEADLINE]`):** iwish-project-graph — Standalone-first headless Rust polyglot code graph, multi-worktree Base+Delta overlay, and federated cross-harness knowledge vault MCP/CLI plugin.
- **Target Customer & Value Proposition (`[@strategy:VALUE-PROP]`):** Unified 8-Hub SSOT, 2-Tier progressive disclosure, and living interactive HTML workbenches.
- **Customer FAQ & Internal Strategic FAQ (Research-Grounded):**
- **Q: How is context bloat prevented?** By separating `specs/index.yaml` from `.iwish/state/sync-lock.json` and reading byte slices on demand.
<!-- END IWISH-SECTION: stage-d3-working-backwards-prfaq -->

<!-- BEGIN IWISH-SECTION: north-star-metrics -->
## 3. North Star Metrics & Success Criteria
> **Section Contract & Floor:** Owner: `discover-and-research` | Minimum Floor: `>= 1` non-vanity North Star metric with baseline/target and deterministic verification signal.

| Metric ID | Metric Name | Baseline / Target | Verification Signal |
| :--- | :--- | :--- | :--- |
| `NSM-01` | Spec-to-Code Gate Pass Rate | `100%` | `iwish gate` |
<!-- END IWISH-SECTION: north-star-metrics -->

<!-- BEGIN IWISH-SECTION: differentiators-moats-and-pricing -->
## 4. Core Differentiators, Defensible Moats & `Biz-Stack`
> **Section Contract & Floor:** Owner: `discover-and-research` | Minimum Floor: `Biz-Stack` moat analysis (`ERRC` + 5 layers) and bottom-up Reverse Cost-Pricing (`[@strategy:REVERSE-PRICING]`) sustaining `>= 70%` gross margin under peak usage.

- Modular domain boundaries backed by verifiable data, API, and UI contracts.

### 4.1. Reverse Cost-Pricing & Unit Economics Simulation (`[@strategy:REVERSE-PRICING]`)
> **Floor Mandate:** Derive sustainable pricing tiers from the bottom up: `(LLM Token + Compute + Storage + Retry Overhead COGS per Task/User) -> Target Gross Margin (>= 70%) -> Sustainable Packaging & Overage Caps`.
| Tier / Persona | Est. Unit COGS Breakdown (Compute + Storage + Inference) | Retry / Tail-Risk Buffer | Target Gross Margin | Packaging & Envelope Guardrail |
| :--- | :--- | :--- | :--- | :--- |
| **Tier 1 (Baseline / Self-Serve)** | `Calibrate unit compute + storage COGS per workload` | `Bounded retry budget` | `>= 75%` | `Usage-aligned quota envelope (calibrate during Stage D3)` |
| **Tier 2 (Team / Production)** | `Calibrate sustained concurrency + inference COGS` | `Burst circuit-breaker` | `>= 72%` | `Tiered capacity commitment + overage guardrails` |
| **Tier 3 (Dedicated / Enterprise)** | `Isolated storage + SLA compute allocation` | `Dedicated rate-limit pool` | `>= 70%` | `Committed volume contract + custom SLA` |
<!-- END IWISH-SECTION: differentiators-moats-and-pricing -->

<!-- BEGIN IWISH-SECTION: anti-goals-and-strategic-risks -->
## 5. Explicit Anti-Goals (YAGNI Out of Scope) & Strategic Risks
> **Section Contract & Floor:** Owner: `discover-and-research` (integrating `specs/research/ae-rounds/AE-R01-initial.md`) | Minimum Floor: `>= 2` explicit Anti-Goals and concrete Pre-Mortem risk table linking mitigations to `[@adr:*]` or `[@fr:*]`.

- Never hardcode machine-specific paths, static ports, or unverified domain assumptions.

| Risk ID | Category | Failure Mode | Mitigation Strategy | Linked ADR / FR |
| :--- | :--- | :--- | :--- | :--- |
| `RISK-01` | Cross-Boundary Contract Drift | Unsynchronized schema or API changes across modules | Automated contract parity checks and SSOT synchronization (`iwish gate`) | `[@adr:ADR-001]` |
<!-- END IWISH-SECTION: anti-goals-and-strategic-risks -->

<!-- BEGIN IWISH-SECTION: epistemic-provenance-ledger -->
## 6. Epistemic Provenance & User Clarification Ledger (`[@epistemic:strategy-and-discovery]`)
> **Section Contract & Floor:** Owner: `discover-and-research` | Minimum Floor: 100% of claims tagged `[USER_CONFIRMED]`, `[USER_AWARE_ASSUMPTION]`, or `[AGENT_INFERRED]`; `0` unresolved `[AGENT_INFERRED]` claims before `D3_FORGED_READY_FOR_PRD`.
> **3-Tier Provenance Rule:**
> - `[USER_CONFIRMED]`: Explicitly stated or approved by the user (or verified Brownfield baseline confirmed with user).
> - `[USER_AWARE_ASSUMPTION]`: Working hypothesis surfaced to the user and agreed as a testable assumption with a validation metric.
> - `[AGENT_INFERRED]`: Extrapolated by the agent; MUST include a concrete clarification question for the user before locking PRD.

| Claim ID | Statement / Decision | Epistemic Tier | Source / Rationale | Clarification Question / Validation Plan |
| :--- | :--- | :--- | :--- | :--- |
| `EP-01` | Core project mission and `greenfield` mode baseline for `iwish-project-graph` | `[USER_CONFIRMED]` | `iwish.config.yaml` initialization | — |
| `EP-02` | Initial target persona and MVP workflow latency budget | `[USER_AWARE_ASSUMPTION]` | Stage D1 baseline hypothesis | Validate during Stage D2 research & Stage D3 PR/FAQ |
<!-- END IWISH-SECTION: epistemic-provenance-ledger -->
