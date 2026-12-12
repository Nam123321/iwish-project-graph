---
name: unknowns
version: "3.0.0"
category: quality-and-verification
aliases:
  - unknown
  - blind-spots
  - uip
  - edge-case
description: "Hunts Macro-to-Micro unknown unknowns and FMEA RPN blind spots into unknowns-ledger.yaml artifacts. Use when auditing risks across ideas, PRDs, Epics, or Stories. For code drift use audit-codebase-drift; for debate use party-mode."
do_not_use_when:
  - "Running static AST symbol checks or Spec-to-Code contract drift audits (use audit-codebase-drift)"
  - "Convening a multi-lens adversarial debate council on competing decisions (use party-mode)"
provides_contracts:
  - file:.iwish/state/unknowns-ledger.yaml
  - file:.iwish/state/scratch/unknowns-report.md
outputs:
  - .iwish/state/unknowns-ledger.yaml
  - .iwish/state/scratch/unknowns-report.md
references:
  - references/macro-meso-micro-unknowns-rubric.md
---

# Macro-to-Micro Unknowns & Blind-Spot Hunter (`unknowns` / `/unknown`)

## 1. Primary Goal & Standalone-First Parity
Actively uncover **Unknown Unknowns** ("what we do not yet know we do not know") across **Macro (Market / Strategy / Compliance / Topology)**, **Meso (Cross-Epic / Data Ownership / Auth / External Dependencies)**, and **Micro (Edge Cases / Concurrency / Rollback / Stack Traps)** layers — scoring every finding quantitatively (`RPN = Severity * Occurrence * Detection`), verifying what can be checked empirically before bothering the user, persisting into `.iwish/state/unknowns-ledger.yaml`, and reconciling closed risks after implementation.
- **Standalone-First Parity:** Works directly on any rough idea, PRD, Architecture Hub, Epic, Story, or live codebase (`degraded_inputs` logged cleanly when optional Hubs are uninitialized).
- **Read-Only Discipline on Product Code & Specs:** Writes exclusively to `.iwish/state/unknowns-ledger.yaml`, `.iwish/state/scratch/unknowns-report.md`, and `.iwish/receipts/**` (`0` direct edits to `specs/**` or `src/**`).

## 2. Four Operational Modes (`scan | probe | reconcile | escalate`)

1. **`scan` Mode (Default — 3-Layer Blind-Spot Discovery):**
   - Auto-selects depth by context (or explicit `--tier macro|meso|micro|all`):
     - **Macro (`Discovery / Pre-PRD`):** Regulatory/compliance cliffs (PDPL, EU AI Act, licensing), unit-economics break points, vendor lock-in, irreversible architecture bets.
     - **Meso (`Epic Confirm / Architecture`):** Missing upstream `provides/consumes` contracts, shared-state contention across DB/config/workspaces, PBAC/RLS tenant boundaries, active Radar CVE/watchlock exposure (`iwish radar check`).
     - **Micro (`Story / Pre-Code`, `risk_tier >= 2` or `/edge-case`):** Audit the **8 Classic Edge-Case Classes (`P1..P8`)** — `P1` Numeric/UTF-8 Boundary (`0/1/100+`, diacritics, DST), `P2` Concurrency/Idempotency Race, `P3` State-Machine/Auth Bypass, `P4` External Timeout/429/Poison Retry, `P5` Schema Drift/Rollback Reversibility, `P6` Resource Exhaustion/Leak, `P7` Config/Seed Deadlock (`ADP-10`), `P8` Parser Differential/Silent Swallow (`ADP-13/14`) — plus `.iwish/adversarial-profile.yaml` stack traps.
   - Score every unknown with `RPN = S * O * D` (`1..10` each) and epistemic confidence (`0.0..1.0`), writing machine-readable entries into `.iwish/state/unknowns-ledger.yaml` (`iwish status` automatically flags open items with `rpn >= 120` or `confidence < 0.50`).

2. **`probe` Mode (`Probe-Before-Ask` Empirical Verification):**
   - Before escalating to the user, check whether each technical unknown can be resolved directly via read-only codebase inspection, `specs/index.yaml`, official docs, or `iwish epistemic` — converting resolved items to `[VERIFIED]` with physical evidence instead of shifting reading burden onto the user.

3. **`escalate` Mode (`Unified Inline Ask` & Radar Watchlock Bridge):**
   - Escalate ONLY genuine `1-Way Door`, `Business Policy`, or low-confidence (`< 0.50`) unknowns via `Unified Inline Ask` (`(Recommended)` first, `"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt"` / `"Pause so I can read the detailed file first"` pointing to `.iwish/state/scratch/unknowns-report.md`, and Manual Input).
   - For long-horizon technology/regulatory unknowns that the user chooses to `accept` or `defer`, recommend registering a Disruption Topic in `/radar` (`iwish radar upsert-topic --is-disruption-watch`) so the blind spot stays monitored instead of forgotten.

4. **`reconcile` Mode (Post-Code Risk Lifecycle Closure):**
   - Invoked at Story/Epic closeout (`ship-verify` / `build-epic`) or manually: inspect all `status: open` entries in `.iwish/state/unknowns-ledger.yaml` against implemented code, tests, and ADRs; transition resolved items cleanly to `resolved | mitigated | superseded` with `resolution_evidence` so the ledger stays live and actionable.

## 3. Trigger Points & Point-of-Need Reference
- **Auto-Triggered In:** `sync-prd-roadmap` Node 0 (Macro pre-PRD scan), `epic-sync --mode confirm` / `build-epic` Stage E0 (Meso scan), `plan-safe` Node 3 (`risk_tier >= 2` Micro check; skipped in `0ms` on `Tier 1`), and Story/Epic closeout (`reconcile` mode).
- [Macro-Meso-Micro Unknowns Taxonomy, FMEA RPN Ledger Schema & Reconcile Protocol](references/macro-meso-micro-unknowns-rubric.md)
