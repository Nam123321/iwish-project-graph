# Reference: 11-Group SaaS Surface, Portability & Unified Telemetry Matrix (`saas-baseline`)

## 1. Complete 11-Group Surface & SSOT Anchor Matrix
| # | Group | Core UI Routes / Tabs | Core Entities & Contracts | Target Hubs |
| :-: | :--- | :--- | :--- | :--- |
| **1** | **Legal & Privacy** | `/legal/terms`, `/legal/privacy`, Cookie Banner, DPA | `tos_version_accepted`, `consent_log` | Hub #1, #4, #6 |
| **2** | **Profile ("About Me")** | `/settings/profile`, `/settings/security`, `/settings/sessions` | `user_profile`, `user_sessions`, `mfa_factors` | Hub #1, #3, #6 |
| **3** | **Workspace & RBAC** | `/settings/workspace`, `/settings/members`, `/settings/roles` | `tenant`, `membership`, `role_policy`, `invite` | Hub #1, #4, #6 |
| **4** | **Billing, Contracts & Quota** | `/settings/billing`, `/settings/invoices`, `/settings/contracts` | `subscription`, `invoice`, `contract_record` (MSA/SLA/renewal), `quota_ledger` | Hub #1, #4, #6 |
| **5** | **About App & Version** | About Modal / Footer `vX.Y.Z (sha)`, `/changelog`, `/status` | `build_manifest.json`, stale-client version check | Hub #2, #3, #7 |
| **6** | **Notifications** | Notification Bell/Drawer, `/settings/notifications` | `notification`, `notification_preference`, `unsubscribe_token` | Hub #1, #3, #4 |
| **7** | **Lifecycle UX & Edge States** | Onboarding Checklist, Empty States, `403/404/500`, Maintenance, Session-Expired Modal | `onboarding_step`, `ui_error_boundary` | Hub #3, #7 |
| **8** | **Data & Doc Portability** | Export Menu (`CSV`, `XLSX`, `Google Sheets`, `.md`, `PDF`, `JSON`), `/trash`, `/settings/audit-log` | `export_job`, `soft_delete_ttl_30d`, `audit_event` | Hub #1, #3, #4, #6 |
| **9** | **API Keys & Webhooks** | `/settings/api-keys`, `/settings/webhooks`, `/settings/integrations` | `api_key` (hash + prefix), `webhook_endpoint`, `webhook_delivery` | Hub #2, #4, #6 |
| **10** | **SuperAdmin Backoffice** | `/admin/tenants`, `/admin/flags`, `/admin/impersonation` | `impersonation_session` (reason + TTL + audit), `feature_flag` | Hub #1, #3, #6 |
| **11** | **Unified Telemetry Control Plane** | `/admin/telemetry`, `/analytics/lifecycle`, `/ops/health` | `telemetry_event`, `tenant_ai_margin_daily`, `slo_burn_rate`, `security_alert` | Hub #1, #2, #5, #6, #7 |

## 2. Group 8 Data & Document Portability Standards
- **Tabular Data (`CSV`, `XLSX`, `Google Sheets`):** Always neutralize CSV/Excel formula injection (`=`, `+`, `-`, `@` prefix escape); support 1-click Google Sheets export/sync (via OAuth Sheets API or signed CSV/XLSX import bridge) for operational tables, invoices, and analytics exports.
- **Knowledge & Document Artifacts (Clean `.md` Markdown):** For PRDs, notes, reports, AI briefs, contracts, and tickets, support clean `.md` export with deterministic YAML frontmatter (`id`, `title`, `version`, `exported_at`, `source_url`) and relative asset links so customers own portable, LLM-ready documents.
- **Compliance & Archive (`PDF`, `JSON`, 30-Day Trash):** Styled print-ready PDF for invoices/reports, canonical JSON for GDPR/RTBF portability, and 30-day soft-delete recovery before hard purge.

## 3. Group 11 Unified Telemetry Control Plane (7 Mandatory Metric Domains)
1. **North Star & Activation (`NSM` / `TTFV`):** Define 1 primary North Star Metric, Time-to-First-Value (`TTFV`), and activation milestone completion rate.
2. **Customer Lifecycle (`AARRR`) & AI Unit Economics:** Track Acquisition, Activation, D7/D30/D90 Retention, Expansion MRR, Logo/Revenue Churn, `NRR`, and **Per-Tenant AI Token/Inference Gross Margin** (`(Tenant_MRR - Tenant_LLM_COGS) / Tenant_MRR`).
3. **In-App Marketing & Growth Instrumentation:** First/last-touch `UTM` attribution, in-app feature adoption funnels, dismissible announcement banners, triggered NPS/CSAT micro-surveys, and invite/referral viral `K-factor`.
4. **Business Operations & SLA:** Support ticket first-response/resolution SLA, onboarding drop-off stages, manual review queue backlog, and billing dunning recovery rate.
5. **Infrastructure & Load (`4 Golden Signals` + Little's Law):** Latency (`p50/p95/p99`), Traffic (RPS/jobs/s), Error rate (`5xx`/failed jobs), Saturation (CPU/RAM/DB connection pool/queue lag), linked directly to `specs/architecture/tech-stack-phasing.yaml` capacity thresholds.
6. **Security & Abuse Posture:** Auth failure bursts (`401/403`), rate-limit triggers (`429`), impossible-travel/new-device login alerts, HMAC webhook signature failures, bulk-export anomalies, and SuperAdmin impersonation audit logs.
7. **Product Experimentation, Feature Flags & Cross-Team GTM Handoff (`Marketing / Sales / CS`):**
   - **Canonical Event Envelope (`[Object]_[Action]`):** Include `tenant_id`, `actor_role`, `plan_tier`, `utm_*`, `experiment_id`, and `variant` (strictly excluding secrets/raw PII). Track Sample Ratio Mismatch (`SRM`), guardrail regressions, and flag TTL/expiry.
   - **Cross-Team Trigger Matrix:**
     - **Marketing:** `signup_completed`, `activation_milestone_reached`, `feature_adopted` (attribution & lifecycle drip cohorts).
     - **Sales (PLG / Enterprise):** `quota_80pct_reached`, `seat_invite_spike`, `sso_or_audit_viewed` (`PQL` handoff signal).
     - **Customer Success / Finance:** `usage_drop_14d`, `payment_dunning_entered`, `contract_renewal_60d` (churn-risk & expansion triggers).
   - **Agentic Experimentation Guardrail (Thin-Kernel Delegation):** Delegate live flags & funnel analytics to vendor MCPs (`PostHog` / `Statsig` / `LaunchDarkly`) configured read-only at the **product layer** (`L3`), never inside `Iwish-2.0` core. Agents open PRs to add/remove flag branches; human HITL approves any production traffic-percentage change.
