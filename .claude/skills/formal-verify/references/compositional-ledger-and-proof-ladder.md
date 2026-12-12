# Compositional Verification Ladder, Git-Tracked Property Ledger & Lean Trust Audit

## 1. 4-Tier Verification Ladder

| Tier | Target Scope | Primary Engine / CLI | Required Proof Artifacts |
| :---: | :--- | :--- | :--- |
| **Tier 1** | Stateless CRUD / UI / pure views | `0s` pass-through (unit tests only) | Waive in ledger if tracking code gaps (`iwish formal waive --paths <file> --why "..."`) |
| **Tier 2A** | Deterministic business logic, math/billing, multi-block contracts | `FormalModelVerifier.explore_compositional_blocks()` + `verify_block_seam()` / CrossHair / Hypothesis / fast-check / Schemathesis | 6 property kinds (`state`, `transitions`, `precondition`, `postcondition`, `invariant`, `liveness`), guard-mismatch probe (`!action`), `BOUNDED` honesty check |
| **Tier 3A** | Concurrent protocols, leases, CAS state machines, retries, DAG schedulers | TLA+ / TLC or Quint (`MC.cfg` pass, `MC_bug.cfg` fail, `MC_sanity.cfg` reachability fail) + frozen `Properties.tla` | `specs/formal/<module>/CORRESPONDENCE.md` (`src: path:start-end`), deterministic code repro for every counterexample |
| **Tier 3B** | Algorithmic / graph invariants needing unbounded *for-all-N* proof | Lean 4 + `iwish formal trust-audit --lean-dir specs/formal` | `0` `sorry`/`admit`, `0` custom `axiom`, `native_decide` blocked unless `--allow-native` is disclosed |

## 2. Compositional Blocks -> Seams -> System Methodology
Avoid whole-application state explosion ($O(\prod |S_i|)$) by decomposing into small blocks ($O(\sum |S_i|)$):
1. **Block:** Define `init`, `actions` (`pre`, real pure `apply`, `post`), `invariants`, `liveness`, and `terminal`. Run `FormalModelVerifier.explore_compositional_blocks(...)`. Any step mutation when `pre` returns `False` emits a `guard:<action>` failure AND continues exploring `!<action>` to test which invariants break downstream.
2. **Seam (Assume-Guarantee):** Run `FormalModelVerifier.verify_block_seam(producer_outputs=..., consumer_pre=..., consumer_apply=...)` to prove Producer A's postconditions satisfy Consumer B's preconditions.
3. **Real-Code Repro Gate:** Never classify a TLC/Lean counterexample as `CODE_BUG` until a deterministic reproduction (barriers, fake clock, or controlled executor) fails on the unmodified code. Record unreproduced traces strictly as `SUSPECTED`.

## 3. Git-Tracked Ledger Workflow (`specs/formal/ledger.tsv`)
- `iwish formal cover --paths <file>...` — detects `NO RULE` uncovered logic before modifying code.
- `iwish formal add --id <id> --kind <kind> --property "<sentence>" --covers <paths> --command "<argv>" --level <exhaustive|bounded|sampled>`
- Save a seeded failure log matching `^FAIL\s+\S` in `specs/formal/red/<id>.txt` (without it, status stays `unproven`).
- `iwish formal run --id <id>` — executes via `shell=False` allowlist + `-pgid` reap, refuses `exhaustive` when output contains `BOUNDED`.
- `iwish formal sync --id <id> --note "<what you inspected>"` — advances `covers_hash` ONLY after a green run on the exact current hash.
- `iwish formal correspondence --formal-dir specs/formal` — verifies `src: path:start-end` pointers against real files (`G-FORMAL-LEDGER-INTEGRITY`).

## 4. Minimal Pure-Python Compositional Block Reference Pattern

```python
from iwish.runtime.formal_verifier import FormalModelVerifier

result = FormalModelVerifier.explore_compositional_blocks(
    init_fn=lambda: {"status": "open", "paid": 0, "total": 3},
    actions=[
        {
            "name": "pay",
            "params": lambda _s: [0, 1, 2, 3, 4],  # include refused boundary inputs
            "pre": lambda s, amt: s["status"] == "open" and 1 <= amt <= (s["total"] - s["paid"]),
            "apply": real_pay_fn,
            "post": lambda before, after, amt: after["paid"] == before["paid"] + amt,
        }
    ],
    invariants=[{"name": "bounded-paid", "holds": lambda s: 0 <= s["paid"] <= s["total"]}],
    terminal_fn=lambda s: s["status"] in ("paid", "cancelled"),
)
```
