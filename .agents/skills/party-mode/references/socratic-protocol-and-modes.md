# Reference: Socratic Interrogation, Evidence Triangulation, Debias Checks & Adaptive Modes (`Mode A/B/C`)

## 1. Dynamic Gate & Context Routing
`party-mode` accepts dynamic gate configuration from `party_policy.flags` in `.iwish/runtime-governance.yaml` or runs standalone:
- **`discovery.d3_red_team_council`:** Stress-tests `FORGED` PR/FAQ, `Biz-Stack`, and Pre-Mortem `Tigers`.
- **`architecture.phasing_and_adr_council`:** Challenges new ADRs, monolith-to-service splits, or cross-hub blast radius.
- **`planning.impl_plan_socratic_council`:** Reviews Stage 3A implementation plans before human signature.
- **`evolution.capability_bounty_socratic_gate`:** Validates new or migrated skills (`SOI/CWI`, security, harness neutrality).
- **`ad_hoc_socratic_council` (Standalone Open-Ended Default & Interactive Roundtable):** Triggered when the user runs `/party-mode` directly on any idea, product/pricing strategy, unstructured problem, or engineering trade-off without an active Flow session. Present the proposed `2..4` Lens roster (`agents/lenses/*`) so the user can adjust personas and converse directly in an **Interactive Roundtable** across rounds.

### Context C: 2-Layer Adversarial Pathology Prompt Overlay (`ADP-01..14` + `.iwish/adversarial-profile.yaml`)
When auditing code diffs or Epics (Context C), inject the project's `.iwish/adversarial-profile.yaml` stack overlay alongside the 14 universal agent bug classes (`ADP-01` Hardcoded path/port/env, `ADP-02` Test-only bypass/mock prod backdoor, `ADP-03` Split-brain duplicate owner, `ADP-04` In-memory `Map()`/`Set()` fake persistence, `ADP-05` Resource/poller/timer leak, `ADP-06` Error-branch counter/rollback omission, `ADP-07` Tenant/RLS isolation gap, `ADP-08` Unbounded subprocess/timeout/fix-induced shim, `ADP-09` Tautological test/fake hash embedding, `ADP-10` Config/seed satisfiability deadlock, `ADP-11` Cross-seam DTO/arity drift, `ADP-12` Unticketed lint/type suppression muzzle, `ADP-13` Parser differential/state desync, `ADP-14` Swallowed/misclassified errors & missing audit trail).

---

## 2. Dynamic $K + M$ Role Routing & Plan-Blind Round 1 + Delta Round 2
Every dispatched member separates **`container_agent_id`** (`Core-5`: `iw-planner`, `iw-auditor`, `iw-scout`, `iw-builder`, `iw-sentinel` in `agents/iw-*.md` enforcing write-jail and fallback locks) from **`lens_id`** (progressive-disclosure `agents/lenses/*.md` injected into Slot 1):
- **Domain Specialists ($K \ge 1$):** Selected per touched domain (`product` -> `iw-planner` + `product-analyst`, `architecture` -> `iw-planner` + `system-architect`, `design` -> `iw-planner` + `ux-director`, `data_api` -> `iw-planner` + `system-architect`, `security_ops` -> `iw-auditor` + `ddd-security`, `quality` -> `iw-auditor` + `qa-verification`). Receive fuller context (`Lead`: 5 context slots; `Contributing`: goal, spec slices, contracts).
- **Adversarial Challengers ($M \ge 1$):** Selected per risk vector (`strategy` -> `iw-planner` + `ceo-strategist`, `runtime_stability` -> `iw-auditor` + `eng-manager`, `security_fmea` -> `iw-auditor` + `ddd-security`, `qa_parity` -> `iw-auditor` + `qa-verification`).
  - **Round 1 (Plan-Blind Asymmetric Context):** Receive **only** Goal Anchor, Hard Constraints, and neutral Proposal Summary/Diff—persuasive narrative stripped.
  - **Round 2 (Delta Cross-Examination):** Receive `1-hop` delta of Round 1 findings and Specialist rebuttals to test whether objections survive concrete engineering constraints.

