# Reference: Polyglot Seeded Factory, Traits & Zero-PII Rubric (`data-factory`)

## 1. Conditional Activation Signals (`needs_data_factory`)
`ScopeAndSpokeClassifier` (`iwish plan classify-scope`) sets `needs_data_factory: true` ONLY when a Story meets one or more stateful fixture triggers:
- Introduces a `NEW_AGGREGATE` or `CHILD_ENTITY` (`owns_entities` non-empty) or mutates `>= 1` entity (`mutates_entities` / `mutated_entity_count >= 1`).
- Explicitly sets `needs_data_factory: true`, `has_msw_multi_state_mocks: true`, or `has_eval_seed_dataset: true` in `story.md` frontmatter.
- Otherwise defaults to `false` (`0ms` skip inside `/build-story` Stage S3).

## 2. Stack-Native Blueprint Matrix
| Stack (`.iwish/stack-profile.yaml`) | Recommended Pattern | Output Location | Shared Consumers |
| :--- | :--- | :--- | :--- |
| **TypeScript / Node / React** | `Fishery` + `@faker-js/faker` (`faker.seed(20260101)`) + Zod `.parse()` probe | `tests/factories/<entity>.factory.ts` | Unit tests, MSW handlers, Playwright E2E, `scripts/seed/` |
| **Python / FastAPI / Django** | `factory_boy` or typed `@dataclass` builders + `Faker.seed(20260101)` + Pydantic `.model_validate()` | `tests/factories/<entity>_factory.py` | `unittest` / `pytest`, integration tests, eval datasets |
| **Go / Rust / SQL** | Typed functional options (`NewTenant(WithPlan("pro"))`) + idempotent `INSERT ... ON CONFLICT DO NOTHING` | `tests/factories/` & `scripts/seed/` | Unit tests, DB integration tests, local dev seed |

## 3. Multi-Tenant & Trait Hygiene Rules
1. **Explicit `tenant_id` Propagation:** Every child entity factory MUST inherit the parent's `tenant_id` (and provide a `crossTenantPair()` helper to test RLS isolation negatively).
2. **Minimum Trait Set for Stateful Entities:** Provide at least `default` (valid happy path), `empty_optional` (nullable fields omitted), `boundary_unicode` (Vietnamese/CJK/emoji + max-length strings), and domain lifecycle traits (`trialing`, `past_due`, `suspended`, `archived`).
3. **Zero Silent Schema Drift:** Add `>= 1` fast unit test asserting `factory.build()` passes the live schema/DTO validator so future column changes immediately flag stale factories.
