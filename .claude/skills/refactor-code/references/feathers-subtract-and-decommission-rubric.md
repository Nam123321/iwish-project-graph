# Reference: Feathers Characterization, Subtract-Before-Add & Zero-Clone Decommission (`refactor-code`)

## 1. Backlog Guard & 3-Tier Story Refactor (`Safeguard E4`)
- **Backlog Guard:** `/refactor-code` (`/refactor-story`) applies ONLY to `completed`, `in_review`, or `qa_rejected` stories. If a story is `draft` or `ready`, refuse and route to `/epic-sync --story <id>`.
- **Tier 1 — Macro Hub Living Baseline Pull (`Safeguard E4`):** Read current `specs/DATA_AND_API.md`, `specs/DESIGN.md`, and `specs/ARCHITECTURE.md` instead of stale `story.md` snapshots; preserve original business ACs (`AC-1..N`) and transition `story.md` status from `completed` to `refactored`.
- **Tier 2 — `FACT -> HYPOTHESIS` Demotion & Surgical Hunk Edit:** Demote unverified historical technical assumptions (`verified_fact` -> `hypothesis_pending_reverify`) until re-confirmed against code. Edit via surgical `edit_file` hunks only (never overwrite `story.md` wholesale).

## 2. Feathers Characterization Tests & Subtract Before You Add
- **Feathers Characterization Test:** Write `>= 1` passing test capturing exact external outputs, side effects, and error contracts BEFORE altering implementation internals. Never change behavior and structure in the same untested step.
- **Subtract Before You Add (`pstack/refactoring`):** Delete dead paths, duplicate helpers, and stale flags before adding new layers.
- **Minimize Reader Load (`< 30s` Readability Bar):** After refactoring, re-read the diff as a newcomer. If control flow, naming, or indirection takes longer to grasp than before, revert cleanly instead of shipping premature abstraction.

## 3. Zero-Clone Decommission & `.iwish/state/decommission-ledger.json`
- **Migrate Callers Then Delete Legacy APIs:** Never leave `v1`/`v2` clones, `*_v2.*` files, or silent compatibility wrappers side-by-side in `src/`. Update all callers and delete legacy modules in the same atomic wave.
- **Decommission Ledger Schema:** Write `.iwish/state/decommission-ledger.json` before running `iwish ops verify-decommission --ledger .iwish/state/decommission-ledger.json`:
```json
{
  "schema_version": "1.0",
  "removed_files": ["src/legacy_module.py"],
  "removed_symbols": ["old_helper_fn"]
}
```
- The verifier confirms every listed file is absent from disk and `0` live references to `removed_symbols` remain in `src/`.