### Asymmetric Context Prompt Template (For Adversarial Challengers)
```markdown
ROLE: Independent Adversarial Challenger (risk focus: <vector>).
GOAL ANCHOR: <1-2 sentence objective summary>
HARD CONSTRAINTS: <non-negotiables, security/port/schema invariants>
PROPOSAL SUMMARY / DIFF: <neutral summary of proposed changes or raw diff>

MANDATE:
1. Persuasive rationale and prior team enthusiasm have been intentionally stripped.
2. Identify >= 2 concrete failure modes, counter-evidence, hidden coupling, or security/cost traps.
3. Empty agreement ("looks good", "great compromise") is invalid. Cite concrete paths, metrics, or edge cases.
```

---

## 3. Pre-Debate CENS / External Evidence Triangulation & Evidence Delta Rubric
Whenever a proposal introduces high novelty, Macro Risk (`confidence < 0.50`), or enters a 2-round deadlock:
1. **Triangulate Physical & External Evidence First (Before Tier-2 HITL):** Inspect codebase symbols, `specs/ARCHITECTURE.md`, project reference slices (`iwish_reference_slice` / `specs/_index/library.yaml` if present), local benchmarks, or external primary docs/CENS research so disputes are settled with empirical facts rather than shifting reading burden onto the user.
2. **Evidence Delta Rubric:** Classify each disputed claim after triangulation:
   - **`Confirmed`:** Primary code/doc/benchmark evidence corroborates the Specialist or Challenger claim.
   - **`Refuted`:** Observable evidence contradicts the claim (must adjust or drop the claim immediately).
   - **`New Discovery`:** Unanticipated constraint, dependency, or edge case surfaced during triangulation.

---

## 4. Architecture Coherence Burden-of-Proof & 4 Cognitive Debias Checks
1. **Architecture Coherence Check (`Burden of Proof`):** Any Specialist or Challenger recommending technology, storage, or topology outside active `specs/ARCHITECTURE.md` carries the burden of proof (latency, ops, cost, migration impact). If adopted by the council, emit an explicit **`## ADR Amendment Proposal`** (`Context | Proposed Decision | Alternatives Rejected | Blast Radius | Rollback Plan`).
2. **4 Cognitive Debias Checks (`cognitive-debias`):**
   - **`CDG-01` Falsifiability Check:** Every winning option must declare what measurable signal or failure threshold would prove the decision **wrong**.
   - **Base-Rate Fallacy & 4 Bias Red-Flags:** Actively scan arguments for *Bandwagon* ("everyone uses X"), *Sunk Cost* ("we already wrote part of it"), *Affect* ("it feels cleaner"), *Availability* ("we used it last sprint"), and *"our problem is unique"* fallacy.
   - **6-Month Pre-Mortem:** Assume the selected design failed catastrophically 6 months after launch—enumerate the top failure chains.
   - **"Why Not" Discarded-Alternative Test:** Document concrete rejection criteria and revisit triggers for every discarded option.

---

## 5. Anti-Sycophancy, 4 Socratic Interrogation Guardrails & Veto Rubric
- **Banned Empty Agreement Phrases:** *"I agree"*, *"Makes complete sense"*, *"Great compromise"*, *"Sounds reasonable without changes"*.
- **Devil's Advocate Trigger:** If the first two perspectives concur with zero concrete objections, run an explicit **Devil's Advocate** pass arguing why the consensus fails in production.
- **4 Socratic Interrogation Guardrails:**
  1. **Goal Anchor:** Keep every follow-up anchored to the primary objective and hard constraints.
  2. **Depth Limiter:** Probe each disputed branch across a soft cadence of `3` follow-ups before calling a vote/pivot checkpoint so interrogation stays sharp without stalling indefinitely.
  3. **Rolling Summary:** Continuously separate **`Locked Decisions`** from **`Pending Deadlocks`**.
  4. **Zero Hybrid Compromise:** On subjective, business-rule, or irreconcilable deadlocks, NEVER fabricate a watered-down compromise—surface the raw opposing trade-offs cleanly.
