# Gold-Standard Exemplar Slice — `/deep-research` (Pattern 5.1 Floor-Without-Ceiling)

> **Purpose:** Demonstrates minimum analytical rigor across the Leaf Artifacts (`market-domain-research.md`, `competitor-teardown.md`, `re-and-prior-art-evidence.md`, `tech-solution-research.md`) and the Composite Synthesis (`specs/research/deep-research-synthesis.md`).

## 1. Composite Synthesis Slice (`specs/research/deep-research-synthesis.md`)

```markdown
### 1.1. Honest Evidence Delta (`[@research:SYNTH-01]`)
| Claim / Hypothesis ID | Original Premise (D1) | Empirical Finding & Primary Citation | Confidence (`0.00..1.00`) | Verdict & Decision Impact |
| :--- | :--- | :--- | :--- | :--- |
| `CLM-01` | Enterprises will pay `$99/seat` for passive prompt templates | `[REFUTED BY [@research:MKT-02]]` Pricing & procurement disclosures show buyers reject per-seat AI tax without deterministic audit trails | `0.89` | `Keep with Pivot`: Switch to outcome/workspace tiering (`$49-$199`) + BYOK |
| `CLM-02` | Existing OSS CLI tools lack multi-harness SSOT parity | `[VALIDATED BY [@research:COMP-03]]` Layer-3 audit via `absorb-repo` confirms single-IDE lock-in across top 4 OSS candidates | `0.92` | `Validated`: Anchor adapter-driven 4-harness SSOT as core wedge |

### 1.2. Cross-Wave Architecture & Build-vs-Buy Verdict
| Candidate / Pattern | Source Wave | Verdict | Rationale & Rejected Alternatives |
| :--- | :--- | :--- | :--- |
| `MarkdownASTParser` + SQLite FTS5 | Wave 3 + RE | `ADOPT_OR_ABSORB_REPO` / `ENHANCE_INTERNAL` | Zero external runtime daemon; sub-5ms local slicing (`8KB-12KB` decision batches) |
| External Hosted Graph SaaS | Wave 3 | `REFERENCE_ONLY` *(Rejected Adopt)* | Egress latency & tenant-isolation cost break `$3.50/seat` COGS floor; borrow schema pattern only |
```

## 2. Leaf Exemplar Slices (`competitor-teardown.md` & `market-domain-research.md`)

```markdown
### 2.1. 3-Tier Competitor & Distribution Blind-Spot Matrix (`[@research:COMP-3TIER-GTM]`)
| Tier | Archetype / Representative | Core Distribution Wedge | Structural Blind Spot | Our Counter-Positioning Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Tier 1: Market Leaders** | Enterprise ALM Suites | Top-down procurement | Zero IDE harness reflex; static docs decay | Adapter-driven 4-harness SSOT (`Antigravity`, `Claude`, `Codex`, `Cursor`) |
| **Tier 2: Agile Challengers** | Static Prompt/Spec Packs | GitHub template stars | Hardcoded ports/providers; rigid upper-ceiling rules | `ToolingAndPortRegistry` + Floor-Without-Ceiling (`GP-1..GP-5`) |
| **Tier 3: Scrappy OSS** | Single-Agent Loop Scripts | Zero-config CLI | No Hub-Spoke projection or behavioral DOM verification | `SPOKE-PROJECTION` (`GP-2`) + Interactive Visual Workbenches |

### 2.2. Reverse Cost-Pricing & Willingness-to-Pay Synthesis (`[@research:REVERSE-COST-PRICING]`)
| Customer Segment | COGS / Compute Ceiling | Target Gross Margin | Willingness-to-Pay (WTP) | Packaging Wedge |
| :--- | :--- | :--- | :--- | :--- |
| Solo AI Engineer / OSS | `$0.00` (Local SQLite FTS5) | `100%` | `$0 / mo` | Open-Core CLI + 8-Hub SSOT |
| Growth Product & Eng Teams | `<= $3.50 / seat / mo` | `>= 88%` | `$29 - $49 / seat / mo` | Multi-Harness Sync + Visual Workbenches |
| Enterprise Regulated | `<= $12.00 / seat / mo` | `>= 80%` | `$149 / seat / mo` | Zero-Trust Audit Receipts + Cold Storage Archive |
```
