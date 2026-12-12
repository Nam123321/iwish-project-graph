---
name: audit-codebase-drift
version: "2.9.0"
category: verification
aliases:
  - codebase-drift-auditor
  - deep-audit
triggers:
  - /deep-audit
  - codebase drift audit
  - static symbol verification
  - verify static symbols and swallowed exceptions
use_when:
  - "Auditing Python, Skill Markdown, or TypeScript/Node codebases before committing, merging, or sealing acceptance (`iwish_verify_static_check` / `iwish verify static --json`)"
  - "Diagnosing cross-module symbol mismatches, invalid kwargs, broken skills/*/scripts/*.py references, silent except Exception: pass bug swallowing, phantom @patch targets, TypeScript stack drift, and Axis-2 Spec<->Code contract collisions"
do_not_use_when:
  - Hunting Macro-to-Micro unknown unknowns, blind spots, or managing `.iwish/state/unknowns-ledger.yaml` (use `unknowns`)
  - Running headless multi-browser E2E UI acceptance or Playwright visual checks (use `simulate-user`)
  - Discovering architecture or product contracts in external GitHub repositories (use `absorb-repo` or `deep-research`)
  - Executing iterative multi-step code mutation/TDD loops (use `optimize-loop`)
  - Orchestrating full 7-pillar repository-wide security, UX shell, formal drift, and adversarial council audits (use `audit-360`)
reads_hubs:
  - iwish.config.yaml
  - specs/ARCHITECTURE.md
  - specs/DATA_AND_API.md
  - specs/QUALITY_AND_RELEASE.md
mutates_hubs: []
required_anchors:
  - '[@pattern:PLANE-B-STATIC-VERIFICATION]'
provides_contracts:
  - file:.iwish/state/static-verification-report.json
  - anchor:[@pattern:PLANE-B-STATIC-VERIFICATION]
consumes_contracts: []
owned_sections: []
default_tools:
  - "Dual-Surface Plane B tools: `iwish_verify_static_check`, `iwish_verify` (`iwish_verify_gates_run`), `iwish_sync_ssot(from_code=True, dry_run=True)` (Interactive MCP) or `iwish verify static --json` / `--changed --json`, `iwish sync --from-code --dry-run`, `iwish plan verify`, `iwish consult` (Headless CLI)"
  - Native workspace search and AST inspection tools
outputs:
  - .iwish/state/static-verification-report.json
description: "Executes multi-stack codebase drift analysis, AST rule checks, and Spec-to-Code alignment audits. Use when verifying Axis-2 code alignment. For unknown unknowns use unknowns; for evals use run-eval-suite."
---

# `audit-codebase-drift` (`/deep-audit`)

## 1. Mission, Leaf Scope & Standalone-First Parity
`audit-codebase-drift` is a clean, single-purpose **atomic verification leaf** (aligned with `plan-proven-safe.yaml`) that executes deterministic checks across **Group A (Universal Static Safety)**, **Group B (Target Stack Rule Packs)**, **Group C (Axis-2 Spec-to-Code Semantic Drift & DDR Contract Collision)**, and **FMEA `unknowns-ledger.yaml` Open-Risk Audit**, emitting a single consolidated audit report at `.iwish/state/static-verification-report.json` without mutating Hub #7 mid-audit.

- **Standalone-First Parity:** Every parameter (`--changed`, `--files`, `--target`, `--story`, `--epic`) is optional. Invoking `/deep-audit` standalone inspects the current workspace directly with zero dependence on an active flow session. When optional upstream artifacts (`specs/ARCHITECTURE.md`, `unknowns-ledger.yaml`, `impl-plan.md`, or `.iwish/audit-rules/`) are absent, continue execution cleanly and declare missing baselines under `degraded_inputs: [...]` (e.g., `["missing_unknowns_ledger"]`) rather than fabricating context.
- **Mainflow `Phase 2B.1` Modes (`--story <id>` Wave-0 Sieve & `--epic <id>` Horizontal Drift):**
  - **`--story <id>` (`build-story` Node 3 / Stage 3.5 Wave-0 Sieve):** Executes deterministic zero-LLM-token symbol/path/anti-swallow/acyclic verification, Spec SHA-256 tamper & test-ratchet checks, and `AC <-> Diff` compliance on the Story's touched files prior to Plan-Blind adversarial review.
  - **`--epic <id>` (`build-epic` Node 2 `Mode A` Horizontal Drift Audit):** Audits post-merge cross-story contract seams, DDR `OWNS/MUTATES/READS` consistency, and Axis-2 `Spec <-> Code` parity across all merged Sprint stories before Epic Retrospective and PR closeout.