- **`1 Critical Blocker = STOP Veto` (`GO | CAUTION | STOP`):**
  - **`STOP`:** Triggered immediately if **`>= 1` Critical Blocker** lacks a verified mitigation (auth/tenant bypass, data loss, foundational architecture conflict, falsified core premise, or unbounded query/latency explosion). Specialist majority vote CANNOT override `1 Critical Blocker = STOP Veto`.
  - **`CAUTION`:** Proceed with explicit risk conditions, monitoring, or ADR/Glossary amendment proposal.
  - **`GO`:** Zero unmitigated Critical Blockers; all Tier-1 disputes settled by evidence.
- **Empirical Evidence Check & Release Readiness Conditional Lens:**
  - **Empirical Evidence Check (Technical / Drift):** Technical disputes MUST cite physical AST/symbol lookups, schema definitions, test execution output, or drift scanner evidence rather than speculation.
  - **Release Readiness Conditional Lens:** When assessing readiness to ship/merge, probe rollback safety, canary/feature-flag containment, expand-contract migration reversibility, and production observability.
- **Single-Scribe Rule, `Auto-Resolved Decisions Log` & Transcript Guardrail:**
  - Subagents emit independent outputs only; the Orchestrator acts as Single Scribe writing `debate-transcript.md` (and `.iwish/state/scratch/` evidence) containing the **`Auto-Resolved Decisions Log`** for Tier-1 settled branches.
  - **Domain Soft Guardrail:** Present `debate-transcript.md` and wait for explicit user confirmation before mutating existing Story Acceptance Criteria, PRDs, or ADRs.

---

## 6. Adaptive Execution Modes (`Mode A -> Mode B -> Mode C`) & `independence_grade`

| Mode | Condition | Mechanism | Reported `independence_grade` |
| :--- | :--- | :--- | :--- |
| **`Mode A` (Parallel Native Council)** | Multi-agent / swarm / `spawn_agent` / cross-CLI tools available | Concurrent isolated specialists (`container_agent_id` + `lens_id`) + cross-vendor/model challengers via `swarm`/`Task`/`spawn_agent`/`background_agent` with live cross-examination | `independent_multi_agent` *(or `cross_vendor_independent`)* |
| **`Mode B` (Sequential Clean-Context Relay)** | Concurrency throttled, quota fallback, or single-thread CLI queue | Sequential isolated subagent calls (*Specialist -> Clean Asymmetric Challenger -> Adjudicator*) | `downgraded_same_vendor` *(if forced onto same model/vendor)* |
| **`Mode C` (Single-Context Sequential Fallback)** | No subagent / external CLI available in active sandbox | 3 separated cognitive passes inside current session (*Pass 1 Framing -> Pass 2 Adversarial Red-Team -> Pass 3 Rolling Summary*) | `single_context_sequential` *(flags human confirmation for high-risk gates)* |

---

## 7. Tier-2 User Escalation Guard & Loop-Breaker 2-Turn Fallback
Escalate to human HITL when hitting:
1. **Undefined Business Rule:** Conflicting product policy or user preference not resolved by specs.
2. **Unresolved Technical Deadlock:** Specialists and Challengers remain deadlocked after Pre-Debate / Mid-Debate Evidence Triangulation and Socratic rounds.
3. **High-Impact Macro Risk with Low Confidence (`< 0.50`):** Severe irreversible cost, security, or data-loss risk lacking primary evidence.
4. **Loop-Breaker 2-Turn User Timeout Fallback (`[USER_AWARE_ASSUMPTION]`):** If a Tier-2 escalation receives no human resolution after `2` consecutive user clarification turns (or non-interactive timeout), break the stall by adopting the lower-blast-radius option explicitly tagged **`[USER_AWARE_ASSUMPTION]`** with a rollback/revisit condition in `debate-transcript.md` (never silently treat unconfirmed assumptions as `[USER_CONFIRMED]`).
