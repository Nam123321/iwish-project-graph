# Reference: 9-Dimension Competitor Teardown & Empirical RE Triggers

## 1. The 9 Mandatory Teardown Dimensions (`>= 9` Floor)
Every primary direct competitor profile in `specs/research/competitor-teardown.md` MUST capture concrete, cited evidence across all 9 dimensions (expand with additional domain-specific dimensions when warranted):

| # | Dimension | Required Empirical Signals | Anti-Slop Guard |
| :--- | :--- | :--- | :--- |
| **1** | **Tier & ICP Positioning** | `Tier 1 Incumbent` vs `Tier 2 Funded Challenger` vs `Tier 3 Scrappy OSS/DIY`; primary buyer vs end-user | Never lump vastly different price/buyer tiers together |
| **2** | **GTM & Distribution Motion** | PLG self-serve, enterprise sales, OSS/GitHub stars, ecosystem marketplace, paid search/content CAC traps | Identify how they actually acquire users today, not mission statements |
| **3** | **Pricing & Packaging Mechanics** | Free tier caps, per-seat vs usage pricing, enterprise paywalls (SSO/audit/RBAC), overage traps | Cite primary pricing page or procurement disclosure with date |
| **4** | **Feature Parity & Workflow Depth** | Core jobs solved end-to-end, latency/UX bottlenecks, multi-tool glue work required | Map concrete workflow steps rather than checkmark parity |
| **5** | **Customer Sentiment & Real Complaints** | Mined verbatim themes from domain-appropriate channels (Developer Issues, App Store, Verified Reviews, Forums) | Never force B2B G2 onto DevTools or mobile apps; include positive strengths too |
| **6** | **Traction, Org & Momentum Signals** | Release/changelog cadence, GitHub commit/issue velocity, hiring roles (e.g., enterprise sales vs core infra), traffic/community signals | Flag stale/zombie incumbents vs fast-moving challengers |
| **7** | **Tech Stack & Architectural Footprint** | Client/backend runtime, DB/vector/queue infra, AI model dependencies, SDK/API constraints | Tag provenance: `Verified (AST/Header/RE)` vs `Inferred` |
| **8** | **Defensible Moat & Structural Blind Spots** | Data gravity, switching cost, legacy schema rigidity, high token COGS burn, compliance gaps | Must identify at least 1 real moat strength AND 1 structural blind spot |
| **9** | **Asymmetric Strategic Attack Vector** | Exact underserved segment, pricing disruption, or architectural wedge we can exploit | Must connect directly to Wave 1 constraints & Wave 3 design |

---

## 2. Empirical Under-the-Hood Verification Routing (`awesome-re`, `absorb-repo`, `rea`)
Do not infer competitor architecture purely from landing pages. Always execute prior-art triage and direct OSS handoff **before** escalating to binary reverse-engineering:

| Target Artifact / Situation | Skill to Invoke | Expected Output & Firewall |
| :--- | :--- | :--- |
| **Closed third-party API, hardware protocol, or resurrected service (Mandatory Prior-Art Gate)** | `awesome-re` | `<50ms` offline catalog check (`entries.canonical.json` + `entries.personal.json`) + 4-axis triage (`Protocol Fidelity`, `Recency`, `License/ToS`, `Risk`); **must run before `rea`** |
| **Open-source / open-core competitor or public SDK/CLI GitHub repo (Direct OSS Handoff)** | `absorb-repo` | Direct handoff for AST topology + Tech/Behavioral dissection (`specs/library/absorbed/<slug>/repo-dna.md` + `re-and-prior-art-evidence.md`); **never send readable OSS repos to `rea`** |
| **Authorized local binary, `.asar`/Electron bundle, `.apk`, `.wasm`, or `.har`/`.pcap` trace (after `awesome-re` check)** | `rea` | Target-first inspection emitting `ev_*` & `unk_*` behavioral specs under **Clean-Room Specification Firewall** (zero copied decompiled code) |

- **Evidence Attribution:** Record all RE-derived competitor facts into `specs/research/re-and-prior-art-evidence.md`, separate `Verified Empirical Stack` (`ev_*`) from `Unverified/Inferred` (`unk_*`), and cross-link `ev_*` / `[@lib:dna-*]` / `[@research:RE-*]` anchors inside `specs/research/competitor-teardown.md`.

---

## 3. `Unified Inline Ask` Decision Checkpoints
Present interactive clarifications via `InlineDecisionPresenter.present_epistemic_ask` (`(Recommended)` first, `"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt"` / `"Pause so I can read the detailed file first"` pointing to `specs/research/competitor-teardown.md`, and native free-text `Manual Input`):
1. **Roster Narrowing (`roster > 10`):** When Wave 1 surfaces `> 10` competitors, confirm which priority players across `Tier 1 / Tier 2 / Tier 3` receive full primary-source and empirical RE dissection while preserving `>= 7` (`>= 10` fragmented) coverage.
2. **High-Effort RE Escalation:** After `awesome-re` prior-art lookup (and direct `absorb-repo` handoff for any OSS repos), ask before launching deep `rea` binary/bundle/trace probes on authorized local targets.
3. **Asymmetric Attack Wedge Confirmation (`[@research:COMP-3TIER-GTM]`):** Confirm the recommended counter-positioning wedge per competitive tier before locking Wave 3 technical constraints.
