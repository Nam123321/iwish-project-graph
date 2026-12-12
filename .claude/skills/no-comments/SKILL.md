---
name: no-comments
version: "2.9.0"
category: verification
aliases: []
description: "Detects and resolves unticketed linter suppressions and workaround comments across codebase contracts into hygiene reports. Use when cleaning ADP-12 muzzles. For prose polish use unslop; for full audits use audit-360."
do_not_use_when:
  - "Polishing Markdown prose, PR descriptions, or specification writing (use unslop)"
  - "Running full 4-wave security, contract, and adversarial code audits (use audit-360)"
provides_contracts:
  - file:.iwish/state/scratch/no-comments-report.md
outputs:
  - .iwish/state/scratch/no-comments-report.md
references:
  - references/comment-hygiene-and-muzzle-rules.md
---

# Suppression Muzzle & Workaround Comment Hygiene (`no-comments`)

## 1. Primary Goal & Deterministic Sensor Trigger
Hunt and eliminate unticketed linter/type suppressions (`ADP-12`) and workaround comments (`HACK:`, `DO NOT REMOVE`, `TEMP WORKAROUND`) by converting implicit comment-level promises into **enforced types, tests, or lint rules** — while preserving canonical I-Wish SSOT anchors.
- **Deterministic Sensor Trigger (Zero Miss, `0ms` Skip When Clean):** Triggered automatically inside `audit-360` Wave 1 whenever Wave 0 Plane B (`iwish review preview --summary` or `iwish verify static --changed --summary`) emits `NO_COMMENTS_REQUIRED` (`suppression_hits + hack_comment_hits > 0`), or manually via `/no-comments`.

## 2. Multi-Language Muzzle & Workaround Resolution Protocol
1. **Run Plane B Sensor First:** Run `iwish review preview --summary` (or `iwish verify static --changed --summary`) to inspect all `SUPPRESSION-MUZZLE-01` and `COMMENT-HACK-02` hits across TypeScript/JS (`@ts-ignore`, `@ts-expect-error`, `eslint-disable`), Python (`# noqa`, `# type: ignore`), Rust (`#[allow(dead_code|warnings|unused|clippy::...)]`), and Go (`//nolint`).
2. **Never Blindly Delete Comments Without Fixing the Root Cause:**
   - **Type/Lint Muzzle (`ADP-12`):** Fix the underlying type mismatch, unused binding, or lint rule violation first. If an external library bug truly requires a temporary suppression, attach an explicit ticketed justification (`-- reason: <why> -- ticket: <ID>` or `// @iwish-disable-audit -- reason: ... -- ticket: ...`).
   - **Workaround Comment (`HACK:` / `DO NOT REMOVE`):** Convert the fragile invariant into a failing-then-passing regression test, an explicit runtime assertion/type guard, or a well-named helper function.
   - **Narrating Noise:** Remove comments that merely restate obvious syntax (`// increment counter`), keeping concise **Why** comments (`// SAFETY: ...` on Rust `unsafe`, non-obvious protocol invariants, concurrency ordering constraints).
3. **Mandatory SSOT Anchor Whitelist (NEVER Strip):**
   - Always preserve `[@fr:*]`, `[@adr:*]`, `[@entity:*]`, `[@api:*]`, `[@pattern:*]`, `[@insight:*]`, `<!-- BEGIN AUTO-UPSERT:... -->`, `<!-- BEGIN IWISH-SECTION:... -->`, and `<!-- BEGIN IWISH-PLAN-BLIND-STRIP -->`.
4. **Verify & Record:** Re-run `iwish verify static --changed --summary` and log every converted muzzle/comment in `.iwish/state/scratch/no-comments-report.md`.

## 3. Point-of-Need References
- [Multi-Language Muzzle Rules, SSOT Whitelist & Conversion Patterns](references/comment-hygiene-and-muzzle-rules.md)
