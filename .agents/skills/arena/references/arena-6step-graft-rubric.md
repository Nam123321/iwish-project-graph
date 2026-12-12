# 6-Step Arena Framing, Blind Rubric & Surgical Graft Discipline (`arena`)

## 1. When to Enter the Arena (And When NOT To)
- **Enter Arena When:**
  - `risk_tier >= 2` with `>= 2` distinct architectural, algorithmic, or UX solutions where real code ergonomics or runtime behavior matters more than prose speculation.
  - High-leverage core kernel modules, parsers, schedulers, or complex UI interactions where a cleaner base design saves weeks of maintenance.
- **Skip Arena When:**
  - `risk_tier == 1` CRUD, copy edits, or obvious single-path implementations (go straight to `code-tdd`).
  - Only benchmarking deterministic metrics on an already-written solution (use `run-eval-suite`).

## 2. Blind Judge Scoring Rubric (Deterministic Pass Gate + 4 Craft Axes)

Every arm MUST pass the **Hard Functional Gate** (`0` failing required tests, `0` `G-ANTI-SWALLOWED-BUG` / security / prohibited-port violations) before craft scoring:

| Axis | Weight | What the Blind Judge Evaluates |
| :--- | :---: | :--- |
| **1. Correctness & Edge Cases** | 35% | Handles `0 / 1 / 100+` boundaries, failure paths, concurrency, and real-origin constraints without mocks |
| **2. Maintainability & Cohesion** | 30% | Clear ownership boundaries, idiomatic structure, minimal indirection, easy for next engineer to modify |
| **3. Performance & Resource Hygiene** | 20% | Bounded timeouts, memory/I/O discipline, zero N+1 or lock contention traps |
| **4. Spec & Seam Parity** | 15% | Zero drift from `DATA_AND_API.md`, `DESIGN.md`, and CLI/MCP contracts |

## 3. Surgical Graft Rules (Keep Base Clean)
1. **One Base Only:** Pick the arm with the highest combined *Correctness + Maintainability* as the sole structural foundation.
2. **Bounded Grafts:** Port at most `1–2` self-contained improvements from non-winning arms (e.g., a better error message, a tighter parser guard, or a cleaner test fixture) — document each graft in `.iwish/state/scratch/arena-verdict.md` (`Source Arm -> What Grafted -> Why Better`).
3. **Post-Graft Re-Verification:** Re-run `iwish test`, `iwish verify static --changed`, and `iwish gate` AFTER grafting (never assume a graft preserves green tests!).
4. **Zero Orphan Worktrees:** Release and prune every non-selected candidate worktree after landing the final grafted base.
