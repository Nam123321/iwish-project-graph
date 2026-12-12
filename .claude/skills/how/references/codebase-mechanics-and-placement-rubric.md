# Reference: Codebase Mechanics & Placement Rubric (`how`)

## 1. Evidence-First Mechanics Tracing (`pstack/how`)
- Always ground every claim in an inspected `path/to/file:line` range.
- Summarize the real execution path in `3–6` crisp steps (`Trigger -> Resolver/Router -> Core Engine -> State/Output`) before detailing edge branches.
- Distinguish verified implementation behavior (`FACT`) from unverified assumptions (`HYPOTHESIS`).

## 2. New Code Placement Checklist
1. Check `iwish.config.yaml` (`colocation`) and `specs/ARCHITECTURE.md` layer boundaries.
2. Confirm import direction rules (zero upward or cyclic imports).
3. Cite `>= 1` existing sibling file demonstrating the exact pattern and test location (`tests/`).
