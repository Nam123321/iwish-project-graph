# 8-Dimension Memory Admission Scoring Rubric, PII Redaction & Lifecycle Governance (`reflect`)

> **Canonical Reference:** Supports `skills/reflect/SKILL.md` (`aliases: ["admit-memory", "retro", "retrospective", "memory-admission"]`) and Plane B engine `src/iwish/sync_engine/memory_admission.py` + `src/iwish/sync_engine/progressive_jit_engine.py` (`DomainValidityPolicy`).

---

## 1. Mandatory Pre-Write PII & Secret Redaction Gate
Before persisting any candidate to `.iwish/memory/experiences.jsonl`, `.iwish/memory/heuristics.jsonl`, or `.iwish/memory/capability-bounties.jsonl`:
1. **Secret Scrubbing (`redact_secrets_from_state`):** Strip PEM private key blocks (`-----BEGIN ... PRIVATE KEY-----`), `Bearer <token>` headers, JWTs (`eyJ...`), OpenAI/Anthropic/Google/GitHub/Slack API keys (`sk-*`, `AIza*`, `ghp_*`, `gho_*`, `xox*`), URL credentials (`https://user:pass@`), secret query parameters (`?api_key=`, `?token=`, `?secret=`), and `.env` assignments (`password=`, `api_key=`, `access_token=`).
2. **PII Scrubbing:** Mask raw email addresses, phone numbers, residential addresses, raw OAuth/session cookies, and unhashed user identifiers (`user_id` -> anonymized role or SHA-256 prefix) before writing JSONL lines.
3. **Structured Trace Transformation:** Raw Langfuse or harness session transcripts MUST be parsed into redacted structured schemas (`harvest-trace`) rather than dumped verbatim into memory ledgers.

---

## 2. The 8 Scoring Dimensions (`0.0 .. 10.0` Scale)
1. **`severity`:** Impact level of the friction or bug (`1`: minor hint, `3`: moderate slowdown, `5`: catastrophic halt or data loss; scaled `sev * 2.0`, decoupled to `>= 8.0` for `METHODOLOGICAL_FRAMEWORK` & `HARNESS_SYNERGY_DISCOVERY`).
2. **`reproducibility`:** Can the failure or friction be reliably reproduced in an isolated sandbox?
3. **`generalizability`:** Does this rule apply across multiple stories/epics/sessions rather than an isolated single-line quirk?
4. **`root_cause_clarity`:** Is the root cause identified down to the AST, contract, or configuration level?
5. **`actionability`:** Does the proposed rule specify an unambiguous check (`when <context> -> avoid <pitfall> -> do <recommended>`)?
6. **`non_redundancy`:** Is this insight distinct from existing `ACTIVE` heuristics in `heuristics.jsonl`?
7. **`safety_impact`:** Does adhering to this rule prevent security leaks, tenant boundary violations, port conflicts, or worktree corruption?
8. **`verification_evidence`:** Is there a deterministic test, AST check, or CLI command verifying compliance?

### Admission Decision Formula (`admission_threshold: 0.80`)
- `base_avg = sum(dimension_scores.values()) / 8.0`
- `discovery_bonus = 0.25` for `METHODOLOGICAL_FRAMEWORK` or `HARNESS_SYNERGY_DISCOVERY`
- `avg_score = min(10.0, base_avg + discovery_bonus)`
- `adm_thresh = admission_threshold * 10.0` -> **`8.0`** (from `.iwish/runtime-governance.yaml`: `admission_threshold: 0.80`)
- `admitted = (avg_score >= 8.0) or (severity >= 4)`
- When admitted, entries are merged in-memory and flushed atomically to `.iwish/memory/{experiences,heuristics}.jsonl` under `exclusive_file_lock` + `.jsonl.tmp` atomic replace.

---

## 3. Memory Lifecycle State Machine (`ACTIVE | STALE_NEEDS_REVERIFY | SUPERSEDED`)

| State | Entry / Transition Condition | CGC Slot 4 (`slice-cgc`) Injection | Next Actions |
| :--- | :--- | :--- | :--- |
| **`ACTIVE`** | Newly admitted (`avg_score >= 8.0` / `>= 0.80` or `severity >= 4`) with `confidence >= 0.50` | **Allowed** (`valid: True, injectable: True`) | Maintain `hit_count`; promote to gate when `severity >= 4` and `hit_count >= 3` |
| **`STALE_NEEDS_REVERIFY`** | `confidence < 0.50`, referenced `affected_artifact` SHA-256 drifted, or contradictory execution evidence observed | **Blocked** (`valid: True, injectable: False`) | Re-verify via test/replay -> restore `ACTIVE` OR retire to `SUPERSEDED` |
| **`SUPERSEDED`** | Replaced by a newer `ACTIVE` heuristic, promoted into a deterministic Watchmen gate (`PROMOTE_TO_GATE` / `promoted_to_gate: true`), or retired during `self-evolve` | **Strictly Excluded** (`valid: False, injectable: False`) | Retain only as audit lineage (`superseded_by`, `superseded_at`); never inject into Slot 4 |

---

## 4. Promotion & Supersession Conflict Resolution (`Unified Inline Ask`)
When a candidate rule overlaps an existing `ACTIVE` heuristic or crosses `PROMOTE_TO_GATE` thresholds:
- Present `(Recommended)` first (e.g. supersede obsolete `ACTIVE` entry with `status: SUPERSEDED` + `superseded_by` lineage pointer and write redacted new `ACTIVE` heuristic), alongside merge/reverify options, both bilingual pause-to-read choices, and native `"Manual Input"`.
- On missing ledgers (`degraded_inputs: ["missing_memory_ledgers"]`), initialize empty `.iwish/memory/` files cleanly without aborting.
