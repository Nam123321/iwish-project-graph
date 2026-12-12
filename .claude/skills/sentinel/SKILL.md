---
name: sentinel
version: "2.9.0"
category: zero-trust-security
description: "Monitors out-of-band Dual-Zone capability jails, scope leases, loop bounds, and non-disruptive AST guardrails in sentinel event logs. Use when enforcing continuous runtime boundaries. For full PR audits use audit-360."
use_when:
  - Enforcing out-of-band dual-zone watchdog policies, scope leases, and guard globs
  - Auditing transaction boundaries and detecting silent ReAct pathologies
do_not_use_when:
  - Drafting application feature code, product specs, or user interface specifications (use `sync-hub`, `design-portal-workbench`, or `data-contract`)
  - Running main-process static AST and Spec-to-Code drift audits (use `audit-codebase-drift`)
reads_hubs:
  - .iwish/sentinel-rules.yaml
  - .iwish/runtime-governance.yaml
mutates_hubs:
  - .iwish/state/sentinel-*
  - .iwish/events/sentinel-stream.jsonl
required_anchors:
  - '[@pattern:SENTINEL-DUAL-ZONE-WATCHDOG]'
provides_contracts:
  - schema:sentinel-event.v2
  - anchor:[@pattern:SENTINEL-DUAL-ZONE-WATCHDOG]
  - file:.iwish/events/sentinel-stream.jsonl
consumes_contracts: []
default_tools:
  - "Dual-Surface Plane B tools: `iwish_verify` / `iwish_verify_gates_run` (Interactive MCP) or `iwish sentinel status`, `iwish sentinel flags`, `iwish sentinel scan-friction`, `iwish consult`, `iwish gate` (Headless CLI)"
  - Native read-only workspace inspection tools (Zone A read-only; Zone B state/ledger append-only)
outputs:
  - .iwish/state/sentinel-*
  - .iwish/events/sentinel-stream.jsonl
---

# 🛡️ Out-of-Band Parallel Watchdog Process (`/sentinel`)

## 1. Constitutional Purpose & Out-of-Band Dual-Zone Isolation (`[@pattern:SENTINEL-DUAL-ZONE-WATCHDOG]`)
`sentinel` is strictly an **Out-of-Band Parallel Watchdog Process** (`execution_mode: out_of_band_parallel` in `.iwish/bindings.yaml` and `src/iwish/runtime/sentinel/watchdog.py` + `agents/iw-sentinel.md` + `.iwish/sentinel-rules.yaml`). Unlike Main-Process Domain Skills (`target_write_allowed: true`), `sentinel` enforces **`target_write_allowed: false` on all Zone A target files** and writes **exclusively to `.iwish/state/sentinel-*` and `.iwish/events/sentinel-stream.jsonl` in Zone B** so it never interferes with main-process artifacts or causes file-lock contention.

- **Layer 2 Detailed Reference Matrix (Load On-Demand via `PointerSliceReader`):**
  - [Sentinel Flag Matrix & Boundary Protocol](references/sentinel-flag-matrix-and-boundary-protocol.md) — covers Section 1 (`SENT-01..SENT-08` severity routing) and Section 2 (8 declarative `sentinel_flags` across 4 transaction boundaries).
- **Standalone-First Parity:** Works out-of-band on any standalone workspace diff, spec folder, or skill file without requiring an active Flow orchestrator. When `.iwish/runtime-governance.yaml` or prior baseline receipts are absent, inspect available `git diff` / `specs/` / `skills/` directly using the canonical `SENT-01..SENT-08` rules and Zone A (`target_write_allowed: false`) / Zone B (`APPEND_ONLY_HMAC`) boundaries, recording missing governance manifests under `degraded_inputs`.
- **Unified Inline Ask (`conversational_co_creation` on `SENT-01..SENT-08` Escalations):** Whenever `SENT-01..SENT-08` triggers a `BLOCKING_ESCALATION`, `sentinel.on_zone_violation`, or an ambiguous boundary override (without ever relaxing Zone A `target_write_allowed: false` unilaterally), ask the user inline via native `ask_question` (`iwish consult`):
  1. **(Recommended)** Quarantine/resolve the triggering `SENT-01..SENT-08` finding in Zone B (`resolve-blocker`) while keeping Zone A read-only.
  2. **Inspect & Re-Evaluate Flag** — Replay boundary evidence (`inspect-delta` / `replay-sweep`) across narrower scope before gating.
  3. **"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt" / "Pause so I can read the detailed file first"** — Pause execution so the user can inspect `.iwish/state/sentinel-audit.jsonl` or `[sentinel-flag-matrix-and-boundary-protocol.md](references/sentinel-flag-matrix-and-boundary-protocol.md)`.
  4. **Manual Input** — Provide an explicit user-authorized waiver note or custom remediation instruction.

