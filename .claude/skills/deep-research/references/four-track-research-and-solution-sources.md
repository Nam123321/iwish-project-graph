# Reference: Causal 3-Wave Topology, Solution-Sources Funnel & Empirical RE Integration

## 1. Pre-Search Clarification Gate (`Scope & Target Market`) & Scratch Isolation
Before dispatching broad external queries:
1. Extract `Research Depth` (`Quick Scan` vs `Deep Dive`), `Target Geography/Market` (e.g., Global/US vs SEA/VN vs Enterprise EU), and `Requested Scope` (`full_3_wave` vs targeted wave for `adaptive_wave_skip`) from Stage D1 (`specs/product/d1-elicitation-and-brainstorm.md` or `strategy-and-discovery.md`) or user prompt.
2. If depth or target market is missing or conflicting, confirm briefly with the user so pricing benchmarks, regulations, and competitor selection match the real market.
3. **Strict Scratch Isolation:** Stage raw search dumps, query logs, scraped pages, and candidate rejection notes under `.iwish/state/scratch/research/` so canonical `specs/research/*.md` stays crisp, synthesized, and citation-backed.

---

## 2. Causal 3-Wave + Empirical RE Topology (`Pattern 5.1` Leaf-to-Composite)

| Causal Wave | Child Skill(s) | Leaf Spoke Artifact (`specs/research/`) | Required Anchor Prefix | Core Causal Output |
| :--- | :--- | :--- | :--- | :--- |
| **Wave 1: Market & Domain/Compliance** | `market-domain-research` | `specs/research/market-domain-research.md` | `[@research:MKT-*]`, `[@research:DOM-*]` | Demand sizing (TAM/SAM/SOM), WTP & Reverse Cost-Pricing check, Evidence Channel plan, regulatory/security invariants, domain edge-case failures, verified player roster |
| **Wave 2: Empirical Competitor Teardown** | `competitor-teardown` | `specs/research/competitor-teardown.md` | `[@research:COMP-*]` | `>= 7` competitors (`>= 10` if fragmented) across 3 Tiers evaluated on all `>= 9` dimensions using domain-appropriate channels |
| **Empirical RE Wave** | `awesome-re`, `rea`, `absorb-repo` | `specs/research/re-and-prior-art-evidence.md` | `[@research:RE-*]` | Offline prior-art catalog triage (`<50ms`), OSS AST code/behavioral absorption (`absorb-repo`), authorized binary/ASAR/APK/WASM/HAR evidence (`ev_*`, `unk_*`) under Clean-Room Firewall |
| **Wave 3: Technical & Solution-Sources** | `tech-solution-research` | `specs/research/tech-solution-research.md` | `[@research:TECH-*]` | `>= 4` architecture/OSS options screened via 5-Stage `Solution-Sources` funnel -> 6 canonical verdicts (`REFERENCE_ONLY` included) |
| **Composite Synthesis** | `deep-research` | `specs/research/deep-research-synthesis.md` | `[@spoke:deep-research-synthesis]`, `[@research:SYNTH-*]` | Cross-wave executive synthesis, Honest Evidence Delta (`Validated / Refuted / New Discoveries`), chosen architecture + rejected options |

- **Inter-Wave Causal Sequencing:** `Wave 1 -> Wave 2 (+ RE Empirical) -> Wave 3 -> Synthesis`. Wave 2 MUST consume Wave 1's player roster and channel taxonomy; Wave 3 MUST consume Wave 1's compliance/SLA envelope and Wave 2/RE's verified architectural findings.
- **Intra-Wave Parallelism & `adaptive_wave_skip`:** Parallelize sub-queries/competitors *within* a wave using disjoint scratch outputs. When a user explicitly narrows scope (e.g., *"only evaluate OSS vector DBs for our existing stack"*), Plane B may skip Wave 1/Wave 2 via `adaptive_wave_skip` while anchoring Wave 3 to `specs/ARCHITECTURE.md` and still updating `specs/research/deep-research-synthesis.md`.

