# Intent Sharpening, `In-Your-Own-Words` Restatement & `Anti-Goals` Rubric

## 1. Standalone-First Parity & Convergent Boundary
`clarify-intent` (aliases: `sharpen`, `in-your-own-words`, `clarify`) is a pure convergent cognitive capability:
- **Standalone-First Parity:** Works directly from any conversational prompt, bug report, or vague feature idea even when `specs/index.yaml` or `specs/PRODUCT.md` are absent (`degraded_inputs: ["missing_hub_baseline"]`). Inspect relevant local files if present, never fabricate user requirements, and emit a crisp alignment brief.
- **Deeper, Not Bigger:** Sharpening increases *epistemic precision, domain depth, and falsifiability*—it NEVER expands a narrow request into an unrequested multi-quarter platform scope.

---

## 2. Step-by-Step Diagnostic Rubric (`>= 5` Quality Checks)

| # | Sharpening Dimension | Core Cognitive Question | Pass Criterion | Failure Anti-Pattern |
| :---: | :--- | :--- | :--- | :--- |
| **1** | **`In-Your-Own-Words` Restatement** | Can I state the user's real outcome, actor, and pain in 2–3 plain sentences before naming tools or patterns? | User can immediately say *"Yes, that's it"* or correct a misunderstood premise before tokens are spent | Parroting the user's prompt verbatim or jumping straight into schema/framework jargon |
| **2** | **World-Class Domain Expert Addition** | What non-obvious domain invariant, failure mode, or trade-off would a top practitioner flag on sight? | Surfaces `>= 1` high-leverage domain constraint (e.g., idempotency, tenant boundary, latency floor, migration state) | Generic boilerplate questions (*"Should it be fast and scalable?"*) |
| **3** | **Rawest Primary Data / Signal** | What is the closest primary artifact, log, code path, or past behavioral fact available right now? | Anchors decisions in raw code, real traces, or primary inputs rather than vague summaries | Guessing behavior from naming conventions or unverified assumptions |
| **4** | **Objective Falsifiable Success Check** | How will we prove—without subjective hand-waving—that the delivered change actually solved the goal? | Defines `>= 1` observable pass/fail check, metric threshold, or reproducible test oracle | Vague completion criteria (*"works cleanly"*, *"better UX"*) |
| **5** | **Explicit `Anti-Goals` & Unknowns** | What adjacent temptations are we deliberately NOT building, and which unknowns remain open? | Lists concrete `Anti-Goals` (`[@strategy:ANTI-GOALS]`) + separates settled facts from open questions | Leaving scope edges implicit so downstream builders gold-plate or drift |

---

## 3. Sibling Routing Disambiguation (`Convergent` vs. `Divergent` vs. `Discovery`)

| User Need | Canonical Skill | Why |
| :--- | :--- | :--- |
| Sharpen a vague prompt, restate the real goal in plain words, lock `Anti-Goals`, and define a falsifiable check | **`clarify-intent`** | Fast convergent alignment (`Deeper, Not Bigger`) |
| Break out of mode collapse or loop stalls by generating `>= 5` orthogonal lateral/TRIZ/Six-Paths directions | **`diverge-idea`** | Pure divergent option generation (`Idea Survivors Ledger`) |
| Run full Stage D1 5-Lens Mom Test premise elicitation, JTBD Switch Forces, and Reverse Cost-Pricing leaf spec | **`idea-elicitor-and-brainstormer`** | Full Stage D1 specification authoring (`d1-elicitation-and-brainstorm.md`) |
| Orchestrate end-to-end `D0 -> D1 -> D2 -> D3` product discovery, 3-wave empirical research, and PR/FAQ red-teaming | **`discover-and-research`** | Multi-stage composite discovery flow (`strategy-and-discovery.md`) |

---

## 4. `USER_ALIGNED` Compact Brief Structure (`.iwish/state/scratch/clarified-intent-<id>.md`)
When persisting the sharpened brief for downstream planning, story authoring, or Stage D1 reuse:
1. **Plain-Language Goal (`In-Your-Own-Words`):** Actor, concrete problem, and desired outcome.
2. **Expert Nuance & Rawest Primary Signal:** Domain invariants + exact primary files/data inspected (`degraded_inputs` if any).
3. **Falsifiable Success Check:** Observable verification oracle(s).
4. **Explicit `Anti-Goals` (`[@strategy:ANTI-GOALS]`):** Non-goals excluded from current scope.
5. **Alignment Status:** `AWAITING_USER_CONFIRMATION` (when open unknowns require user choice via `Unified Inline Ask`) or `USER_ALIGNED` (confirmed and ready for downstream execution without redundant re-asking).
