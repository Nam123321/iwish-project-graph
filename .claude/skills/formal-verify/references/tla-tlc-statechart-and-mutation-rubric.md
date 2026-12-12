# TLA+ Formal Verification, TLC Statechart & Mutation Check Rubric

## 1. Risk Tiering & Formal Verification Triggers

Formal verification with TLA+ and TLC is computationally rigorous and reserved for high-stakes, concurrent, or distributed protocol components. System components are categorized into three Risk Tiers:

| Risk Tier | Architecture Scope | Verification Strategy | Gating & SLA |
| :--- | :--- | :--- | :--- |
| **Tier 1: Standard / Stateless** | Static UI components, stateless CRUD handlers, presentation views | Unit & integration tests (`run-eval-suite`), AST linting | **0s pass-through** (TLA+ bypassed) |
| **Tier 2: Coordinated Async** | Background job retry queues, cache-aside read-through, standard webhooks | E2E integration tests, idempotency key assertions | Optional lightweight statechart; TLA+ bypassed |
| **Tier 3: Critical Concurrency** | • Distributed worker leases and fencing tokens<br>• Compare-And-Swap (CAS) state machines<br>• Double-entry billing and financial ledger balances<br>• Distributed lock consensus, raft elections, split-brain recovery<br>• Multi-step Saga workflows with non-trivial rollback invariants | **Mandatory Local TLA+ Specification** + **TLC Model Check** + **Mutation Test Gate** | **Hard Block Gate** before code merge |

---

## 2. TLA+ Specification Standards (`specs/formal/<module>/*.tla`)

Every Tier 3 module must have a corresponding specification directory under `specs/formal/<module>/`:
1. `<module>.tla`: The formal specification module.
2. `<module>.cfg`: TLC model checker configuration file.
3. `<module>-statechart.md`: Living Mermaid state machine and counterexample trace documentation.

### 2.1 Canonical TLA+ Structure
```tla
---------------------------- MODULE LeaseManager ----------------------------
EXTENDS Integers, Sequences, TLC

CONSTANTS 
    Workers,      \* Set of concurrent worker processes {w1, w2}
    MaxEpoch      \* Maximum lease generation boundary

VARIABLES 
    currentLeader, \* Active leader in {w1, w2, None}
    leaseEpoch,    \* Monotonic fencing token counter
    workerEpoch    \* Per-worker observed fencing token

vars == <<currentLeader, leaseEpoch, workerEpoch>>

TypeOK == 
    /\ currentLeader \in Workers \cup {"None"}
    /\ leaseEpoch \in 0..MaxEpoch
    /\ \A w \in Workers : workerEpoch[w] \in 0..MaxEpoch

Init == 
    /\ currentLeader = "None"
    /\ leaseEpoch = 0
    /\ workerEpoch = [w \in Workers |-> 0]

AcquireLease(w) == 
    /\ currentLeader = "None"
    /\ leaseEpoch < MaxEpoch
    /\ leaseEpoch' = leaseEpoch + 1
    /\ currentLeader' = w
    /\ workerEpoch' = [workerEpoch EXCEPT ![w] = leaseEpoch']

ReleaseLease(w) == 
    /\ currentLeader = w
    /\ currentLeader' = "None"
    /\ UNCHANGED <<leaseEpoch, workerEpoch>>

Next == 
    \E w \in Workers : AcquireLease(w) \/ ReleaseLease(w)

Spec == Init /\ [][Next]_vars

\* Safety Invariant: At most one worker can hold active lease at any moment
MutualExclusion == 
    \A w1, w2 \in Workers : 
        (currentLeader = w1 /\ currentLeader = w2) => (w1 = w2)

\* Fencing Invariant: Active leader's epoch must equal current system leaseEpoch
FencingTokenValid == 
    currentLeader /= "None" => workerEpoch[currentLeader] = leaseEpoch
=============================================================================
```

---

## 3. Mandatory Mutation Check (Anti-Vacuity Verification)

A formal specification that passes TLC can still be vacuous (e.g., an invariant that is trivially true because a guard prevents the state from ever being explored). To prevent false confidence:

```mermaid
flowchart LR
    OriginalSpec[1. Original Spec] --> TLC1[2. TLC Run Clean]
    TLC1 -- "PASS (0 Violations)" --> Mutate[3. Apply Synthetic Mutation<br/>Invert or weaken guard]
    Mutate --> TLC2[4. TLC Run Mutant]
    TLC2 -- "Violation Detected (Counterexample)" --> Proven[5. Mutation PASS:<br/>Spec is Non-Vacuous & Sensitive]
    TLC2 -- "PASS (Still 0 Violations)" --> Flaw[REJECT: Vacuous Invariant!<br/>Invariants do not constrain state]
```

### 3.1 Mutation Rules
1. **Guard Weakening:** Remove a precondition (e.g. mutate `currentLeader = "None"` to `TRUE` in `AcquireLease`).
2. **Boundary Relaxing:** Mutate token counter condition `workerEpoch' = leaseEpoch'` to `workerEpoch' = leaseEpoch' - 1`.
3. **Execution Assertion:** TLC MUST discover an invariant violation and produce a trace.
4. If TLC fails to detect the introduced bug, the specification is rejected as vacuous.

---

## 4. Automatic Mermaid Statechart & Counterexample Trace Rendering

Whenever TLC produces a counterexample trace (`Error: Invariant MutualExclusion is violated`), `formal-verify` extracts the state sequence into an interactive Mermaid diagram:

```mermaid
stateDiagram-v2
    [*] --> State1: Init (currentLeader = None, epoch = 0)
    State1 --> State2: AcquireLease(w1) [epoch' = 1, currentLeader' = w1]
    State2 --> State3: Buggy Concurrent Acquire(w2) [currentLeader' = w2]
    State3 --> Violation: VIOLATION: MutualExclusion Broken!
```

---

## 5. Cryptographic Commit SHA Drift Tracking (`sync_commit`)

Every verified specification maintains a metadata header in `specs/formal/<module>/README.md`:
```yaml
formal_verification:
  module: LeaseManager
  risk_tier: 3
  model_checker: TLC
  states_explored: 48
  diameter: 8
  mutation_check_passed: true
  verified_commit_sha: "c37678106e63ef1c5472d848fb3d8b8c5b33fafe"
  target_source_files:
    - "src/iwish/core/locking.py"
    - "src/iwish/sync_engine/worktree_coordinator.py"
```

On subsequent `maintain` or `audit-360` runs, compare `git diff <verified_commit_sha>..HEAD -- target_source_files` and classify drift into one of **4 canonical post-commit states**:

| State | Meaning | Required Action |
| :--- | :--- | :--- |
| **`SYNCED`** | Code matches verified model invariants | Pass (`0` re-proof needed) |
| **`MODEL_DRIFT`** | Code evolved validly under an approved ADR/Story | Update `.tla`/`.cfg`, re-run clean TLC + Non-Vacuity Break, advance `verified_commit_sha` |
| **`CODE_BUG`** | Code broke an active safety/liveness invariant | Emit `STOP_BLOCKER` finding and fix implementation immediately |
| **`SPEC_SUPERSEDED`** | Protocol/component retired or replaced | Archive spec and record superseding ADR anchor |

### Statechart Human-Readability Projection (`state(vars)` / `step()`)
Project raw mathematical TLA+ variable tuples into business-readable `state(vars)` labels and action `step()` transitions in `<module>-statechart.md` so reviewers without TLA+ fluency can verify protocol intent directly.