- **Scope-Aware Bypass (`GUARD-PLANE-01`):** Pure prose/media edits outside `src/`, `skills/`, `templates/`, `scripts/`, and `tests/` bypass in under 5ms cleanly.

## 2. Deterministic Audit Pillars (Dual-Surface PA4+: `iwish-mcp` Primary -> CLI Fallback)

### Group A: Universal Static Safety & Multi-Stack Plane B Auditors (`iwish_verify_static_check`)
Invoke Plane B `iwish_verify_static_check` in interactive sessions, or run the portable CLI fallback (`iwish verify static --json` or `iwish verify static --changed --json`) before claiming code, script, or skill health.
- Always inspect `tools.tsc` and `ast_grep_status` from JSON output; surface any `TOOL_MISSING` telemetry honestly rather than assuming clean coverage.
- **1-Hop Import Closure & Multi-Stack Static Engines (`Phase 2B.2`):** Automatically expands `--changed` / `--files` targets by 1 import hop (`_expand_1hop_import_closure`) across Python, TS/TSX, JS/JSX/MJS, SQL migrations, and CI YAML, running `AntiBackdoorAndSemanticStubAuditor` (`SEC-ENV-BACKDOOR-01`, `SEC-TENANT-DEFAULT-02`, `SEMANTIC-STUB-FAKE-03`, `SWALLOW-CRYPTO-CATCH-04`), `CompositionRootAndReachabilityAuditor` (`REACH-UNMOUNTED-PAGE-01`, `REACH-DEAD-ROUTER-02`, `SSOT-ZERO-CLONE-03` — explicitly quantifying mounted vs. unmounted route trees and auth-wrapper coverage in brownfield baselines so downstream specs never mistake orphan files for live endpoints), `BoundaryMockHygieneAuditor` (`MOCK-NEIGHBOR-BOUNDARY-01`, `TEST-TAUTOLOGY-02`), `MultiTenantRlsAndSchemaParityAuditor` (`RLS-MISSING-FORCE-01`, `PRISMA-TENANT-BYPASS-02`, `FETCH-MISSING-TIMEOUT-SSRF-03`), and `CiAndToolchainZeroFakeGreenAuditor` (`CI-FAKE-GREEN-01`, `TSCONFIG-EXCLUDED-SRC-02`).
- **Sealed Fixture Isolation:** Negative regression samples in `tests/fixtures/negative_regressions_238b/` are excluded from default and `--changed` scans and verified only when passed via `explicit_files`.
- Deep detector definitions (`ToolchainAdapter`, `CrossModuleSymbolAuditor`, `ScriptPathIntegrityAuditor`, `AntiSwallowedBugAuditor` baseline-ratchet, `MockBoundaryAuditor`, `VocabularyAndAcyclicAuditor`, plus the 5 multi-stack auditors) and declared reflection boundaries are documented in [Stack Rule Packs, Group A/B/C Drift & FMEA Open-Risk Rubric](references/stack-rule-packs-and-audit-rubric.md).

### Group B: Target Stack Rule Pack (TypeScript / Node / Prisma / UI-MSW — 8 Pillars)
When auditing a TypeScript/Node project with `.iwish/audit-rules/ts-node-prisma/` (installed from `templates/runtime/audit-rules/ts-node-prisma/`), run `npx ts-node --esm .iwish/audit-rules/ts-node-prisma/audit-all.ts` across `.ts`, `.tsx`, `.js`, `.jsx`, and `.mjs` files to verify all 8 pillars: Fastify/HTTP schema contracts, production `as any` / `@ts-ignore` bans, monorepo relative-import containment, Prisma/Redis singletons, non-tautological test integrity, UI-MSW Fishery/Faker/any drift, **FE-BE API route parity (`audit-fe-be-contract.ts`)**, and **OpenAPI/Zod schema compatibility (`audit-openapi-compat.ts`)** alongside `ast-grep` rules (`ts-anti-swallow-and-any.yml`, `ts-app-security.yml`, `ci-zero-fake-green.yml`).

