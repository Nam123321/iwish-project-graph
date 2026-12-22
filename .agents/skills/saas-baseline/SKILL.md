---
name: saas-baseline
version: "2.11.0"
category: product-discovery
aliases:
  - saas-standard
  - app-baseline
description: "Audits and specifies the 11-group SaaS industry baseline (legal, billing/contracts, portability, and telemetry control plane) into checklist specs. Use when planning SaaS products. For general PRDs use sync-prd-roadmap."
use_when:
  - "Planning or reviewing any B2B or B2C SaaS application (`project_archetype: saas`) so standard non-negotiable surfaces (Legal, Profile, RBAC, Billing/Contracts, About/Version, Portability, Telemetry Control Plane) are never silently omitted"
  - "Selecting a SaaS baseline preset (`B2B Core Baseline`, `Full Enterprise + AI FinOps`, or `Lean Consumer SaaS`) via 1-door Unified Inline Ask before locking Hub #1 (`PRODUCT.md`) and Hub #3 (`DESIGN.md`)"
do_not_use_when:
  - "Building a pure CLI tool, SDK library, or internal agent framework (`project_archetype != saas`)"
  - "Drafting core business-domain FRs and Epic DAG schedules without SaaS foundation scoping (use `sync-prd-roadmap`)"
provides_contracts:
  - file:specs/product/saas-baseline-checklist.md
  - anchor:[@pattern:SAAS-11-GROUP-BASELINE]
outputs:
  - specs/product/saas-baseline-checklist.md
consumes_contracts:
  - file:iwish.config.yaml
  - file:specs/PRODUCT.md
default_tools:
  - "Dual-Surface Plane B tools: `iwish_discover`, `iwish_reference_slice`, `iwish_context_index(action=\"consult_pack\")`, `iwish_verify_gates_run` (V10 MCP) or `iwish discover`, `iwish gate`, `iwish sync` (Headless CLI)"
  - "Native user consultation (`ask_question`) and file tools (`read_file`, `write_file`, `edit_file`)"
references:
  - references/11-group-saas-surface-and-telemetry-matrix.md
---

# `saas-baseline` — 11-Group Industry-Standard SaaS Surface & Telemetry Control Plane

## 1. Primary Goal & Zero-Bias Accountability
Eliminate silent omission of "obvious" SaaS surfaces (legal/privacy tabs, user "About Me" & active sessions, contracts & quota meters, semantic app version & reload banners, Google Sheets & clean `.md` export, and full business/infra/security telemetry) by producing an explicit, user-confirmed decision checklist at `specs/product/saas-baseline-checklist.md` (`[@pattern:SAAS-11-GROUP-BASELINE]`).
- **Explicit Adopt-or-Defer Rule (`G-SAAS-BASELINE-ACCOUNTED`):** When `iwish.config.yaml` declares `project.project_archetype: saas`, every one of the 11 groups MUST be accounted for as **`P0_MVP`**, **`P1_CORE`**, **`P2_SCALE`**, or explicit **`DEFERRED_ANTI_GOAL`** (never silently forgotten).
- **1-Door `Unified Inline Ask` Preset Selector:** Always offer 3 fast-select presets via `ask_question` before writing specs:
  1. **`(Recommended) B2B Core Baseline`** (Groups 1–8 + Group 11 Core NSM/AARRR/4 Golden Signals in `P0_MVP`; Groups 9–10 in `P1_CORE`).
  2. **`Full Enterprise + AI FinOps`** (All 11 groups including MSA/SLA contracts, Audited Impersonation, Google Sheets/`.md` portability, Per-Tenant AI Gross Margin, and Security/Abuse telemetry).
  3. **`Lean Consumer SaaS`** (Groups 1, 2, 4, 5, 6, 7, 8 + Group 11 NSM/UTM/4 Golden Signals; Multi-tenant RBAC/API Keys/SuperAdmin explicitly marked `DEFERRED_ANTI_GOAL`).