---

## 3. Hard Quality Guards Across Waves
1. **Anti-Bias Multi-Source Discovery (Wave 1 & 2):** Choose feedback channels from the Evidence Channel Taxonomy (`Verified Customer Reviews`, `Developer Issues & Community`, `Regulatory & Standards Filings`, `App Store / Marketplace Signals`, `Pricing & Procurement Disclosures`). Never force B2B SaaS channels like G2 onto DevTools, SDKs, or local mobile apps.
2. **Anti-Lazy Early-Stop Guard (Wave 3):** When asked to research external solutions, packages, or repos, NEVER abort discovery prematurely just because internal code/docs appear to cover 50–70% preliminarily.
3. **Zero `README`-Only Verdict Rule (Wave 3):** NEVER issue `ADOPT_OR_ABSORB_REPO`, `COMPOSE_MULTIPLE`, or `WRAP_OR_ADAPTER` based solely on `README.md` or landing pages—inspect Layer 3 implementation source files first.
4. **6 Canonical Verdicts & `REFERENCE_ONLY`:** `ENHANCE_INTERNAL | ADOPT_OR_ABSORB_REPO | COMPOSE_MULTIPLE | REFERENCE_ONLY | WRAP_OR_ADAPTER | BUILD_CUSTOM`. Use `REFERENCE_ONLY` when a candidate inspires architectural patterns/specs without justifying runtime dependency or absorption.
5. **Weak-Candidate-Pool Checkpoint:** If no external candidate meets trust, license, maintenance, or architectural fit thresholds, STOP and report honestly to the user instead of forcing a weak `ADOPT` verdict.
6. **Clean-Room Specification Firewall (RE Wave):** `rea` extracts behavioral specifications, wire schemas, and state transitions (`ev_*` / `unk_*`) ONLY—never copy decompiled or disassembled code into `src/` or `specs/`.

---

## 4. Primary-Source Triangulation, Confirmation-Bias Audit & `library.yaml` Sync
Before locking Stage D2 findings into `specs/research/deep-research-synthesis.md` and `specs/product/strategy-and-discovery.md`:
1. **Primary-Source Triangulation:** Verify pricing, limits, compliance rules, and API capabilities against primary sources (official docs, RFCs, source repositories, changelogs)—never rely on unverified secondary blog posts alone.
2. **Confirmation-Bias Self-Check:** Execute explicit disconfirming queries (*"why <approach> fails in production"*, *"competitor strengths"*, *"hidden scaling/egress cost"*).
3. **Epistemic Confidence (`0.00..1.00`):** Score each hypothesis by primary-source corroboration (`< 0.50` triggers HITL user alignment).
4. **Honest Evidence Delta Table:**
   - **Confirmed (`[VALIDATED BY [@research:*]]`):** D1 assumptions supported by independent primary evidence.
   - **Refuted (`[REFUTED BY [@research:*]]`):** Claims contradicted by evidence — propose concrete decision (`Keep with Pivot | Modify Scope | Drop`).
   - **New Discoveries (`[AGENT_INFERRED]`):** Constraints, compliance rules, or prior-art findings needing user confirmation before Stage D3 (`idea-challenger`).
5. **Library Sync Back, NotebookLM Knowledge Bridge & RubricShield Eval:**
   - **NotebookLM Knowledge Orchestration Bridge (when `notebooklm-mcp` is active):** Look up domain notebooks via `specs/library/notebooks/notebook-catalog.yaml` (delegating 5-gate query hygiene to `curate-references`), execute `notebook_query` / `cross_notebook_query`, and gracefully fall back to offline primary-source synthesis + `degraded_inputs` when MCP is offline.
   - Run `iwish_sync_ssot` (or `iwish sync`) so the project reference library (`iwish_reference_slice` / `specs/_index/library.yaml` when present) and `specs/index.yaml` reflect newly cataloged references and research spokes, and run `iwish_eval_rubric_run` (`deep_research` rubric pack) to verify Pattern 5.1/5.2 fidelity.
