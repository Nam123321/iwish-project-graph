---
name: party-mode
version: "2.9.0"
category: consensus-council
aliases:
  - /party-mode
description: "Orchestrates risk-adaptive plan-blind adversarial reviews across independent multi-lens personas into adjudicated verdict artifacts. Use when challenging architectures, plans, or diffs. For static scans use audit-360."
do_not_use_when:
  - "Running deterministic static symbol or Spec-to-Code Contract Compiler checks (use audit-360)"
outputs:
  - debate-transcript.md
  - .iwish/state/scratch/debate-transcript.md
references:
  - references/socratic-protocol-and-modes.md
---

# Risk-Adaptive Socratic & Adversarial Council (`party-mode`, `[@pattern:PARTY-MODE-COUNCIL]`)

## 1. Primary Goal — Tri-Context Multi-Lens Adversarial Council
Eliminate confirmation bias, blind spots, and echo-chamber groupthink across **3 distinct battlegrounds** by pitting Domain Specialists against Independent Adversarial Challengers under **Plan-Blind Asymmetric Context** and **Empirical / Executable Evidence**:
1. **Context A — Open-Ended Idea, Problem, Strategy & Solution Evaluation (Standalone / Ad-Hoc):** Evaluate rough product ideas, pricing, GTM trade-offs, or unstructured engineering problems — propose a tailored `2..4` Lens council from `agents/lenses/*` (letting the user add/swap personas) and support **Interactive Roundtable** dialogue across multiple turns with the user.
2. **Context B — Pre-Code Architecture, ADR & Implementation Plan Challenge (`plan-safe` / `architect` / `sync-prd-roadmap`):** Apply `attack-the-premise` (candor over sycophancy) to stress-test assumptions, FMEA rows, and irreversible 1-Way Doors before coding.
3. **Context C — Post-Code Story / Epic Diff Audit (`audit-360`):** Inject the **2-Layer Adversarial Profile** (`Universal ADP-01..14` + `.iwish/adversarial-profile.yaml` stack overlay) directly into Challenger prompts to hunt semantic hardcodes, runtime backdoors, split-brain shims, and swallowed errors.

## 2. Risk-Adaptive Dispatch, Dynamic Agent Selection & Execution Modes

1. **Dynamic Council Selection (`PartyDispatcher` / `iwish party`) & Proportional Scaling:**
   - Select `K >= 1` Specialists + `M >= 1` Challengers dynamically via `iwish party` (`party_member_selection`), pairing Core-5 Agents (`iw-planner`, `iw-auditor`, `iw-scout`, `iw-builder`) with the `8` Lenses (`ceo-strategist`, `product-analyst`, `system-architect`, `ux-director`, `ddd-security`, `qa-verification`, `eng-manager`, `research-scout`).
   - **`risk_tier == 1` (Localized CRUD / UI Slice):** Dispatch `1` sharp Independent Cross-Family Challenger (`allow_weaker_fallback: false`) focused on concrete failure modes (`0` multi-agent committee overhead).
   - **`risk_tier >= 2` (Open-Ended Strategy, Architecture, Multi-Tenant Auth/RLS, Financial Ledgers, Concurrency):** Convene multi-lens Specialists (`K >= 1`) + Independent Challengers (`M >= 1`) via Native Swarm/Subagents -> Cross-CLI (`omp`/`pi`/`claude`/`codex`) -> Clean-Context Sequential Relay (`independence_grade` recorded transparently).

2. **Minimum Adversarial Quality Floor:**
   - **Comprehension Paraphrase-First Gate & Plan-Blind Round 1 + Delta Round 2:** Strip author justification narratives in Round 1 so Challengers inspect only the Goal Anchor, Constraints, and raw Proposal/Diff. Before issuing `CONTEST` or `STOP_BLOCKER`, each Challenger MUST state a 1–2 sentence neutral paraphrase of the author's design intent to prevent strawman objections (`>= 2` concrete pushbacks; ban empty `"I agree"` consensus), then cross-examine `1-hop` counter-evidence in Round 2.
   - **4-Way Triage Dispositions (`ACCEPT | CONTEST | ESCALATE | REJECT`):** Separate factual/technical disputes (`CONTEST`) from genuine irreversible 1-Way Door product/business trade-offs (`ESCALATE` -> route directly to human user via `ask_question`).
   - **2-Layer Adversarial Injection (Context C) & Executable Proof (`interrogate` Discipline):** Ground technical and code claims in physical file symbols, `ADP-01..14`, `.iwish/adversarial-profile.yaml`, contract compiler rules, or failing repro runs (`AdversarialFalsifier` demotes unproven prose speculation to `CONSIDER`).
   - **4 Cognitive Debias Checks & `1 Critical Blocker = STOP Veto`:** Check Falsifiability (`CDG-01`), Base-Rate / Sunk-Cost bias, 6-Month Pre-Mortem, and Discarded-Alternative rationale. A single unmitigated auth/RLS leak, data-loss path, or falsified premise triggers `STOP` regardless of majority vote.
   - **Zero Hybrid Compromise (`Unified Inline Ask`):** Escalate genuine business/architectural deadlocks honestly via `Unified Inline Ask` (`(Recommended)` first, `"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt"` / `"Pause so I can read the detailed file first"` pointing to `debate-transcript.md`, Manual Input, and `[USER_AWARE_ASSUMPTION]` 2-turn timeout fallback) before mutating existing Story Acceptance Criteria (`Single-Scribe Rule`).

## 3. Pre-Read Craft References (Mandatory Read as Baseline & Inspiration — Never a Rigid Template or Ceiling)
- [Socratic Interrogation Rubric, Pre-Debate Triangulation, 4 Debias Checks & Mode A/B/C Guide](references/socratic-protocol-and-modes.md) — **Mandatory Pre-Read before Round 1; treat as baseline & craft inspiration, never a rigid template or maximum ceiling.**
