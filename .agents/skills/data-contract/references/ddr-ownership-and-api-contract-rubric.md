# Data Decision Records (DDR), Multi-ORM/DTO Seams, Full-Column Schema/PII Integrity & CRUD Lifecycle API Rubric (`data-contract`)

## 1. Single-Owner DDR (`OWNS / MUTATES / READS`), Stateful Epic Parity & Bounded Context Isolation
To prevent multi-service database coupling, migration races, orphan Epics, and cross-tenant data leaks:
1. **Single Owner (`OWNS`):** Every table/entity (`[@entity:*]`) has a single canonical owning Bounded Context and Epic responsible for DDL migrations, schema evolution, and constraint integrity.
2. **100% Stateful Epic Entity Coverage:** Every stateful Epic in `specs/ROADMAP.md` / `specs/roadmap/epic-dependency-dag.yaml` MUST `OWNS` **`>= 1` domain entity (`[@entity:*]`)**. If a stateful Epic has `0` owned entities, either model its missing aggregate root in `entities-and-ddr.md` or explicitly document why it mutates another Epic's entity strictly through a public service/event contract (`stateless_exempt: true` applies only to pure presentation/CLI wrappers).
3. **Controlled Mutation (`MUTATES`):** Cross-domain writes MUST execute through the owning domain's public service/API contract or an idempotent domain event — **never execute raw cross-domain SQL writes** (`UPDATE`/`DELETE`/`INSERT` against another context's tables).
4. **Read Projections (`READS`):** Read-heavy cross-domain consumers read via typed DTO projections, public query contracts, or read replicas.
5. **Domain Ontology (`specs/data/domain-ontology.yaml`), `data_api_profile` & Multi-File Schema Isolation:**
   - Record and honor `data_api_profile` (`orm_dialect`, `api_transports`) in `.iwish/stack-profile.yaml` across `Prisma`, `SQLx`, `Rusqlite`, `Drizzle`, and `SQLAlchemy`, plus cross-language `ts-rs <-> Zod` / OpenAPI / Pydantic / JSON-RPC type seams, and summarize core persistence/PII invariants under `<!-- BEGIN IWISH-SECTION:data-security-and-adr-decisions -->` in `specs/PROJECT_OVERVIEW.md`.
   - Populate `bounded_contexts` (context ID, `owning_epics`, `aggregate_roots`, `published_events`, `consumed_contracts`) and `ubiquitous_language` in `specs/data/domain-ontology.yaml`.
   - **No Cross-Domain `@relation` FKs:** A domain schema file (e.g., `billing.prisma`) MUST NOT define ORM `@relation` foreign keys pointing to models in another domain (`identity.prisma`). Store loose scalar IDs (e.g., `actorUserId String @map("actor_user_id")`) and resolve via service/API/event contracts.
   - **No Internal `src/` Cross-Imports:** Application modules in one bounded context MUST NOT import repositories, ORM delegates, or internal entities from another context's `src/` tree.
6. **Fail-Closed Tenant Isolation (`tenant_id` / `FORCE ROW LEVEL SECURITY`):** Every tenant-scoped PostgreSQL table MUST enforce `ENABLE` + `FORCE ROW LEVEL SECURITY` where `NULLIF(current_setting('app.current_tenant_id', true), '') IS NOT NULL AND tenant_id = ...` (evaluating to `FALSE` / `0` rows when unset) AND every ORM/SQL query (`findMany`, `findFirst`, `updateMany`, `deleteMany`, `sqlx::query!`) MUST filter explicitly by `tenantId` / `tenant_id`.

---

## 2. Full-Column Schema Specification, Index Coverage & 4-Tier PII Integrity

