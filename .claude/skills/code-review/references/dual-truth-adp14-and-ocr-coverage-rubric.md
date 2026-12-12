# Reference: Dual-Truth, `ADP-01..14`, OCR `100%` Coverage & Multi-Model Tournament (`code-review`)

## 1. Deterministic Plane B Workflow (Zero Corner-Cutting)
1. **Inventory & Sensors:** `iwish review preview --summary` produces `(path, status)` composite keys (preserving staged-delete `D` + untracked-recreate `??` at the same path), `rule_groups`, `one_line_stack_context`, 3-layer `.iwish/adversarial-profile.yaml` summary, and Wave-0 sensors (`NO_COMMENTS_REQUIRED`, `UNSLOP_REQUIRED`).
2. **Plan-Blind / Delta Pack:** `iwish review pack --mode r1 --summary` (Round 1 Plan-Blind) or `--mode pointer` (External Agent CLIs) or `--mode r2` (Round `>= 2` Delta + 1-Hop only, enforcing `<= 8000` sanitized char background cap AFTER `PLAN-BLIND-STRIP`).
3. **100% Accountability Gate:** Every `(path, status)` item MUST be recorded as `reviewed` or `skipped` (with concrete `skip_reason`) in `.iwish/state/scratch/code-review-report.json`, then verified via `iwish review coverage --report-file .iwish/state/scratch/code-review-report.json` (`coverage_rate == 100.0`).

## 2. Explicit 14-Pathology Priming (`ADP-01..14`) + 3-Layer Adversarial Profile
Always prime review reasoning with ALL 3 layers:
- **Layer 1 (`ADP-01..14`):** Hardlink/Port literals (`01`), Semantic Hardcode/Fixture Match (`02`), Env Auth Backdoor (`03`), Clone Split-Brain (`04`), In-Memory RAM Shell (`05`), Dead Wiring/Unmounted Surface (`06`), Multi-Tenant RLS/IDOR (`07`), Race/Lock Leak (`08`), Tautological Self-Comparison/Pseudo-Compute (`09`), Config/Seed Deadlock & HTTP Semantics Inversion (`10`), Cross-Seam DTO/Arity Drift & Neighbor-Mock Illusion (`11`), Linter/Type Suppression Muzzle & CI Fake-Green (`12`), Parser Differential (`13`), Missing Audit Trail & Swallowed Errors (`14`).
- **Layer 2 (`stack_overlays`):** Auto-derived from `.iwish/stack-profile.yaml` (Python, TS/Next/Fastify/Prisma, Rust/Tokio, Go).
- **Layer 3 (`project_custom_rules`):** Preserved domain/architecture traps added via `iwish stack add-adversarial-rule`.

## 3. Multi-Model Tournament Adjudication (`--tournament` / `--hybrid`)
Dispatch `>= 2` independent model families (or Native + External CLI) on identical Plan-Blind R1 inputs, then run:
`iwish review adjudicate --inputs arm1.json arm2.json --write-report --summary`
Outputs `consensus`, `complementary`, `contradictions`, and fail-closed `VerdictOverrideGate` (`ACT_ON > 0` forces `REJECTED`).

## 5. Upstream Delta Notes (`alibaba/open-code-review` `7daf39cb42e3`, `2026-11-30`)
- **Secret-Path Filter Gate (`#1787`):** Exclude `.env*`, credential keyfiles, and secret fixtures from diff packing by default (`skip_reason: secret_path_excluded`) so sensitive tokens never enter review prompts.
- **LLM Prompt-Cache Session Affinity (`#1944`) & C/C++ Allowlist (`#2081`):** Preserve deterministic file/rule prefix ordering across multi-round reviews to maximize prompt-cache hits, and verify language-specific static allowlists (including C/C++ benchmarks) before flagging false positives.
