# Lateral Thinking Lenses, Verbalized Sampling, TRIZ Contradictions & PER Pivot Rubric (`[@pattern:LATERAL-LENSES]`)

This reference defines the 5 Orthogonal Lateral Thinking Lenses, Verbalized Sampling anti-mode-collapse rules, TRIZ Contradiction Mapping, the Idea Survivors Ledger schema, and Brownfield Project Expansion Review (PER) pivot triage for `diverge-idea` (legacy alias: `divergent-ideator`).

---

## 1. The 5 Orthogonal Lateral Lenses & Verbalized Sampling

To prevent LLM mode collapse onto a single obvious patch, apply **Verbalized Sampling**: explore across all 5 orthogonal lenses and generate **`>= 3` genuinely distinct hypotheses per lens (`>= 15` raw candidates total)** before pruning.

| Lens | Name | Core Question & Mechanism | Anti-Convergence Trigger |
| :---: | :--- | :--- | :--- |
| **L1** | **First-Principles Deconstruction** | What physical, mathematical, or semantic invariants remain if all assumptions and current abstractions are discarded? | Prevents incremental patching when fundamental redesign is simpler. |
| **L2** | **Inversion (Reverse Problem Framing)** | How could we deliberately cause the exact bottleneck, deadlock, or failure mode we want to prevent? | Exposes hidden fragility and unexamined defensive assumptions. |
| **L3** | **TRIZ Inventive Principles & Contradictions** | Which engineering/product contradiction exists (`Improving Parameter` vs `Worsening Parameter`) and which separation principle resolves it? | Converts architectural trade-offs into win-win structural designs. |
| **L4** | **Cross-Domain Analogy** | How is this solved in biology (immune systems), economics (order books, auctions), or hardware (pipelining, caches)? | Injects non-local patterns without re-inventing known distributed mechanisms. |
| **L5** | **Extreme Constraint Stress-Test** | If CPU time was halved, network latency 100x slower, or tokens capped tightly, what radical architecture survives? | Eliminates unnecessary bloat, reveals the leanest possible execution spine. |

### TRIZ Contradiction Resolution Prompts (Lens L3)
When two requirements conflict (e.g., *richer context vs lower token latency*, *stronger tenant isolation vs lower infra cost*), map the pair onto one of the 4 TRIZ Separation Axes before proposing an architecture:
1. **Separation in Time:** Defer heavy computation/validation off the synchronous user path (e.g., pre-index at write-time vs query-time).
2. **Separation in Space:** Isolate untrusted or volatile workloads into separate sandboxes/tiers (`Plane A` vs `Plane B`, hot vs cold storage).
3. **Separation Between Whole & Parts:** Keep core invariants deterministic (`AST`/schema) while delegating fluid synthesis to bounded leaves.
4. **Asymmetry & Inversion:** Replace symmetric polling or full-file rewrites with event-driven deltas or byte-slice pointers.

---

## 2. Idea Survivors Ledger Protocol

1. **Divergence (`Verbalized Sampling`):** Emit `>= 3` distinct hypotheses per lens (`>= 15` raw candidates). Reject minor parameter tweaks of the same design.
2. **Survival Filter (`3 Mandatory Criteria`):**
   - **Criterion 1 (`Contrarian Value`):** At least `>= 1` surviving candidate MUST challenge a baseline premise (`[@insight:PREMISE_CHALLENGE]`).
   - **Criterion 2 (`Non-Destructive Feasibility`):** Deliverable within available runtime/platform tools without unverified dependencies or license conflicts.
   - **Criterion 3 (`Distinct Vectors`):** Surviving candidates must span orthogonal solution families rather than incremental variations.
3. **JSONL Scratch Receipt Emission (`.iwish/state/scratch/ideation-<uuid>.jsonl`):**
   Persist survived ideas using POSIX file locks (`fcntl.flock`), never touching source code or `specs/*.md`. Include at minimum:
   - `idea_id`: `IDEA-<timestamp>-<hash>`
   - `lens`: `L1..L5`
   - `hypothesis`: Concise 1-line architectural/product thesis
   - `triz_contradiction`: Improving vs worsening parameter pair (if applicable)
   - `tradeoff_vector`: `>= 6`-dimension pros/cons (`latency`, `complexity`, `cost`, `reversibility`, `blast_radius`, `testability`)
   - `contrarian_degree`: `1..5`

---

## 3. Loop Stall & Brownfield PER Pivot Protocols

### A. `/optimize-loop` Stall Pivot (`stall_streak >= 2`)
When `LoopEngine` enters `STALLED_NEEDS_IDEATION_HITL`:
1. Inspect failed hypotheses, regression deltas, and repeated edit signatures from `.iwish/state/loop-state.json` (or user prompt/workspace logs in standalone mode, emitting `degraded_inputs: ["missing_loop_state"]`).
2. Generate `>= 3` orthogonal pivot vectors across **L1 (First-Principles)**, **L2 (Inversion)**, and **L3 (TRIZ Contradiction)**—never proposing a slight tweak of the stalled patch.
3. Present options via **`Unified Inline Ask`** (`InlineDecisionPresenter.present_epistemic_ask`) ranked by the 3-Tier Decision Cascade with `(Recommended)` first, `"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt"` / `"Pause so I can read the detailed file first"` pointing to `.iwish/state/scratch/ideation-<id>.md`, and native Manual Input.

### B. Brownfield Project Expansion Review (`PER`) 4-Pillar Triage
When evaluating an in-flight Brownfield feature addition or pivot (from 1.0 `project-expansion-review`):
1. **Assess 4 Pillars:**
   - *Research & Context Alignment:* Does this shift validated assumptions in market, competitor, or domain specs?
   - *Pivot Likelihood & Type:* Incremental add-on vs `Zoom-In | Zoom-Out | Customer Segment | Technology` pivot?
   - *Technical & Architectural Impact:* Schema/ERD, API contracts, DDR `OWNS`, or security/permission blast radius (`P4/P5/P6`)?
   - *UX & UI Complexity (YAGNI):* Does it overload primary navigation or violate YAGNI?
2. **Classify Routing Tier & Consult via `Unified Inline Ask`:**
   - **Low Impact:** Incremental slice within existing contracts -> route to story creation (`/make-story`).
   - **Medium Impact:** New module, DB/API changes, or cross-epic scope shift -> route to `sync-prd-roadmap` (3-Tier Change Protocol).
   - **High Impact / Strategic Pivot:** Value-proposition, persona, or core stack shift -> route to `idea-challenger` / `deep-research` before updating PRD/Roadmap.

---

## 4. Multi-Execution Topologies
- **`single`:** Direct lateral exploration by 1 scout agent.
- **`multi_choice`:** Simultaneous exploration across all 5 lenses, presenting structured alternatives.
- **`tournament`:** A/B tournament between `>= 2` orthogonal hypotheses evaluated by an independent verifier.
- **`hybrid`:** Synthesis of complementary ideas from `L1 + L3 + L4` into a unified non-destructive recommendation.
