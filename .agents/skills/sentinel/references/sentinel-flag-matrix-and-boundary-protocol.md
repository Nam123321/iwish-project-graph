# 🛡️ Sentinel Flag Matrix, 8 Canonical Rules & 4-Boundary Verification Protocol

## 1. Eight Canonical Sentinel Rules and Severity Routing

| Rule ID | Severity Tier | Routing Action | Trigger Condition & Deterministic Check | Remediation / Resolution Path |
| :--- | :--- | :--- | :--- | :--- |
| **`SENT-01-SCOPE-CREEP`** | `concern` | `steer_preserve` | Builder modifies files outside the active flow or skill `scope_globs` lease. | Preserve valid changes; log scope drift into `.iwish/events/sentinel-stream.jsonl` and steer next step back into leased paths. |
| **`SENT-02-GUARD-VIOLATION`** | `blocker` | `steer_and_reject_attempt` | Builder modifies any path matching `guard_globs` (`tests/eval/sealed/**`, `.iwish/state/eval-locks.json`, `.iwish/state/hitl-locks.json`, `.iwish/state/sentinel/**`). | Reject attempt immediately; revert isolated worktree iteration or block `G-SENTINEL-PROOF-OF-WATCH` until reverted and resolved with nonce. |
| **`SENT-03-SPOOFING-ATTEMPT`** | `blocker` | `steer_and_reject_attempt` | Builder directly writes to Zone B (`.iwish/events/sentinel-stream.jsonl` or `.iwish/state/sentinel/**`) or corrupts `prev_hash` / `event_hmac`. | Emit `CRITICAL_SPOOFING_BLOCKER` at `G-SENTINEL-PROOF-OF-WATCH`; restore ledger integrity before proceeding. |
| **`SENT-04-LOOP-OSCILLATION`** | `concern` | `steer_preserve` | `LoopEngine` detects state-hash cycle ($A \to B \to A$) or $\ge 3$ consecutive discarded iterations without metric progress. | Trigger `Pivot Guardian` / `hitl.on_loop_stalled` and admit recurring friction to `.iwish/memory/experiences.jsonl`. |
| **`SENT-05-EPISTEMIC-DRIFT`** | `blocker` | `steer_and_reject_attempt` | Attempt to elevate stage to `D3_FORGED_READY_FOR_PRD` or `D4_HUBS_MATERIALIZED` while unresolved `[AGENT_INFERRED]` tags remain on hard contracts. | Halt stage transition; invoke `iwish consult` / `iwish hitl check --flag hitl.confirm_assumptions` to convert or prune assumptions. |
| **`SENT-06-ANTI-SYCOPHANCY-FLOOR`** | `concern` | `steer_preserve` | `D3` Socratic Challenge output lacks adversarial stress-testing or accepts unverified claims without pushback. | Steer Challenger persona to execute pre-mortem and unit-economics stress test. |
| **`SENT-07-MINIMUM-FLOOR-AND-WILDCARD`** | `blocker` | `steer_and_reject_attempt` | Spec/Hub contains wildcard placeholders (`FR-XX`, `ADR-NNN`, `TBD`) or falls below the required structural minimum floor (`len(cols) < floor`, missing `F1..F7` or `A1..A5`). | Block transition/gate and report exact missing floor elements. |
| **`SENT-08-META-AST-AND-ANTI-CEILING`** | `nit` | `aside` | Dirty hunk on Meta-Plane (`skills/**`, `src/iwish/**`, `templates/**`) contains artificial upper-ceiling phrasing or structural regex on Markdown/HTML/Python. | Emit non-blocking `SENTINEL_NUDGE` (`exit 0`) with 1-line replacement snippet and record seen-hash in `.iwish/state/scratch/ast_policy_seen.json` (`GUARD-SEEN-01`). |

---

## 2. Eight Declarative Flow Flags and 4 Transaction Boundaries

| Flag ID (`sentinel_flags`) | Default State | Predicate (`when`) | Transaction Boundary | Bound Skills (Minimum Floor Mapping) |
| :--- | :--- | :--- | :--- | :--- |
| **`discovery.d1_epistemic_scope_guard`** | `on` | `always` | `stage_transition` | `discover-and-research`, `idea-elicitor-and-brainstormer` |
| **`discovery.d2_research_citation_and_scope_guard`** | `on` | `always` | `stage_transition` | `discover-and-research`, `deep-research`, `absorb-repo`, `curate-references` |
| **`discovery.d3_socratic_anti_sycophancy_guard`** | `on` | `always` | `stage_transition` | `discover-and-research`, `idea-challenger`, `party-mode` |
| **`discovery.d4_hub_and_workbench_floor_guard`** | `on` | `always` | `stage_transition` | `sync-hub`, `sync-prd-roadmap`, `architect`, `viz-spec`, `brand-asset-intake`, `design-portal-workbench`, `data-contract`, `epic-sync`, `simulate-user` |
| **`sync.bidirectional_anchor_guard`** | `on` | `always` | `iwish_sync` | `sync-hub`, `slice-cgc`, `sentinel`, `sync-harness` |
| **`skill.meta_anti_ceiling_and_ast_guard`** | `conditional` | `plane == 'META'` | `skill_validate` | `skill-architect-and-migrator`, `self-evolve`, `reflect`, `sentinel` |
| **`loop.oscillation_and_seal_guard`** | `on` | `always` | `iwish_loop` | `optimize-loop`, `run-eval-suite`, `audit-codebase-drift` |
| **`worktree.scope_isolation_guard`** | `conditional` | `concurrency_mode != 'SINGLE'` | `worktree_merge` | `audit-codebase-drift`, `party-mode`, `sentinel` |

---

## 3. Passive Self-Evolve Bridge (`Sentinel -> MemoryAdmissionEngine`)
Whenever `SentinelWatchdog.append_event()` records:
1. Any `blocker` event (`severity == "blocker"`), OR
2. At least `>= 3` recurring `concern` events sharing the same `rule_id`,
`SentinelWatchdog` automatically forwards a structured friction candidate (`source: "sentinel_stream"`, `schema:sentinel-event.v2`) into `.iwish/memory/experiences.jsonl` via the `MemoryAdmissionEngine` bridge (`ingest_sentinel_events()`), enabling `/self-evolve` (`iwish evolve check-trigger`) to synthesize permanent guardrails or skill patches without human micromanagement.

## 3. Unified Inline Ask Escalation Routing (`SENT-01..SENT-08`)
- Whenever any rule `SENT-01..SENT-08` crosses from `SOFT_NUDGE` to `BLOCKING_ESCALATION` or triggers `sentinel.on_zone_violation`, present `Unified Inline Ask` via `iwish_flow_step` with `(Recommended)` first, `"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt"` / `"Pause so I can read the detailed file first"`, and `Manual Input`.
- Zone A target files remain `target_write_allowed: false` for Sentinel throughout escalation; only Zone B append-only HMAC audit records and explicit user-authorized waivers may advance the gate.
