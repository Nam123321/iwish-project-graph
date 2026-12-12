# Reference: 7-Pillar 360° Audit Rubric (`P1..P7`), Static Rule IDs & Evidence Schema (`audit-360`)

## 1. Seven-Pillar Audit Matrix (`P1..P7`)

| Pillar | Scope & Focus | Deterministic Plane B Engines & Rule Packs | Blocking Failure Criteria |
| :--- | :--- | :--- | :--- |
| **P1: Clean Code & Boundary Mock Hygiene** | Python/TS symbol safety, silent bug swallowing, God-files, Tarjan SCC, test integrity | `CrossModuleSymbolAuditor`, `AntiSwallowedBugAuditor`, `BoundaryMockHygieneAuditor` (`MOCK-NEIGHBOR-BOUNDARY-01`, `TEST-TAUTOLOGY-02`), `audit-type-safety.ts`, `audit-test-integrity.ts` | Any net-new `SYM-*`, `SWALLOW-*`, `as any`, `expect(true)`, `.skip`/`.only`, or neighbor mock in integration tests |
| **P2: Horizontal Contracts & Reachability** | Composition root wiring, unmounted pages, dead routers, zero-clone SSOT | `CompositionRootAndReachabilityAuditor` (`REACH-UNMOUNTED-PAGE-01`, `REACH-DEAD-ROUTER-02`, `SSOT-ZERO-CLONE-03`), `audit-monorepo-boundaries.ts`, optional `knip`/`fallow`/`jscpd` | Orphaned `src/app/**/page.tsx` under SPA colocation, 0-caller exported routers, parallel `v1`/`v2` or `*-legacy` clones |
| **P3: 5-Layer Tracer Bullet (`FE -> DB`)** | End-to-end persistence, FE-BE route parity, button-to-BE truthfulness, real worker/cache wiring | `REACH-DEAD-ROUTER-02` (`new Map()`/`new Set()` fallback shells), `FE-HARDCODED-JSON-MOCK-01`, `FE-DUMMY-BUTTON-NO-BE-02`, `FE-STATIC-DEFAULT-COLLISION-05`, `audit-fe-be-contract.ts`, `audit-resource-singletons.ts` | In-memory fallback stores for distributed state, FE calling unregistered `/api/*` routes, UI action buttons setting hardcoded `JSON.stringify({...})` or no-op handlers without calling real BE/SDK, hardcoded create slugs colliding (`409`) on 2nd create, stray `new PrismaClient()`/`Redis()` |
| **P4: DDD, Multi-Tenant RLS & Schema Parity** | `ENABLE + FORCE RLS`, Prisma tenant isolation, DDR `OWNS/MUTATES/READS`, OpenAPI/Zod | `MultiTenantRlsAndSchemaParityAuditor` (`RLS-MISSING-FORCE-01`, `PRISMA-TENANT-BYPASS-02`), `audit-api-contracts.ts`, `audit-openapi-compat.ts` | SQL migration enabling RLS without `FORCE ROW LEVEL SECURITY`, `$queryRawUnsafe`, Prisma queries missing `tenantId`, `z.any()` |
| **P5: Host Shell, UX Truthfulness & Hardlink Integrity** | Multi-portal shell integrity (`R-HIC-01..05`), design tokens, honest visuals, hardlink/hardcode bans | `design-portal-workbench` checks, `audit-ui-msw-drift.ts`, `FE-FAKE-SVG-VISUAL-MOCK-03`, `FE-DUPLICATE-PRIMARY-CTA-04`, `HARDLINK-HARDCODE-06` | Bare route escaping Host Shell, raw `@faker-js/faker` imports in UI, unguarded client `Buffer.from()` (`SWALLOW-CRYPTO-CATCH-04`), generic inline `<svg>` wireframes masquerading as real external apps/previews, `>= 2` competing primary CTAs inside one dialog/modal, hardcoded asset/project IDs or static arrays masquerading as live DB/catalog data, missing `O_NOFOLLOW`/hardlink (`st_nlink > 1`) guards |
| **P6: AppSec Backdoors, SSRF & CI Zero-Fake-Green** | Env auth backdoors, `'tenant-default'`, semantic stubs, SSRF timeouts, CI pipelines | `AntiBackdoorAndSemanticStubAuditor` (`SEC-ENV-BACKDOOR-01`, `SEC-TENANT-DEFAULT-02`, `SEMANTIC-STUB-FAKE-03`, `SWALLOW-CRYPTO-CATCH-04`), `FETCH-MISSING-TIMEOUT-SSRF-03`, `CiAndToolchainZeroFakeGreenAuditor` (`CI-FAKE-GREEN-01`, `TSCONFIG-EXCLUDED-SRC-02`), `ts-app-security.yml`, `ci-zero-fake-green.yml` | Any `NODE_ENV !== 'production'` auth branch, `'tenant-default'`, `sha256` embeddings, `"password_protected"` PDF check, dynamic `fetch()` without `AbortSignal.timeout`/SSRF guard, CI `\|\| true`/`continue-on-error: true`/`pull_request_target` head checkout, or `tsconfig` excluding `src/services` |
| **P7: Risk-Tier 3 Formal Verification Drift** | TLA+ / statechart model-check commit parity on critical financial/concurrency flows | `formal-verify` (`verified_commit_sha` drift check) | Code changes touching Risk-Tier 3 modules without matching `verified_commit_sha` |

---

## 2. 1-Hop Import Closure & Negative Fixture Isolation
1. **1-Hop Import Closure (`_expand_1hop_import_closure`):** When running with `--ci-diff`, `--story`, or `--files`, Plane B automatically parses ES/CommonJS (`import`, `export ... from`, `require(...)`) and Python (`import`, `from ... import`) dependencies of touched files by 1 hop so shared cache/auth/helper modules imported by modified endpoints cannot evade verification.
2. **Negative Fixture Isolation:** Intentional bad regression samples under `tests/fixtures/negative_regressions_238b/` are excluded from default repo scans and `--changed` scans, and audited ONLY when explicitly passed via `explicit_files` in verification tests.
3. **Ticketed Bypass Contract:** `@iwish-disable-audit` suppression comments in TypeScript/JavaScript are rejected unless formatted as `// @iwish-disable-audit -- reason: <justification> -- ticket: <ISSUE-ID>`.

---

## 3. Consolidated Output Artifacts (`.iwish/state/audit-360-report.json` & Receipt)
- **Report Path:** `.iwish/state/audit-360-report.json`
- **Receipt Path:** `.iwish/receipts/latest.audit-360.receipt.json` (or `.iwish/receipts/<scope>.audit-360.receipt.json`)
- **Required Fields:**
  - `schema_version`, `scope_mode` (`story | epic | ci_diff | all`), `verdict` (`PASS | FAIL`)
  - `pillar_summary` (`P1..P7` counts and status)
  - `tool_telemetry` (`ast_grep`, `tsc`, `mypy`, `ruff`, plus optional `knip`, `trivy`, `gitleaks`, `actionlint` — explicit `TOOL_MISSING` when absent)
  - `degraded_inputs`: list of absent optional inputs or missing external analyzers
  - `findings`: normalized `{rule_id, pillar, severity, file, line, message, remediation}`
  - `ssot_sync_dry_run`: preview output from `iwish sync --from-code --dry-run`