## 2. The 11 Mandatory SaaS Baseline Groups (`Minimum Floor`)
Consult [11-Group SaaS Surface, Portability & Unified Telemetry Matrix](references/11-group-saas-surface-and-telemetry-matrix.md) for concrete entities, routes, and metrics across all 11 groups:
1. **Legal, Privacy & Consent:** Terms of Service, Privacy Policy, Cookie Preferences, DPA/Sub-processors, and immutable `tos_version_accepted` timestamp + IP/actor audit.
2. **User Profile ("About Me") & Account Security:** Personal profile, avatar, locale/timezone, MFA/2FA/Passkeys, Active Sessions revocation, self-serve Account Delete (RTBF) & Personal Data Export.
3. **Workspace / Tenant & Access Control:** Workspace settings, member invites, seat limits, RBAC/PBAC roles, and safe Owner Transfer.
4. **Billing, Contracts & Usage Quotas:** Plans/seats, trial countdown, dunning/grace period, Tax/VAT invoices, **B2B Contracts (MSA/SLA/Order Form metadata, renewal & notice dates)**, and live Quota Meters.
5. **About App, Version & Release Transparency:** Visible About modal/footer with semantic version `vX.Y.Z` + build SHA, non-destructive **Stale-Client Reload Banner**, Changelog / What's New, and System Status link.
6. **Notifications & Communication Preferences:** In-app notification center, email/webhook digest toggles, and one-click marketing/notification unsubscribe.
7. **Lifecycle UX & Edge States:** First-run onboarding checklist, actionable empty states, branded `403/404/500`, planned maintenance banner, and non-destructive Session-Expired re-auth modal.
8. **Data & Document Portability, Trash & Audit:** Multi-format export supporting **`CSV`**, **`XLSX`**, **`Google Sheets`** (1-click sync/export), **Clean `.md` Markdown** (with YAML frontmatter for docs, reports, notes, PRDs, and tickets), **`PDF`**, and **`JSON`**, plus 30-day Trash/Soft-Delete recovery and tenant Audit Log.
9. **Developer & Integration Surface:** Scoped prefix-masked API Keys (rotation/expiry), OAuth Apps, and HMAC-signed Outbound Webhooks with delivery logs & retry.
10. **SuperAdmin Backoffice & Support:** Tenant health console, feature flags, kill-switches, and time-boxed, reason-logged, audited Customer Impersonation.
11. **Unified Telemetry Control Plane (7 Pillars):** (a) North Star Metric (`NSM`) & `TTFV`; (b) AARRR Lifecycle (`Acquisition`, `Activation`, `Retention`, `Expansion`, `Churn`, `NRR`) + **Per-Tenant Gross Margin (`Infra + AI COGS`)** (`(Tenant_MRR - Tenant_Infra_COGS - Tenant_LLM_COGS) / Tenant_MRR`, coordinating direct/indirect infra unit costs in `specs/architecture/unit-economics-and-finops.yaml` with `architect` and AI token caps with `ai-architect`); (c) In-App Marketing (`UTM` attribution, adoption funnels, banners, NPS/CSAT surveys, referral `K-factor`); (d) Business Ops SLA & support queue backlog; (e) Infra & Load (`4 Golden Signals`: latency `p50/p95/p99`, traffic, errors, saturation + DB pool/queue lag + Little's Law capacity phasing); (f) Security & Abuse (`401/403/429` spikes, suspicious login, webhook verification failures, export anomalies); (g) **Product Experimentation, Feature Flags & Cross-Team GTM Handoff (`Marketing / Sales / CS`):** canonical `[Object]_[Action]` event schema (`tenant_id`, `utm_*`, `experiment_id`, `variant`, zero PII leakage), A/B Sample Ratio Mismatch (`SRM`) & flag TTL cleanup, PQL/churn-risk/expansion CRM triggers, and **Thin-Kernel delegation** to provider MCPs (PostHog/Statsig/LaunchDarkly read-only analysis + PR-only code cleanup; HITL approval required for prod traffic switches, zero vendor SDK in `Iwish-2.0` kernel).

## 3. References (Progressive Disclosure)
- [11-Group SaaS Surface, Portability & Unified Telemetry Matrix](references/11-group-saas-surface-and-telemetry-matrix.md)
