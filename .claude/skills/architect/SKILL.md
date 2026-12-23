---
name: architect
version: "2.10.0"
category: architecture
binds_flow: architect
control_mode: causal_dag_artifact
default_hitl_profile: interactive
aliases:
  - architect-system
  - system-design
  - design-architecture
  - arch-phasing-visualizer
composes_skills:
  - party-mode
  - viz-spec
provides_contracts:
  - file:specs/ARCHITECTURE.md
  - file:.iwish/stack-profile.yaml
  - anchor:[@adr:*]
outputs:
  - specs/ARCHITECTURE.md
  - specs/architecture/tech-stack-phasing.yaml
  - specs/architecture/unit-economics-and-finops.yaml
  - specs/architecture/colocation-profile.yaml
  - .iwish/stack-profile.yaml
  - specs/architecture/visuals/architecture-phasing-simulator.html
description: "Synthesizes Hub #2 system architecture specs, MADR ADRs, stack profiles, and Little's Law capacity contracts. Use when designing topologies or stack pivots. For HTML workbenches use viz-spec; for schemas use data-contract."
---

# 🏛️ Composite Skill: `architect` (Hub #2 Architecture, ADR Councils, Stack Profile & Capacity Phasing)

## 1. Sole Hub #2 Ownership, `system | module` Modes & `.iwish/stack-profile.yaml`
`architect` is the sole canonical owner of `specs/ARCHITECTURE.md`, `specs/architecture/adr/ADR-*.md`, `specs/architecture/colocation-profile.yaml`, `specs/architecture/tech-stack-phasing.yaml`, and `.iwish/stack-profile.yaml`, with **Standalone-First Parity** (`degraded_inputs` when optional upstream research is absent):
- **Wave-Stepped Dispatch (`Pattern 5.3`):** Run `iwish brief architect` to load the active wave into the Turn-Tail Recency Zone, collect concise `mode:return-to-caller` receipts (record 1-line `skip_rationale` if skipped), and step fail-closed via `iwish brief architect --wave next`.
- **Dual Scope Modes (`system` vs `module`):** Run full `system` topology design across compute, storage, queues, and edge routing, or lightweight `module` evaluation for scoped subsystem pivots (`R-COLOC` deep-module boundaries) without unnecessary ceremony.
- **Stack Profile & Worktree Build Cache (`.iwish/stack-profile.yaml`):** Initialize/update `.iwish/stack-profile.yaml` (`worktree_cache`), configuring shared Rust `CARGO_TARGET_DIR`, `line-tables-only` debug symbols, and `sccache` wrapper settings alongside Node/Python/Go cache paths so parallel worktrees stay fast and disk-safe.
- **Brownfield Zero-Loss Excavation & `As-Is` vs. `To-Be` Entrypoint Verification:** In brownfield repositories, consult `.iwish/state/brownfield-doc-inventory.json` and run **`iwish nav --map overview --json`** + **`iwish nav --map alerts --json`** (`system-atlas`) to preserve existing operational policies and reconcile `tech-decision-registry.yaml` plus `TDR-*`/`ADR-*` records (`0` fabricated SaaS CCU/cloud dollar defaults), **AND verify every claimed runtime bridge, mounted plugin, or router module against physical server/frontend entrypoints (`server.ts`, `App.jsx`, `main.py`)** — explicitly labeling unmounted or planned migrations as **`Planned To-Be / Unmounted`** instead of presenting aspirational legacy ADRs as `As-Is` code. Preserve deep trade-off & failure-mode reasoning beyond inventory tables.
- **Mandatory DevOps, Infrastructure Cost & Gross Margin Survey:** Whenever adding or modifying an architecture, deployment topology, or infrastructure dependency, survey **Direct Infra Costs** (compute pods, primary/replica DBs, vector RAM/NVMe, queue/cache, egress, ephemeral sandboxes, AI token tiers) AND **Indirect DevOps & Platform Costs** (OTel logs/traces/metrics storage, PITR backups, NAT gateways, KMS keys/ops, WAF/CDN, CI/CD runners, compliance tooling) across every scaling phase (`P0_MVP -> P1_CORE -> P2_SCALE`) into `specs/architecture/unit-economics-and-finops.yaml`. Ground all rates with official provider citations (`pricing_evidence_mode: PUBLIC_LIST_BENCHMARK | MEASURED_LIVE_BILL`) and compare total Unit COGS against product pricing tiers to compute **Gross Profit & Gross Margin %**.
- **Conditional Hub #5 AI/LLM Handoff:** Whenever the product includes LLM inference, hybrid RAG, agentic loops, fine-tuning, or token FinOps, delegate Hub #5 (`specs/AI_AND_AGENTS.md` and `specs/ai/**`) to `ai-architect` rather than crowding Hub #2 (`ARCHITECTURE.md`).
- **`PROJECT_OVERVIEW.md` Chapter & Standalone Visual Trigger:** Contribute the `system-topology-and-lifecycle` section (`<!-- BEGIN IWISH-SECTION:system-topology-and-lifecycle -->`) to `specs/PROJECT_OVERVIEW.md` and trigger `viz-spec` (`standalone_only: true` when nested inside parent orchestrators) to refresh `specs/architecture/visuals/architecture-phasing-simulator.html` (`Derived Visual Artifact`, never SSOT).

