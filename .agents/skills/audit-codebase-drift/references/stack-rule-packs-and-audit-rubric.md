# Reference: Plane B Static Verification, Stack Rule Packs, Group C Spec-to-Code Drift & FMEA Open-Risk Rubric (`audit-codebase-drift`)

## 1. Group A — Universal Static Safety Detectors (`src/iwish/core/symbol_verifier.py`)

Executed deterministically via `iwish_verify_static_check` / `iwish_verify` (Interactive MCP) or `iwish verify static --json` (Headless CLI), writing `.iwish/state/static-verification-report.json`:

1. **`ToolchainAdapter`:**
   - Probes `ast-grep` (uses exact binary `ast-grep`, never deprecated `sg`), `mypy`, `ruff`, and `tsc`.
   - Reports explicit `TOOL_MISSING` telemetry rather than silently claiming clean status when optional analyzers are unavailable.
2. **`CrossModuleSymbolAuditor` (Pure Python stdlib `ast`):**
   - Indexes project modules, classes, inheritance hierarchies, `Enum` members, instance attributes, constructors, and function/method signatures.
   - Detects:
     - `SYM-IMPORT-MODULE-MISSING` / `SYM-IMPORT-SYMBOL-MISSING`: nonexistent internal modules or imports.
     - `SYM-ENUM-MEMBER-MISSING` / `SYM-CLASS-ATTR-MISSING`: invalid `Enum.MEMBER` or `ClassName.ATTR` references.
     - `SYM-METHOD-MISSING`: calls to undefined methods on statically typed instances or classes.
     - `SYM-UNBOUND-METHOD-CALL`: instance methods invoked directly on a class object without binding `self`.
     - `SYM-INVALID-KWARG` / `SYM-TOO-MANY-ARGS` / `SYM-MISSING-REQUIRED-ARG`: signature mismatches on direct calls and `executor.submit(...)` wrappers.
   - **Declared Scope Boundaries:** Explicitly counts and reports dynamic reflection calls (`getattr`, `hasattr`, `setattr`) in `declared_scope.dynamic_reflection_calls` rather than fabricating 100% reflection completeness.
3. **`ScriptPathIntegrityAuditor`:**
   - Scans `skills/**/SKILL.md`, `skills/**/references/*.md`, `skills/**/routing-profile.yaml`, `templates/**/*.md`, and `.py` files.
   - Verifies that every referenced `skills/<id>/scripts/*.py` exists, every `python3 -m iwish.*` has an executable `__main__` entrypoint, and every `iwish <subcmd>` matches `cli_schema.py`.
4. **`AntiSwallowedBugAuditor` (Baseline-Ratchet Mode):**
   - Inspects exception handlers catching broad exceptions (`Exception`, `BaseException`, bare `except:`) or bug-masking runtime types (`AttributeError`, `TypeError`, `NameError`, `KeyError`) with silent/trivial fallback bodies (`pass`, `continue`, empty/None returns) wrapping internal calls.
   - Compares deterministic fingerprints against out-of-band `.iwish/state/audit-baseline.json` (zero in-file `# pragma` noise).
   - Gate requires `0` net-new swallowed-bug violations while allowing monotonic debt paydown via `--strict` per clean module.
5. **`MockBoundaryAuditor` & `VocabularyAndAcyclicAuditor`:**
   - Validates `@patch("...")`, `mock.patch(...)`, `patch.object(...)`, and `monkeypatch.setattr(...)` targets against the live symbol index.
   - Enforces canonical 4-tier vocabulary (`planner | builder | auditor | scout`) and `acyclic_module_layers` (`G-ACYCLIC`).
