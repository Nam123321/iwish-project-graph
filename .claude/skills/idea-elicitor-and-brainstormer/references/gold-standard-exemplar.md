# Gold-Standard Exemplar Slice — `/idea-elicitor-and-brainstormer` (`GP-4` Floor-Without-Ceiling)

> **Purpose:** Illustrates the minimum qualitative depth floor (`GP-1..GP-5`) expected when eliciting a product problem, divergent brainstorm options, Reverse Cost-Pricing (`[@strategy:REVERSE-PRICING]`), and Customer Workaround reality mapping.

## Exemplar Slice (`specs/product/d1-elicitation-and-brainstorm.md`)

```markdown
## 1. Stage D1 — 5-Lens Problem Elicitation, Context & Divergent Brainstorm
- **Target Customer & Workaround Reality (Lens 1 & 2):** High-velocity AI engineering teams juggling 3+ coding harnesses whose specs silently drift from production code within 48 hours. Currently, teams maintain messy Google Docs or wiki stubs that developers ignore.
- **Core Problem Statement (`[@strategy:PROBLEM]`):** Eliminate specification-to-code drift and cross-harness context loss without forcing brittle upper-ceiling templates.
- **Divergent Brainstorm Options (`>= 3 Orthogonal Approaches` via `/diverge-idea`):**
  - **Option A ⭐ (Selected — Declarative Adapter + Dual-Axis 8-Hub SSOT):** Byte-slice indexed `specs/index.yaml` with `SPOKE-PROJECTION` (`GP-2`) and CS-scaled causal chains (`GP-3`).
  - **Option B (Rejected — Monolithic Vector-Only Memory):** Pure embedding retrieval loses exact contract invariants (`[@api:*]`, `[@entity:*]`).
  - **Option C (Hybrid — Local SQLite FTS5 BM25 + Pluggable Decision Engine):** Adopted for Tier-2/Tier-3 routing in `DecisionProviderRegistry`.

### 4.1. Reverse Cost-Pricing & Unit Economics Floor (`[@strategy:REVERSE-PRICING]`)
| Cost Layer | Component / Driver | Unit Cost / COGS Baseline | Target Gross Margin | Pricing Tier Floor |
| :--- | :--- | :--- | :--- | :--- |
| `COGS-INFRA` | Local SQLite FTS5 + CGC Byte-Slice Index | `$0.00 / query` | `>= 92%` | Open-Core CLI (`$0`) |
| `COGS-INFERENCE` | Pluggable `DecisionProviderRegistry` (`<= 1.5s` System-1) | `<= $0.002 / decision` | `>= 85%` | Team Seat (`$29/mo`) |
| `COGS-STORAGE` | Git-backed SSOT bundles & SQLite state | `< $0.01 / project / mo` | `>= 90%` | Team Seat (`$29/mo`) |

### 4.2. Risk of Inaction & Friction Horizon
- Without automated bidirectional synchronization, developer time spent debugging spec-code drift averages 7.4 hours per engineer-week.
```
