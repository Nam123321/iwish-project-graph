---
name: interrogate
version: "2.9.0"
category: verification
aliases: []
description: "Executes empirical falsification probes against candidate findings into verified evidence reports. Use when proving defects with failing repro commands. For diff coverage use code-review; for councils use party-mode."
do_not_use_when:
  - "Reviewing 100% of changed files line by line against Dual-Truth specs (use code-review)"
  - "Convening an open-ended multi-lens design or architecture debate without code to execute (use party-mode)"
provides_contracts:
  - file:.iwish/state/scratch/interrogate-report.json
outputs:
  - .iwish/state/scratch/interrogate-report.json
references:
  - references/empirical-falsification-m4-rubric.md
---

# Empirical Adversarial Falsification (`interrogate` / `M4`)

## 1. Primary Goal & Selective Proof Discipline
Act as the **empirical proof court (`M4 AdversarialFalsifier`)**: take candidate `HIGH`/`CRITICAL` or contested (`Contradictions`) findings from `code-review` and `party-mode` (or a standalone target invoked via `/interrogate`) and actively try to break the implementation with **real executable repro commands or targeted tests** — keeping ONLY defects proven by a real failing execution (`exit != 0`) and demoting/dismissing `100%` of unproven prose conjectures!
- **Selective Scope (Zero Redundant Repo Rescans):** Inside `audit-360` Wave 2, do NOT rescan the entire repository; focus strictly on unproven `HIGH`/`CRITICAL` candidates and cross-model disagreements so verification stays fast and surgical.
- **Read-Only Discipline on Product Code:** Run repro probes in temporary/scratch sandboxes (`.iwish/state/scratch/repro_*` or `tempfile`) and clean up transient probes afterward (`0` mutations to `src/**`).

## 2. Empirical Falsification Protocol (`M4`)
1. **Load Candidate Claims & Stack Profile:** Read candidate findings (plus `.iwish/adversarial-profile.yaml` for stack-specific runtime traps & Micro Edge-Case Classes `P1..P8`: RLS bypass, race conditions, UTF-8/HTML5 parser differentials `ADP-13`, config/seed deadlocks `ADP-10`, silent error swallows `ADP-14`).
2. **Design & Execute Minimal Repro Probe Per Claim:**
   - Construct the smallest realistic input, boundary call, concurrent sequence, or CLI invocation that exercises the alleged defect against the real code (never mocking the buggy unit!).
   - Execute using the project's real runtime (`python3`, `pytest`, `vitest`/`node`, `cargo test`, `go test`, `iwish`) with explicit timeouts and `shell=False` safety.
   - **Opt-In AppSec Proof Assist (`/bughunter`):** When `iwish-bughunter` is user-installed and a contested claim involves security/auth/XSS/SSRF behavior, optionally invoke `/bughunter` (`bh_verify_finding` safe replay + `bh_closure_audit`) as corroborating evidence (`0ms` skip cleanly when uninstalled; active staging probes remain SOW HITL-gated).
3. **Classify Every Claim Fail-Closed:**
   - **`PROVEN_ACT_ON`:** Repro command exited non-zero (or proved forbidden data leak / wrong state / panic) with verbatim command + exit code + truncated stdout/stderr.
   - **`DISPROVEN_DISMISSED`:** Real execution proved the guard/invariant holds against the adversarial input -> record concrete counter-evidence so reviewers stop churning.
   - **`UNABLE_TO_RUN_ENV`:** External dependency genuinely unavailable in sandbox -> mark honestly under `degraded_inputs` (never fabricate a `PROVEN` result!).
4. **Emit Machine-Readable Verdict:** Write `.iwish/state/scratch/interrogate-report.json` matching `iwish review schema --summary` ready for direct ingestion by `iwish review adjudicate --inputs ... --write-report` (which auto-renders both `audit-360-report.json` and `audit-360-verdict.md`).

## 3. Point-of-Need References
- [Empirical Falsification (`M4`), Repro Sandbox Rules & JSON Output Schema](references/empirical-falsification-m4-rubric.md)