6. **`AntiBackdoorAndSemanticStubAuditor` (`2B.2-G2`):**
   - `SEC-ENV-BACKDOOR-01`: Bans `NODE_ENV !== 'production'`, `VITEST`, or `CI === 'true'` branches inside auth/session/guard/middleware code.
   - `SEC-TENANT-DEFAULT-02`: Bans `'tenant-default'` / `'default-tenant'` sentinel fallbacks causing cross-tenant IDOR.
   - `SEMANTIC-STUB-FAKE-03`: Bans `sha256`/`md5` vector embedding stubs, `"password_protected"` magic-string PDF checks, and `mock*()`/`setTimeout` fake workers in `src/`.
   - `SWALLOW-CRYPTO-CATCH-04`: Bans silent ciphertext/key fallbacks in `catch` blocks and unguarded Node `Buffer` usage in browser/client components.
7. **`CompositionRootAndReachabilityAuditor` (`2B.2-G2`):**
   - `REACH-UNMOUNTED-PAGE-01`: Flags unmounted `src/app/**/page.tsx` ghost pages when project colocation declares SPA (`vite` / `react-router`).
   - `REACH-DEAD-ROUTER-02`: Flags in-memory `new Map()`/`new Set()` distributed-state fallback shells and 0-caller exported routers.
   - `SSOT-ZERO-CLONE-03`: Flags parallel `*_v2.*` / `*-legacy` duplicate modules under `src/`/`apps/`/`packages/`.
8. **`BoundaryMockHygieneAuditor` (`2B.2-G2`):**
   - `MOCK-NEIGHBOR-BOUNDARY-01`: Blocks `vi.mock(...)`, `jest.mock(...)`, and Python `@patch(...)` mocking internal neighbor services inside integration tests (`tests/integration/**`, `*.integration.test.*`).
   - `TEST-TAUTOLOGY-02`: Blocks `expect(true).toBe(true)`, `assert True`, and `.skip`/`.only` bypasses in tests.
9. **`MultiTenantRlsAndSchemaParityAuditor` (`2B.2-G2`):**
   - `RLS-MISSING-FORCE-01`: Requires `FORCE ROW LEVEL SECURITY` whenever `ENABLE ROW LEVEL SECURITY` is declared in SQL migrations.
   - `PRISMA-TENANT-BYPASS-02`: Bans `$queryRawUnsafe`/`$executeRawUnsafe` and Prisma tenant-scoped operations missing `tenantId`.
   - `FETCH-MISSING-TIMEOUT-SSRF-03`: Requires `AbortSignal.timeout` (or `signal`) and SSRF metadata-IP (`169.254.169.254`) guards on dynamic `fetch()` calls.
10. **`CiAndToolchainZeroFakeGreenAuditor` & 1-Hop Closure (`2B.2-G2`):**
   - `CI-FAKE-GREEN-01`: Bans `\|\| true`, `continue-on-error: true` on verification steps, `pull_request_target` PR-head checkouts, and missing/broad `permissions:` in CI workflows.
   - `TSCONFIG-EXCLUDED-SRC-02`: Bans `tsconfig*.json` silently excluding `src/modules`, `src/services`, or `src/workers`.
   - **1-Hop Import Closure & Fixture Isolation:** `_expand_1hop_import_closure` pulls imported TS/JS/Py dependencies into `--changed`/`--files` scans; `tests/fixtures/negative_regressions_238b/` is skipped by default/`--changed` and scanned only via `explicit_files`.

---

## 2. Group B — Target-Specific Stack Rule Packs (`templates/runtime/audit-rules/` — 8 Pillars)

Target projects using TypeScript, Node.js, Fastify, React, or Prisma load Stack Rule Packs into `.iwish/audit-rules/<stack>/` (such as `templates/runtime/audit-rules/ts-node-prisma/`) plus `ast-grep` rules (`templates/runtime/ast-grep-rules/ts-anti-swallow-and-any.yml`, `ts-app-security.yml`, `ci-zero-fake-green.yml`):

