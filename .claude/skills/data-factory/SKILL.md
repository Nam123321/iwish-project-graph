---
name: data-factory
version: "2.10.0"
category: implementation
aliases:
  - generate-data-factory
  - seed-factory
  - test-fixtures
description: "Generates deterministic polyglot test data factories, fixture graphs, and contract seed scripts into test artifacts. Use when stories add entities or mocks. For TDD execution use code-tdd."
use_when:
  - "A Story introduces or mutates stateful `[@entity:*]` models, requires multi-state MSW/API mocks, or needs reproducible synthetic eval/seed datasets (`needs_data_factory == true`)"
  - "Invoked manually via `/data-factory` to build or refresh deterministic test builders and seed scripts across TypeScript, Python, Go, or SQL stacks"
do_not_use_when:
  - "A Story is pure UI styling, documentation, static config, or stateless utility refactoring (`needs_data_factory == false` -> 0ms skip)"
  - "Running production database migrations or modifying live customer data"
provides_contracts:
  - file:tests/factories/index.ts
  - anchor:[@pattern:SEEDED-DATA-FACTORY]
outputs:
  - tests/factories/
  - scripts/seed/
consumes_contracts:
  - file:.iwish/stack-profile.yaml
  - file:specs/DATA_AND_API.md
default_tools:
  - "Dual-Surface Plane B tools: `iwish_discover`, `iwish_reference_slice`, `iwish_flow_step(action=\"plan_contracts\", sub_action=\"classify_scope\")`, `iwish_verify_static_check` (V10 MCP) or `iwish plan classify-scope`, `iwish verify static`, `iwish test` (Headless CLI)"
  - "Native codebase inspection (`rg`, `read_file`) and file authoring (`write_file`, `edit_file`)"
references:
  - references/polyglot-seeded-factory-rubric.md
---

# `data-factory` — Conditional Polyglot Seeded Test-Data & Fixture Graph Generator

## 1. Primary Goal & Conditional Zero-Overhead Rule
Generate deterministic, schema-validated synthetic data factories (`[@pattern:SEEDED-DATA-FACTORY]`) shared cleanly across Unit Tests, MSW/API Mocks, E2E Playwright fixtures, and local DB seeders—strictly when a Story actually needs stateful fixtures (`needs_data_factory == true` in `iwish plan classify-scope`), or when invoked manually via `/data-factory`.
- **Zero-Overhead Skip Rule:** When `needs_data_factory == false` inside `/build-story` Stage S3, skip completely (`0ms`, `0` subagent spawn, `0` unused factory files).

## 2. Polyglot Seeded Factory Contract (`Minimum Floor`)
Inspect `.iwish/stack-profile.yaml` and `specs/DATA_AND_API.md` first, then generate factories conforming to all 6 invariants (see [Polyglot Seeded Factory, Traits & Zero-PII Rubric](references/polyglot-seeded-factory-rubric.md)):
1. **Stack-Native Toolchain:** TypeScript (`Fishery` / typed builders + `@faker-js/faker`, shared between MSW handlers, Playwright specs, and backend seeders); Python (`factory_boy` / dataclass builders + `Faker`); Go/Rust/SQL (typed builder funcs + idempotent seed SQL).
2. **Deterministic Fixed PRNG Seed:** Pin every factory module to an explicit default seed (`seed = 20260101` or `IWISH_FACTORY_SEED`) so flaky CI failures are 100% reproducible.
3. **Lazy Foreign-Key Associations:** Resolve parent/tenant FKs lazily on demand (never eagerly exploding transitive object graphs or violating multi-tenant `tenant_id` isolation).
4. **Business-State Traits:** Expose named semantic traits matching `story.md` / `DATA_AND_API.md` state machines (e.g., `trialing`, `past_due`, `suspended`, `deleted_soft`, `unicode_edge`, `max_quota`).
5. **Zero Real PII / Zero Prod Dumps:** Use RFC 2606 safe domains (`@example.test`), synthetic UUIDs/phones, and zero copied production records.
6. **Live Schema Validation Probe:** Validate generated payloads directly against real Pydantic / Zod / Prisma / JSON Schema validators via `iwish test` so factories never drift from contracts.

## 3. References (Progressive Disclosure)
- [Polyglot Seeded Factory, Traits & Zero-PII Rubric](references/polyglot-seeded-factory-rubric.md)
