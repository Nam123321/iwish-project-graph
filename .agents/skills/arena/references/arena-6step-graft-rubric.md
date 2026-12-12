# 6-Step Arena Framing, Blind Rubric & Surgical Graft Discipline (`arena`)

## 1. When to Enter the Arena (And When NOT To)
- **Enter Arena When:**
  - `risk_tier >= 2` with `>= 2` distinct architectural, algorithmic, or UX solutions where real code ergonomics or runtime behavior matters more than prose speculation.
  - High-leverage core kernel modules, parsers, schedulers, or complex UI interactions where a cleaner base design saves weeks of maintenance.
- **Skip Arena When:**
  - `risk_tier == 1` CRUD, copy edits, or obvious single-path implementations (go straight to `code-tdd`).
  - Only benchmarking deterministic metrics on an already-written solution (use `run-eval-suite`).

## 2. Blind Judge 6-Criterion Objective Rubric (`C1–C6`, Minimum Floor)

Every arm MUST pass the **Hard Functional Gate** (`0` failing required tests, `0` `G-ANTI-SWALLOWED-BUG` / security / prohibited-port violations) before final ranking:

| ID & Axis | Weight | Applies To | What the Blind Judge Evaluates (Objective Proof) |
| :--- | :---: | :---: | :--- |
| **C1. Contract & Build Correctness** *(Hard Gate)* | 25% | All | Typecheck (`tsc --noEmit`, 0 errors), build pass (`vite build`), unit/contract test pass rate, runtime Zod/API contract parity. |
| **C2. Security, Multi-Tenancy & Edge-Case Survival** *(Hard Gate)* | 20% | All | RLS `$transaction` isolation, OCC `409` concurrency preserving edited state, PBAC/RBAC `403` & fail-closed `503`, synchronous boundary resilience. |
| **C3. Design-System & Visual Fidelity** | 15% | UI / Fullstack (`N/A` otherwise) | `0` hardcoded hex colors, `100%` semantic CSS tokens from project palette (`iwish qa verify-theme-i18n`), Dark/Light & full discovered locale parity, responsive layout & registered component alignment. |
| **C4. Static Hygiene & Maintainability** | 15% | All | `iwish verify static` (`0` new findings, `0` swallowed exceptions, `0` unsafe casts), `iwish qa verify-schema` (`0` multi-schema drift), cohesive minimal diff, low complexity & zero duplicate logic. |
| **C5. Live Browser / Runtime E2E Verification** | 15% | UI / Fullstack (`N/A` otherwise) | Live Playwright E2E flows (`0` console/page errors, `iwish qa run --story <ID> --base-url <URL>` HAR & `.webm` proofs, interactive `data-testid` user journeys & error-recovery states against live dual FE+BE servers). `FE_MOCKED_PREVIEW` (`page.route()` API mocks) caps `C5` cleanly at `<= 40.0` and console errors deduct points so mocked runs never score `100.0`. Security/PBAC/ZDR blocker findings trigger `security_override_triggered` fail-closed. |
| **C6. Engineering Efficiency** | 10% | All | Uncached input tokens, real KV cache hit %, wall-clock duration (`s`), and cost (`\$`) per passing AC (never overrides a Hard Gate failure). |

- **Automatic `N/A` Weight Renormalization:** On backend, library, or CLI-only scopes where `C3` and/or `C5` are marked `N/A`, active axis weights renormalize proportionally to `100%` (e.g. `25 + 20 + 15 + 10 = 70` -> normalized to `100%`) so non-UI arms suffer zero artificial penalty.

## 3. Surgical Graft Rules (Keep Base Clean)
1. **One Base Only:** Pick the arm with the highest combined *Correctness + Maintainability* as the sole structural foundation.
2. **Bounded Grafts:** Port at most `1–2` self-contained improvements from non-winning arms (e.g., a better error message, a tighter parser guard, or a cleaner test fixture) — document each graft in `.iwish/state/scratch/arena-verdict.md` (`Source Arm -> What Grafted -> Why Better`).
3. **Post-Graft Re-Verification:** Re-run `iwish test`, `iwish verify static --changed`, and `iwish gate` AFTER grafting (never assume a graft preserves green tests!).
4. **Zero Orphan Worktrees:** Release and prune every non-selected candidate worktree after landing the final grafted base.