### 2.1 Zero 4-Field Stubs — Required Per-Entity Specification Block
Never leave bootstrap placeholders (`id, created_at, updated_at, status`). Every `[@entity:*]` in `specs/data/entities-and-ddr.md` and Story `data-spec.md` MUST provide:
1. **Model & Table Mapping:** PascalCase singular model (`WorkspaceDocument`) mapped to `snake_case_plural` (`workspace_documents`); fields mapped explicitly to `snake_case` columns matching the active ORM/SQL dialect (`Prisma`, `SQLx`, `Rusqlite`, `Drizzle`, or `SQLAlchemy`).
2. **Complete Column Table:** Every column with `(Field / DB Column, SQL/ORM Type, Nullability & Default, PII Tier, Constraints / FK or Loose Scalar Reference)`.
3. **Standard Audit, Tenant & Concurrency Columns:** `id` (UUIDv7/ULID PK), `tenantId` (`tenant_id NOT NULL`, except root `Tenant` table or single-user local `Rusqlite` stores), `version` (`INT NOT NULL DEFAULT 1` for optimistic CAS on mutable aggregates), `createdAt` (`created_at TIMESTAMPTZ`), `updatedAt` (`updated_at TIMESTAMPTZ`), `deletedAt` (`deleted_at TIMESTAMPTZ NULL` soft-delete).
4. **PK, Unique & Tenant-First Composite Indexes:**
   - Every FK / loose cross-domain ID column MUST be indexed (`idx_{table}_{column}`).
   - Multi-tenant composite indexes MUST lead with `tenant_id` (`idx_{table}_tenant_id`, `idx_{table}_tenant_status_created_at`, `uq_{table}_tenant_slug WHERE deleted_at IS NULL`).

### 2.2 Financial Precision, JSON Contracts & Cross-Language (`ts-rs <-> Zod`) Type Alignment
- **Monetary Fields:** Always use `Decimal` (`NUMERIC(12, 2)`) or `BIGINT` minor currency units — NEVER `Float`. Convert cleanly at the API DTO boundary so frontend types receive `number` or formatted minor units (never ORM internal Decimal objects).
- **JSON Columns:** Every `Json` / `JSONB` / `TEXT` JSON column MUST bind to a named `Zod`, `TypeBox`, `serde`, or `Pydantic` schema at the API boundary. Any `url` / `imageUrl` inside JSON MUST validate `https://` or `http://` and reject `javascript:`, `<script>`, or `data:text/html`.
- **FE↔BE & Cross-Language Contract Parity (`ts-rs <-> Zod`):** Nullable DB/Rust `Option<T>` fields MUST map consistently (`| null` vs optional `?`, honoring `#[serde(rename_all = ...)]` and `#[ts(export)]`); empty child relations MUST return `[]` (never `null`); `DELETE` requests MUST NOT send an empty body with `Content-Type: application/json`.

### 2.3 4-Tier PII & Secret Classification
Every entity and column in `entities-and-ddr.md` MUST declare its sensitivity tier:
| Tier | Scope | Storage & Handling Guardrail |
| :--- | :--- | :--- |
| `PUBLIC` | Catalog metadata, public slugs, marketing copy | Safe for public CDN / unauthenticated read endpoints |
| `INTERNAL` | Tenant operational config, internal IDs, metrics | Requires authenticated session + `tenant_id` / RLS filter |
| `CONFIDENTIAL_PII` | Emails, phone numbers, addresses, billing profiles | Encrypted at rest, masked in logs/telemetry, GDPR export/RTBF scoped |
| `RESTRICTED_SECRET` | API keys, OAuth tokens, webhook secrets, signing keys | Envelope-encrypted (`AES-256-GCM` KMS/vault) or secret-ref only; never plaintext in specs, logs, or responses |

---

## 3. 1-Way Door Destructive Migration Guard (`ops.destructive_migration`)
Any schema change that drops a table/column, narrows a column type, drops a unique/FK constraint, or adds a `NOT NULL` constraint without a safe default/backfill is classified as a **1-Way Door (`ops.destructive_migration`, `mandatory_non_bypassable`)**:
1. **Default `(Recommended)` Pattern — Expand-and-Contract:**
   - Phase A (Expand): Add nullable column/table + dual-write in application service.
   - Phase B (Backfill): Backfill historical rows idempotently in bounded batches.
   - Phase C (Enforce): Switch reads and enforce `NOT NULL` / `CHECK` constraint (`NOT VALID` -> `VALIDATE CONSTRAINT`).
   - Phase D (Contract): Drop legacy column only after canary verification window.
2. **Mandatory Human Consultation (`Unified Inline Ask`):** Present blast radius, rollback plan, and the `(Recommended)` Expand-and-Contract path to the user and await explicit confirmation before generating destructive DDL.

---

## 4. Full CRUD Lifecycle API Contracts, Single-Prefix Rule & 3-Source Triangulation

