# Reference: SBRP Triage, Causal Chain Proof & 3-Hop Sibling Sweep (`fix-bug`)

## 1. FMEA Risk Priority Number (`RPN = S * O * D`) & SBRP Tier Matrix
Score every reported defect before touching production code:
- **Severity (`S`, 1..10):** Security/tenant leak or data loss = `9..10`; core workflow breakage = `6..8`; localized UI/edge glitch = `1..5`.
- **Occurrence (`O`, 1..10):** Always reproducible / hot path = `8..10`; intermittent / conditional = `4..7`; rare corner case = `1..3`.
- **Detection (`D`, 1..10):** Silent corruption / zero test coverage = `8..10`; caught in staging/logs = `4..7`; caught immediately by unit assertion = `1..3`.

| SBRP Tier | `RPN` Threshold | Required Investigation & Verification Floor (`>=` Minimum) |
| :--- | :---: | :--- |
| **`Lite`** | `RPN < 15` | Verified minimal causal trace (`A -> B -> Bug`), `>= 1` `RED -> GREEN` regression test, `iwish verify static --changed`. |
| **`Standard`** | `15 <= RPN <= 59` | Full causal chain (`A -> B -> C -> Bug`), `1..3` hop blast-radius scan via `iwish impact`, sibling pattern-class sweep, `RED -> GREEN` regression + `iwish sync --from-code --dry-run`. |
| **`Full`** | `RPN >= 60` | Full causal chain + `.iwish/state/unknowns-ledger.yaml` FMEA update, 3-hop caller/callee & sibling sweep, Convergent/Divergent contract audit, `Unified Inline Ask` if contracts/tenant boundaries shift, `/code-review`, and `/reflect` heuristic graduation check (`PROMOTE_TO_GATE`). |

## 2. Main-Branch Pre-Check & 2x Surface Repro Discipline
- **Upstream Pre-Check:** Check `git log --oneline -n 20` and open PRs first so you never re-debug an already merged fix.
- **2x Live Repro:** Reproduce at least twice on the real failing surface (browser/UI DOM, live HTTP route, or real CLI command). Revert any exploratory debug logging or failed probe immediately before writing the actual fix.

## 3. Causal Chain Gate & Convergent vs. Divergent Triage
1. **Causal Chain (`A -> B -> C -> Bug`):** Document trigger input (`A`) -> intermediate state/control transfer (`B`) -> root fault site (`C`, exact `file:line`) -> observed failure (`Bug`). Shotgun edits without a verified causal chain are prohibited.
2. **Convergent Bug:** Implementation violates existing `story.md` ACs, `specs/DATA_AND_API.md`, or `specs/DESIGN.md` contracts -> fix code + regression test without mutating SSOT contracts.
3. **Divergent Bug:** Existing specs/contracts are contradictory or incomplete -> **STOP** autonomous contract mutation and consult the user via **`Unified Inline Ask`** (`(Recommended)` first + pause-to-read option + Manual Input) before editing `story.md` or Macro Hubs.

## 4. 3-Hop Blast-Radius & Sibling Pattern-Class Sweep
- Traverse `1..3` hops via `iwish_context_impact` (`iwish impact <id>`) and import/caller search (`rg`).
- Search the codebase for sibling modules sharing the exact anti-pattern class (e.g., missing `tenantId` filter, unguarded `JSON.parse`, missing timeout, unawaited async handler, unhandled encoding boundary) and patch or log all siblings in the same sweep.
