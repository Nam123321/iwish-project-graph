# Reference: Archaeology & Chesterton's Fence Rubric (`why`)

## 1. Chesterton's Fence Principle (`pstack/why`)
Never recommend removing a guard, timeout, lock, or seemingly odd branch until its originating failure mode is understood and proven obsolete.

## 2. Mandatory Evidence Tagging
- **`[FACT]`:** Directly verified from a commit SHA (`git log -S/-L`), PR note, `[@adr:*]` section, or `lessons-ledger.jsonl` entry (always include exact citation).
- **`[HYPOTHESIS]`:** Reasonable inference when commit messages are terse or history was squashed — explicitly marked so callers never mistake inference for recorded history.
- **Safe-to-Change Conditions:** State clearly what invariant must still hold (or what test must stay green) if the caller decides to revise the mechanism.