### Group C: Axis-2 Spec-to-Code Drift, 4-Layer Floorplan & DDR Contract Collision (`detect-drift` Parity)
Reconcile live codebase schemas, routes, and plans against SSOT specs:
1. Check `Spec <-> Code` alignment via `iwish_sync_ssot(from_code=True, dry_run=True)` (Interactive MCP) or `iwish sync --from-code --dry-run` (Headless CLI) to detect un-synced Prisma/SQL models, API endpoints, or entity mutations.
2. Run `iwish nav --floorplan alerts` to surface full-stack `UI -> API -> Service -> DB` alerts (`DB_UNIMPLEMENTED_ENTITY`, `DB_UNDECLARED_SHADOW_TABLE`, `DB_ORPHAN_DEAD_TABLE`, `DB_COLUMN_OR_TYPE_DRIFT`, `DB_MISSING_TENANT_OR_RLS`, `SPLIT_BRAIN_DUPLICATE`, `STUB_OR_HOLLOW_HANDLER`, `UNDOCUMENTED_SHADOW_API`, `BROKEN_UI_API_CALL`) alongside an explicit **`what_was_checked` loud-gap inventory** (never letting `0` findings mask an unscanned schema or directory).
3. Filter candidate secret findings through `is_likely_false_positive_secret_token` (ULID 26-char Crockford Base32, Shannon entropy `< 3.3`, and public publishable key allowlist `pk_test_` / `sb_publishable_`) before escalating, and verify DDR ownership collisions (`OWNS / MUTATES / READS`) via `iwish plan verify`.

### FMEA `unknowns-ledger.yaml` Open-Risk Audit & Root-Cause Remediation Floor
1. **FMEA Open-Risk Audit:** Inspect `.iwish/state/unknowns-ledger.yaml` (or the active `unknowns-ledger.yaml` path resolved from `iwish.config.yaml`; if absent, record `degraded_inputs: ["missing_unknowns_ledger"]`). Flag any open `critical` items, high-RPN (`Severity * Occurrence * Detection`) failure modes, low-confidence (`< 0.50`) unresolved risks, or ungrounded risks lacking physical file/line citations, and include them in `.iwish/state/static-verification-report.json`.
2. **Root-Cause Remediation Floor (`>= 1` Regression Test):** For every reported finding (`symbol_safety`, `script_path`, `anti_swallow`, `mock_boundary`, `vocabulary_lint`, `acyclic_layer`, `spec_code_drift`, or open FMEA risk), read the actual callee definition or SSOT contract before editing callers, repair the root mismatch cleanly with `>= 1` regression test, and re-run `iwish_verify_static_check` + `iwish_verify` until `new_findings` and `anti_swallow_new` are `0`.
3. **Anti-Cheat Invariant:** Never suppress findings by wrapping internal calls in `except Exception: pass`, fabricating `.iwish/state/audit-baseline.json` entries, using `NODE_ENV` / `'tenant-default'` backdoors, or injecting unticketed `@iwish-disable-audit` comments (every `@iwish-disable-audit` MUST carry `-- reason: <why> -- ticket: <ID>`).

## 3. `Unified Inline Ask` for Root-Cause Remediation Risk
Whenever an audit uncovers a high-risk or ambiguous remediation path—such as breaking public API/Prisma signatures across callers, cross-module `OWNS/MUTATES` DDR collisions, unresolved `critical` / low-confidence (`< 0.50`) FMEA risks in `unknowns-ledger.yaml`, or `TOOL_MISSING` analyzer blind spots—consult the user via **`Unified Inline Ask`** (`ask_question` / `iwish consult`):
- Place **`(Recommended)`** first (root-cause contract/caller alignment + regression test), followed by safe bounded alternatives (e.g., isolate behind adapter / log open risk to `unknowns-ledger.yaml` without faking baseline), BOTH verbatim pause choices (**`"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt"`** and **`"Pause so I can read the detailed file first"`**) pointing to `.iwish/state/static-verification-report.json`, and native free-text **`Manual Input`**.

## 4. References (Progressive Disclosure)
- [Stack Rule Packs, Group A/B/C Drift & FMEA Open-Risk Rubric](references/stack-rule-packs-and-audit-rubric.md)
