# `/garden-repo` Chesterton's Fence, Modes & Anti-Code-Golf Rubric (`[@pattern:GARDEN-REPO-RUBRIC]`)

## 1. Chesterton's Fence Safety Rule
Never delete code, guards, retries, locks, or helper modules blindly because they look verbose:
- **`SAFE_PRUNE`:** Dead private helpers with 0 AST/dynamic references and 0 safety commit history; scratch artifacts `> 7` days old; `AGENTS.md` style rules already enforced by `ruff`/`mypy`/`eslint`/gates.
- **`NEEDS_PROOF`:** Any God file (`> 1,500` LOC or churn `>= 10`) or function touched by recent `fix|bug|security|revert|rls|auth|race|lock|guard` commits. Run `/why` first to document which invariant must stay preserved before splitting or simplifying.

## 2. Mode & Boundary Matrix
| Mode | Cadence / Trigger | Scope & Action | Verification Wall |
| :--- | :--- | :--- | :--- |
| `--mode micro` | End of `/build-epic` or maintenance cycle | Dead private helpers, stale scratch/story markers, duplicated `AGENTS.md` prose, net simplification without dropping invariants | Characterization + regression tests + `iwish verify static --changed` |
| `--mode deep` | Periodic health cycle or God-file cohesion smell | 1 subsystem per cycle inside isolated worktree (`/arena`) Via Negativa challenge to eliminate redundant wrappers/indirection and improve maintainability | Hidden/behavioral suite + `iwish verify static` + readability check (`<= 1` PR per subsystem) |
| `--self` | Manual or via `/self-evolve --garden` | Scans `Iwish-2.0` skills, flows, gates (`C1..C7`), and `src/iwish/` God files (`advisory_only` on prose rules) | All test shards + `iwish gate --check-framework` + `CHECKSUMS.txt` |

## 3. Anti-Code-Golf Guardrails
- Reject changes that shrink lines only by compacting readable functions into dense one-liners or dropping edge-case validation at trust boundaries.
- Report real simplicity metrics alongside LOC removed: module count, exported symbol count, indirection hops, and runtime behavioral test pass rate.
