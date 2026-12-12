# Mom Test Behavioral Framing, JTBD Switch Forces & Elicitation Rigor Scorecard

*Distilled from Rob Fitzpatrick (`The Mom Test`) and Bob Moesta / Clayton Christensen (`Jobs to Be Done` / `Competing Against Luck`), adapted for I-Wish Stage D1 (`specs/product/d1-elicitation-and-brainstorm.md`).*

## 1. Anti-Compliment Behavioral Past-Fact Framing (The Mom Test)
Opinions about the future are worthless; concrete actions and resource commitments in the past are hard evidence. When eliciting a problem premise with a founder/user or structuring customer discovery scripts, enforce three rules:

1. **Talk About Their Life, Never Pitch First:** Ask how they currently execute the workflow, where time/money leaks today, and what happened the **last specific time** the problem occurred (*"Walk me through Tuesday's incident step by step"*).
2. **Deflect the 3 Bad-Data Traps Immediately:**
   | Bad-Data Signal | Example Trap |Stage D1 Deflection & Anchor Move |
   | :--- | :--- | :--- |
   | **Compliments** | *"That's such a cool AI idea!"* | Strip praise; ask what current tool/spreadsheet they paid for or built to solve this in the past 30 days. |
   | **Fluff (Generics & Hypotheticals)** | *"Users usually struggle with X" / "I would definitely pay $50/mo"* | Anchor to a specific past episode: *"When did that last happen, how long did recovery take, and what budget line absorbed it?"* |
   | **Unanchored Feature Requests** | *"Add a Slack bot + custom BI dashboard on Day 1"* | Dig beneath the feature to the root job and consequence of inaction: *"Once you have that notification, what decision do you make differently?"* |
3. **Commitment & Advancement Currency Ladder:** Separate polite conversation from real validation using concrete currencies risked by the customer:
   - **Time Currency:** Agreeing to a live workflow shadowing session or supplying real anonymized sample data.
   - **Reputation Currency:** Introducing their budget holder, security reviewer, or peer team lead.
   - **Financial Currency:** Pre-order deposit, paid pilot LOI, or reallocating active software/contractor spend.
   - *Rule:* If an interview or premise ends with warm praise and **zero commitment currency**, classify demand as unvalidated (`[USER_AWARE_ASSUMPTION]` or `[AGENT_INFERRED]`), never `[USER_CONFIRMED]`.

---

## 2. Four JTBD Switch Forces (`Push + Pull > Anxiety + Inertia`)
Customers do not "buy features"—they **fire** an incumbent solution (including spreadsheets, manual scripts, or **Non-Consumption** / doing nothing) and **hire** a new one inside a specific struggling circumstance:

> **Job Statement Syntax:** *When `[specific struggling circumstance + trigger event]`, help me `[actionable progress]`, so I can `[functional + emotional + social outcome]` without `[unacceptable friction/risk]`.*

Model switching likelihood explicitly across all **4 Switch Forces** before locking MVP scope:

| Switch Force | Direction | Stage D1 Diagnostic Question | Product / Scope Implication |
| :--- | :--- | :--- | :--- |
| **1. Push of the Situation** | Drives switch (`+`) | What concrete failure, outage, SLA penalty, or manual drudgery made the status quo intolerable *this week*? | Weak Push = vitamin/nice-to-have; narrow target persona to those experiencing acute trigger events. |
| **2. Pull of the New Idea** | Drives switch (`+`) | Which single outcome delivers a `>= 3x–10x` improvement over their current workaround on Week 1? | Focus Phase-1 MVP strictly on the primary Pull mechanism; cut secondary bells and whistles into Anti-Goals. |
| **3. Anxiety of the New Solution** | Blocks switch (`-`) | What makes switching scary (data loss, migration effort, hallucination risk, security/SOC2 review, pricing unpredictability)? | Neutralize Anxiety in design via zero-migration import, sandbox preview, deterministic Undo/Rollback Plan, or transparent cost caps. |
| **4. Habit / Inertia of the Present** | Blocks switch (`-`) | What muscle memory, sunk data, team conventions, or spreadsheet flexibility keeps them anchored to today's tool? | Reduce switching friction (preserve familiar shortcuts, CSV/API export, coexistence adapter) rather than adding random features. |