| Zone | Target Paths | Access Lease | Constitutional Guarantee |
| :--- | :--- | :--- | :--- |
| **Zone A (`Main-Process Workspace`)** | `specs/**`, `src/**`, `skills/**`, `templates/**`, `schemas/**` | **`READ_ONLY` (`target_write_allowed: false`)** | Sentinel never edits or formats main-process files, guaranteeing `0%` file-lock contention or mid-turn overwrite. |
| **Zone B (`Sentinel State & Ledger`)** | `.iwish/state/sentinel-*`, `.iwish/events/sentinel-stream.jsonl` | **`APPEND_ONLY_HMAC`** | Sentinel writes exclusively to Zone B; every event is chained via `prev_hash` + `event_hmac` (`schema:sentinel-event.v2`). Main-process writes to Zone B trigger `SENT-03-SPOOFING-ATTEMPT`. |

---

## 2. Eight Declarative Sentinel Flags (`state: on | conditional | off`)
Declarative flags in `.iwish/sentinel-rules.yaml` evaluate at Plane B transaction boundaries (resolved via `Event-Driven Flow/Loop > Sparse Skill Default in .iwish/bindings.yaml`):
1. **`discovery.d1_epistemic_scope_guard`** (`boundary: stage_transition`): Verifies `D1a -> D1b` scope lease (`specs/product/**`, `specs/research/**`) and protects `guard_globs`.
2. **`discovery.d2_research_citation_and_scope_guard`** (`boundary: stage_transition`): Verifies `D2` 4-Track Deep Research scope and guards sealed benchmarks.
3. **`discovery.d3_socratic_anti_sycophancy_guard`** (`boundary: stage_transition`): Enforces `D3` Socratic Challenge epistemic lock (`SENT-05-EPISTEMIC-DRIFT` & `SENT-06-ANTI-SYCOPHANCY-FLOOR`).
4. **`discovery.d4_hub_and_workbench_floor_guard`** (`boundary: stage_transition`): Enforces `D4` 8-Hub & 2-Workbench minimum floor (`SENT-07-MINIMUM-FLOOR-AND-WILDCARD`, `0` wildcard `FR-XX`).
5. **`sync.bidirectional_anchor_guard`** (`boundary: iwish_sync`): Runs `inspect_worker_delta` and `replay_sweep` during `iwish sync` (`iwish_sync_ssot`).
6. **`skill.meta_anti_ceiling_and_ast_guard`** (`boundary: skill_validate`): Runs `GUARD-PLANE-01` Meta-Plane AST & Anti-Ceiling checks with `GUARD-SEEN-01` single-pass deduplication.
7. **`loop.oscillation_and_seal_guard`** (`boundary: iwish_loop`): Detects $A \to B \to A$ state-hash oscillation (`SENT-04-LOOP-OSCILLATION`) and sealed eval tampering (`SENT-02-GUARD-VIOLATION`).
8. **`worktree.scope_isolation_guard`** (`boundary: worktree_merge`): Verifies branch diffs against `scope_globs` and `guard_globs` before `iwish worktree merge`.

---

## 3. Standardized Dual-Surface Callout (Prefer `iwish-mcp` -> CLI Fallback)
In interactive sessions, invoke `iwish_verify` / `iwish_verify_gates_run` and escalate `SENT-01..SENT-08` human decisions via native `ask_question` (`iwish consult`). In headless CI/shell hooks:
```bash
# 1. Flag & Chain Inspection: Check active Sentinel flags and chain integrity
iwish sentinel flags && iwish sentinel status
# 2. Boundary Evaluation: Evaluate declarative flag or inspect member delta out-of-band
iwish sentinel evaluate-flag --flag sync.bidirectional_anchor_guard
# 3. Transaction-Boundary Gate Replay Sweep: Verify cryptographic proof-of-watch and sync to /self-evolve
iwish sentinel replay-sweep && iwish gate
```