| Pillar Script | Structural Invariant Audited | Failure Mode Caught |
| :--- | :--- | :--- |
| `audit-api-contracts.ts` | Fastify/HTTP route handler definitions & `api-routes.ts` parity | Routes declared without validation `schema` object or drifting from contract |
| `audit-type-safety.ts` | TypeScript type discipline | Production `as any`, `@ts-ignore`, and lint-disable type evasions |
| `audit-monorepo-boundaries.ts` | Package isolation boundaries | Relative imports escaping package `src/` root |
| `audit-resource-singletons.ts` | Database/Redis connection ownership | Stray `new PrismaClient()` or `new Redis()` outside singleton modules |
| `audit-test-integrity.ts` | Behavioral test quality | Empty `it`/`test` blocks or tautological `expect(true)` assertions |
| `audit-ui-msw-drift.ts` | Frontend domain data & mocking | Direct `@faker-js/faker` imports, domain `any`, or non-factory mock literals |
| `audit-fe-be-contract.ts` | Frontend API clients vs Backend Fastify/Express routes | FE `/api/*` calls targeting unregistered BE routes |
| `audit-openapi-compat.ts` | Zod/DTO schemas & OpenAPI specification parity | Permissive `z.any()`/`z.unknown()` schemas or undocumented routes |
| `audit-all.ts` + `utils.ts` | 8-pillar pack orchestrator (`.ts`, `.tsx`, `.js`, `.jsx`, `.mjs`) | Rejects unticketed `@iwish-disable-audit` (must have `-- reason: ... -- ticket: ...`) and propagates non-zero exit on any pillar failure |

---

## 3. Group C — Axis-2 Spec-to-Code Semantic Drift & Contract Collision (`detect-drift` Parity)
Beyond AST and stack rules, verify semantic alignment between live implementation and SSOT specifications (`plan-proven-safe.yaml` alignment):
1. **Schema & API Code-to-Spec Drift:** Run `iwish_sync_ssot(from_code=True, dry_run=True)` (Interactive MCP) or `iwish sync --from-code --dry-run` (Headless CLI) to compare implemented Prisma models, endpoints, and feature folders against `data-spec.md`, `specs/DATA_AND_API.md`, and `specs/index.yaml`.
2. **DDR Ownership & Implementation Plan Contracts:** Run `iwish_verify` (or `iwish plan verify`) to detect conflicting `OWNS / MUTATES / READS` entity claims across modules or drift between `impl-plan.md` and code structure.
3. **Reconciliation Recommendations:** Include concrete Spec<->Code reconciliation actions in the audit summary without silently overwriting Hub #7 mid-audit.

---

## 4. FMEA `unknowns-ledger.yaml` Open-Risk Audit & `Unified Inline Ask`
1. **FMEA Open-Risk Audit:**
   - Locate `.iwish/state/unknowns-ledger.yaml` (or the project's configured `unknowns-ledger.yaml` path via `iwish.config.yaml`; if absent, tag `degraded_inputs: ["missing_unknowns_ledger"]`).
   - Verify every open risk entry carries: `Risk ID`, `Description`, `Severity` (`1..10`) / `RPN` (`Severity * Occurrence * Detection`), and **physical Citations** (exact file path, line number, or architectural component anchor—reject ungrounded risks).
   - Flag unresolved `critical` / high-RPN items or low-confidence (`< 0.50`) items in `.iwish/state/static-verification-report.json`.
2. **Root-Cause Remediation Floor & Anti-Cheat Policy:**
   - Read the callee definition or SSOT contract and fix the root mismatch (`>= 1` regression test covering fixed boundary bugs).
   - Never mask internal bugs (`except Exception: pass`, `catch {}`) or forge `.iwish/state/audit-baseline.json` / `@iwish-disable-audit`.
3. **`Unified Inline Ask` Escalation Triggers:**
   - Breaking contract/signature fixes spanning `>= 3` callers or public API schemas, cross-module `OWNS/MUTATES` DDR collisions, unresolved `critical` FMEA risks (`confidence < 0.50`), or `TOOL_MISSING` analyzer gaps.
   - Always present `(Recommended)` root-cause repair first, safe non-destructive fallback, `"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt"` / `"Pause so I can read the detailed file first"`, and native `Manual Input`.