- **Big Hire vs. Little Hire Check:** Acquisition/signup is only the *Big Hire*; retention requires the *Little Hire* (repeatedly choosing the product at the actual moment of struggle). Lens 5 North Star Metrics MUST measure the **Little Hire** outcome, never signup/waitlist vanity counts.
- **Timeline Reconstruction (`5 Milestones`):** When evaluating real switching evidence, trace: `First Thought -> Passive Looking -> Trigger Event / Active Search -> Deciding (Trade-offs) -> Consuming (Little Hire)`.

---

## 3. Mandatory `awaiting-evidence` Anti-Fabrication Rule
- **Zero Fabricated Customer Quotes or Synthetic Validation:** NEVER invent customer interview quotes, fictional persona testimonials, fabricated willingness-to-pay (`WTP`) dollar survey results, or synthetic validation counts (`"8/10 interviewed users wanted X"`) when real empirical evidence has not been provided by the user or workspace files.
- **Explicit `awaiting-evidence` Tagging:** Whenever problem frequency, past workaround spend, switching anxiety, or WTP lacks real observed evidence:
  1. Mark the claim `[USER_AWARE_ASSUMPTION]` or `[AGENT_INFERRED]` in `[@epistemic:d1-elicitation-and-brainstorm]`.
  2. Set its validation state to **`awaiting-evidence`** with a concrete, non-leading Mom Test question script (`>= 3` past-fact questions) that the user can ask real target customers or answer from observed operational logs via **`Unified Inline Ask`**.

---

## 4. Quick Diagnostic (`0–10` Elicitation Rigor Scorecard)
Compute `score = round(rows_passed / 10 * 10)` before presenting the Stage D1 checkpoint:

| # | Diagnostic Check | Pass Criterion | Fix When Failing |
| :--- | :--- | :--- | :--- |
| 1 | **Struggling Circumstance Grounded** | Target segment is defined by a concrete trigger circumstance, not broad demographics (*"all SMBs"*) | Rewrite persona around trigger event + workflow context |
| 2 | **Past-Fact Workaround Evidence** | Current workaround (spreadsheets, scripts, manual ops, or non-consumption) and its real cost/time leak are named, or explicitly flagged `awaiting-evidence` | Ask how target users solved it last month |
| 3 | **Zero Compliment / Hypothetical Inflation** | No future-intent opinions (*"users would love"*) or fabricated quotes are recorded as `[USER_CONFIRMED]` | Downgrade to `[USER_AWARE_ASSUMPTION]` + attach Mom Test script |
| 4 | **All 4 JTBD Switch Forces Mapped** | `Push`, `Pull`, `Anxiety`, and `Inertia` are explicitly analyzed (including status-quo inertia) | Add missing Anxiety/Inertia reducers to MVP & Undo Plan |
| 5 | **Explicit Phase-1 Anti-Goals** | `>= 3` tempting scope items are explicitly excluded from Phase 1 | Elicit Phase-1 non-goals via YAGNI pushback |
| 6 | **Little-Hire North Star Metric** | Success metric measures repeated value realization (*Little Hire*), paired with an explicit anti-vanity counter-metric | Replace signup/pageview metric with task-completion/retention metric |
| 7 | **Orthogonal Solution Options (`>= 2`)** | At least `>= 2` structurally distinct approaches (`Option A / Option B`) with honest failure modes | Invoke `diverge-idea` to break single-solution fixation |
| 8 | **Reverse Cost-Pricing Sanity** | Fixed + variable unit-cost drivers (LLM tokens, queues, storage) map cleanly to packaging & target margin | Add unit-cost envelope per active tenant/action |
| 9 | **Reversible Undo / Rollback Plan** | Concrete rollback or kill-switch path exists if core hypothesis fails | Define feature flag, data export, or schema rollback trigger |
| 10 | **Rejected Options & Epistemic Ledger Complete** | Rejected paths recorded in `<!-- coaching-notes-stage-1 -->` and claims tagged `[USER_CONFIRMED] / [USER_AWARE_ASSUMPTION] / [AGENT_INFERRED]` | Populate Coaching Notes & 5-column Epistemic Ledger |

- **Score Bands:** `9–10` Strong Stage D1 foundation -> ready for Stage D2 research | `7–8` Solid -> resolve `awaiting-evidence` items inline | `5–6` Soft premise -> run targeted Mom Test / 5 Pushback questions before advancing | `<= 4` Unvalidated solution-in-search-of-problem -> re-anchor on struggling circumstance first.