## 2. Four-Node Execution Spine (`.iwish/flows/architect.yaml`)
1. **Node 1 (`prior_art_and_tradeoff_grounding`):** Ground `>= 2–3` candidate options in `.iwish/skill-packs/systems-architecture/` (`system-design-primer`, DDIA, Nygard) per [System Design Trade-Off & Phasing Rubric](references/system-design-tradeoff-and-phasing-rubric.md) and [Deep Modules, DDIA & Production Stability Lenses](references/deep-modules-ddia-and-stability-lenses.md); escalate to live NotebookLM via [NLM Oracle Fast-Call Guide](references/nlm-oracle-fast-call-guide.md) only when $\text{CS} \ge 7$ and local confidence $< 0.75$.
2. **Node 2 (`party_mode_socratic_review` — `party-mode`, Adaptive Wave Skip):** Skip on reversible `2-Way Door` choices; convene an adversarial Socratic council on irreversible **`1-Way Door`** commitments (primary datastore, tenancy model, protocol lock-in).
3. **Node 3 (`user_alignment_inline_ask`):** Confirm the recommended option, distinct `decision_outcome` vs `rollback_trigger`, and TDR coherence (`premature-adoption`, `category-conflict`, `deprecated-tech`, `unregistered-tech`, `aligned`, `Future-Precedence`) per [Capacity Phasing, TDR Coherence & MADR Rubric](references/capacity-phasing-and-adr-rubric.md).
4. **Node 4 (`phasing_and_simulator_compilation` — `viz-spec`):** Upsert `specs/ARCHITECTURE.md`, `ADR-*.md`, `colocation-profile.yaml`, `.iwish/stack-profile.yaml`, `Little's Law` ($L = \lambda \times W$) `tech-stack-phasing.yaml` thresholds (`A1`..`A5`), and direct/indirect DevOps & infra cost benchmarks in `unit-economics-and-finops.yaml`, then compile the `viz-spec` `Derived Visual Artifact`.

## 3. Point-of-Need References
- [System Design Trade-Off & Phasing Rubric](references/system-design-tradeoff-and-phasing-rubric.md)
- [Capacity Phasing, TDR Coherence & MADR Rubric](references/capacity-phasing-and-adr-rubric.md)
- [Deep Modules, DDIA & Production Stability Lenses](references/deep-modules-ddia-and-stability-lenses.md)
- [NLM Oracle Fast-Call Guide](references/nlm-oracle-fast-call-guide.md)
