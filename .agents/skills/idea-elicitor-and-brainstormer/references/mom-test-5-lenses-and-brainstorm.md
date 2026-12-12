# Reference: Mom Test 5 Lenses, Quick Design Check, Brownfield Tests, Pushback Templates & UCLI Cadence

## 1. The Mom Test Golden Rules, First-Principles & JTBD Decomposition
1. **First-Principles & JTBD Framing:** Strip solution bias down to the core Job-To-Be-Done (*"When `<situation>`, I want to `<progress>`, so I can `<outcome>`"*), problem premise, and explicit Phase-1 **Anti-Goals** (what is intentionally out of scope).
2. **Past Behavior Over Future Speculation:** Never ask *"Would users buy this?"*. Ask *"How do target users currently solve this today, and how much time/budget do they lose?"*.
3. **Workaround Existence Check:** Every severe pain point has an existing workaround (spreadsheets, manual copy-paste, legacy tools). If no workaround exists, question whether the pain is urgent.
4. **Specificity Over Generality:** Reject generic personas (*"all businesses"*, *"everyone"*). Lock onto the single highest-pain beachhead persona first.

---

## 2. Complexity Score (`CS`) Triage Gate & Quick Design Check (`CS <= 2`)
Before launching full 5-Lens elicitation, score Complexity (`1..10`; default `5` if scope is ambiguous):
- **If `CS <= 2` (Small, Reversible Type-2 Change):** Run the **5-Question Quick Design Check** (`Scope`, `Side-effects`, `Verification`, `Spec Consistency`, `Simpler YAGNI`) and always offer a fast `"proceed"` option:
  1. What is the minimal blast radius and target file/module scope?
  2. Could this mutate shared state, schemas, or neighboring user flows?
  3. How will we verify correctness deterministically?
  4. Does this stay aligned with `specs/PRODUCT.md` & `specs/ARCHITECTURE.md`?
  5. Is there a simpler YAGNI cut that delivers the core value immediately?
- **If `CS >= 3`:** Execute the full Stage D1 5-Lens flow below (skipping already-verified lenses in Brownfield).

---

## 3. The 5 Lenses of Product Discovery (Greenfield & Brownfield Adaptation)

| Lens | Greenfield (`0-to-1`) Elicitation Focus | Brownfield (`Existing System`) Elicitation Focus | Mandatory Agent Pushback Trigger |
| :--- | :--- | :--- | :--- |
| **Lens 1: Customer & Context** | Beachhead persona, daily workflow context, existing external workaround | Target existing `[@persona:*]` & portal (`tenant/admin/dev`), current product friction | Persona is *"everyone"* or *"no workaround exists"* |
| **Lens 2: Problem & Value Prop** | Root cause vs symptom, 1-sentence value prop, 10x improvement metric | Why current codebase/feature fails the JTBD, expected delta in user outcome | Value prop is buzzword-driven (*"AI-powered X"*) without concrete outcome |
| **Lens 3: Competitors & Moat** | Direct/indirect alternatives, switching friction, initial moat hypothesis | Internal build vs existing module enhancement vs competitor parity gap | Claiming *"zero competitors"* (status quo is always a competitor) |
| **Lens 4: Execution & YAGNI MVP** | Smallest vertical slice proving the core hypothesis; explicit Phase 2 deferrals | Blast radius on `[@entity:*]`, `[@api:*]`, `[@adr:*]`; backward compatibility guard | Feature list contains >3 unvalidated subsystems in MVP |
| **Lens 5: Metrics & Growth** | Primary North Star metric (`[@metric:NSM-01]`) + retention/acquisition loop | Adoption rate within existing active tenants + latency/cost regression ceiling | Vanity metrics (pageviews, raw signups without activation) |

### Brownfield 6 Architectural Red-Flags, Deletion Test & Tracer Bullet Check
When Stage D1 impacts existing code structure, inspect for:
1. **Shallow Module:** Trivial pass-through wrapper adding indirection without encapsulating complexity.
2. **Horizontal Slicing:** Splitting delivery purely by technical layer (`all DB -> all API -> all UI`) instead of thin testable vertical slices.
3. **Mock-Heavy Fragility:** Designing modules that cannot be verified without mocking internal business logic.
4. **Context / Interface Leaking:** Allowing storage, framework, or transport quirks to bleed across domain boundaries.
5. **Magic Number / Hardcoded Thresholds:** Inline timeouts, ports, or limits that belong in declarative runtime config.
6. **Over-Abstracted Config:** Speculative plugin/strategy hierarchies for a single concrete use case.

- **Mandatory Deletion Test:** *"If we delete this proposed module/abstraction, can callers still be tested cleanly through the public interface?"* (If yes, question whether the module should exist.)
- **Mandatory Tracer Bullet Check:** *"What is the thinnest end-to-end vertical Tracer Bullet slicing `DB -> API -> UI` that proves feasibility before scaling out?"*

---