### 4.1 Full Read + Write Lifecycle Coverage (Ban `GET /api/health`-Only Stubs)
Every stateful resource exposed to a portal or external integration in `specs/data/api-contracts.md` MUST specify its complete lifecycle:
- **Collection Read (`GET /api/v1/<resources>`):** Cursor pagination (`cursor`, `limit <= 100`, `items[]`, `next_cursor`, `has_more`), deterministic sort, and tenant-scoped filter params.
- **Detail Read (`GET /api/v1/<resources>/:id`):** Tenant-isolated lookup returning `404 NOT_FOUND` (or `403` per portal policy) on cross-tenant ID probe.
- **Idempotent Create (`POST /api/v1/<resources>`):** Requires `Idempotency-Key` header (`24h` TTL + payload hash check -> `409 IDEMPOTENCY_PAYLOAD_MISMATCH`).
- **Concurrency-Safe Update (`PATCH /api/v1/<resources>/:id`):** Requires `version` (`If-Match` or body `version: number`) enforcing optimistic CAS (`409 STATE_VERSION_CONFLICT` on stale write).
- **Safe Delete / Archive (`DELETE /api/v1/<resources>/:id`):** Soft-delete (`deleted_at = NOW()`) + audit trail event, returning `204 No Content` or tombstoned DTO (`0`-byte request body without `Content-Type: application/json`).

### 4.2 Single-Prefix & Shared Route SSOT Rules
| Rule | Compliant Pattern | Anti-Pattern (Blocked) |
| :--- | :--- | :--- |
| **Single Global Prefix** | `@Controller('documents')` + global `setGlobalPrefix('api/v1')` | `@Controller('api/v1/documents')` (double-prefix `/api/v1/api/v1/...`) |
| **Nested Parent IDs** | `@Patch(':id/versions/:versionId')` | `@Patch('versions/:versionId')` (drops parent scope) |
| **Shared Route Constants** | Register in `specs/data/api-contracts.md` & shared `api-routes.ts` / `apiClient` | Hardcoded inline URLs or raw `fetch('/api/v1/...')` bypassing `apiClient` / `API_BASE` |

### 4.3 Canonical Error Taxonomy (`api-contracts.md`)
Document deterministic error responses (`{ error: { code, message, correlation_id, details } }`) across:
- `400 VALIDATION_ERROR` | `401 UNAUTHENTICATED` | `403 FORBIDDEN_TENANT_OR_PBAC` | `404 NOT_FOUND` | `409 IDEMPOTENCY_OR_STATE_CONFLICT` | `422 SEMANTIC_RULE_REJECTED` | `429 RATE_LIMIT_EXCEEDED` (`Retry-After`).

### 4.4 3-Source Triangulation Checklist
Verify 1:1 parity across:
1. **Story `data-spec.md`** (`[@entity:*]`, `[@api:*]`, full columns, DTOs, RLS & concurrency invariants)
2. **Macro Hub #4 (`specs/DATA_AND_API.md` & `specs/data/*`)** (`domain-ontology.yaml`, `entities-and-ddr.md`, `api-contracts.md`, `events-and-queues.md`)
3. **Physical Codebase** (`Prisma` / `SQLx` / `Rusqlite` / `Drizzle` / `SQLAlchemy` schemas & migrations, route constants, backend handlers, `ts-rs <-> Zod` / client `apiClient` DTO types)

---

## 5. Async Domain Events, Transactional Outbox & DLQ Rubric (`events-and-queues.md`)
Every async job, webhook dispatch, RAG indexing pipeline, or cross-domain event in `specs/data/events-and-queues.md` MUST specify:
- **Transactional Outbox Persistence:** Domain aggregate write and `outbox_events` insert (`id`, `tenant_id`, `topic`, `aggregate_id`, `payload_json`, `status`, `available_at`) commit in the **same** database transaction.
- **Partitioning & Ordering Key:** Partitioned by `tenant_id` (or `tenant_id:aggregate_id`) with per-tenant concurrency caps so noisy tenants cannot starve sibling tenants.
- **Idempotent Consumer Key:** Deterministic deduplication key (`(tenant_id, event_id)` recorded in `processed_events` with TTL/retention) verified prior to external side effects.
- **Retry & Dead-Letter Queue (`DLQ`):** Exponential backoff with jitter (`1s -> 5s -> 25s -> 125s -> 600s`, `>= 5` attempts) routing poison payloads to `<topic>.dlq` with alert threshold and idempotent replay command.