## 4. Anti-Sycophancy Protocol, 5 Pushback Templates, Pre-Metrics Unknowns & 6 Forcing Questions
- **Banned Phrases (Strictly Forbidden):** *"Great idea!"*, *"Absolutely!"*, *"That makes perfect sense!"*, *"Brilliant!"*, *"Looks good to me!"*, *"Perfect!"*.
- **Default Posture:** Constructive Skepticism — every endorsement must pair with a risk, trade-off, or unverified assumption check, while honoring explicit user *"keep"* overrides (challenge via questions, never silent deletion).
- **5 Standard Pushback Question Templates:**
  1. **Strongest Argument Against:** *"What is the strongest real-world reason this feature/approach will fail or be ignored?"*
  2. **Most Likely Production Failure:** *"Six months in production, what breaks first under real tenant load or messy user data?"*
  3. **Unquestioned Premise:** *"Which implicit assumption are we treating as fact without observed user behavior?"*
  4. **Who Suffers:** *"Which persona, operator, or team bears extra friction or support cost if we ship this as proposed?"*
  5. **Competitor / Status-Quo Counter-Move:** *"Why wouldn't users stay on spreadsheets/status-quo, or an incumbent copy this in one sprint?"*
- **Pre-Metrics Unknowns Check & Adjacent Spaces Escalation:** Before locking Lens 5 metrics, audit Lenses 1–4 for hidden coupling across adjacent system surfaces (`billing`, `RBAC`, `offline sync`, `audit logging`, `search`). If hidden coupling appears, list **Adjacent Spaces to Explore** and raise `CS`.
- **Ask with Open Exit:** Every structured prompt offering concrete options MUST include an open custom-answer escape hatch (`Option C+: Your own answer`).
- **Six Forcing Questions before Stage D1 Lock:**
  1. What problem does this solve that users currently tolerate paying or suffering for?
  2. Why NOW? What changed in technology, regulation, or market behavior?
  3. What is the simplest version that validates the core hypothesis?
  4. What will we explicitly say **NO** to (`Anti-Goals`) in Phase 1?
  5. How will we measure success within 30 days of launch?
  6. What is the concrete **Undo / Rollback Plan** if the primary assumption is falsified?

---

## 5. Preserved Rejected Options (`Coaching Notes`) & Visual Routing
- **Coaching Notes Persistence:** Record discarded brainstorming directions inside `specs/product/d1-elicitation-and-brainstorm.md` using a structured block so Stage D2/D3/Architecture do not re-propose dead ends:
  ```markdown
  <!-- coaching-notes-stage-1 -->
  - **Rejected Option:** <Name> — **Why Rejected:** <User rationale / technical or economic blocker> — **Revisit Trigger:** <What would have to change>
  ```
- **Visual vs. Flow Routing:** Route layout, component placement, and user screen concepts to visual mockups (`design-portal-workbench` / Stitch/HTML); route state flows, data pipelines, and option trade-offs to Mermaid/HTML diagrams.

---

## 6. 3-Tier Epistemic Provenance Tagging & Adaptive UCLI Cadence
Every entry in Section 6 (`[@epistemic:d1-elicitation-and-brainstorm]`) of `specs/product/d1-elicitation-and-brainstorm.md` MUST use strictly one of the 3 parser-valid tags (`EpistemicLedgerManager`):
- **`[USER_CONFIRMED]`**: Directly stated by the user in prompt/seed brief, OR extracted from existing codebase/specs with `Source / Rationale` written as **`Brownfield Verified (<file_path>)`**.
- **`[USER_AWARE_ASSUMPTION]`**: Surfaced during the Stage D1 dialogue and agreed by the user to be treated as a testable hypothesis during Stage D2 Research / MVP.
- **`[AGENT_INFERRED]`**: Synthesized or extrapolated by the agent to fill gaps. Must ALWAYS include a concrete question in the `Clarification Question / Validation Plan` column so the user can review and confirm or override it.

### `Unified Inline Ask` Cadence (`UCLI = 0.35*min(10, V/80) + 0.40*(I*2) + 0.25*min(10, D)`)
1. **`UCLI < 4.5` (`compact_bullets`):** Ask `1–2` crisp inline questions per turn with `(Recommended)` ranked first via the 3-Tier Decision Cascade and native free-text Manual Input enabled.
2. **`UCLI >= 4.5` (`structured_tradeoff_summary`):** Present all **6 clarification dimensions** inline: `1. Context`, `2. Friction / Blindspot`, `3. Low-Confidence Reason`, `4. Trade-offs Matrix (>= 2 options)`, `5. Concrete Proposals`, `6. Lead Recommendation`.
3. **Friendly File-Review Choice (Zero Premature Halt):** Whenever `specs/product/d1-elicitation-and-brainstorm.md` exists on disk, include **`"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt"` / `"Pause so I can read the detailed file first"`** in the inline options so the user chooses whether to decide immediately or inspect the full spec first.
