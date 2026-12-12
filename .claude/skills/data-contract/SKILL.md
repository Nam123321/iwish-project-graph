---
name: data-contract
version: "2.9.0"
category: data-and-api
aliases:
  - data-api-contract-designer
  - data-api
  - contracts
  - data-contract-architect
  - make-data-spec
description: "Authors Hub #4 database schemas, ORM entities, RLS policies, API endpoints, and event contracts in `specs/DATA_AND_API.md`. Use when designing tables, DTOs, or API seams. For macro topology use architect."
use_when:
  - "Designing or updating Hub #4 database schemas, tables, ORM entities (Prisma, Drizzle, SQLAlchemy, SQLx, Rusqlite), DDR ownership (`OWNS / MUTATES / READS`), and row-level security (`RLS`) policies in `specs/DATA_AND_API.md`"
  - "Authoring REST/RPC/API endpoint contracts, DTO schemas (`ts-rs <-> Zod`, OpenAPI), or Transactional Outbox/`DLQ` event contracts"
do_not_use_when:
  - "Defining macro system topology, capacity phasing, or stack ADRs (use `architect`)"
  - "Running external dynamic ARTEX staging pentests (use `artex-verify`)"
outputs:
  - specs/DATA_AND_API.md
  - specs/data/domain-ontology.yaml
  - specs/data/entities-and-ddr.md
  - specs/data/api-contracts.md
  - specs/data/events-and-queues.md
  - specs/PROJECT_OVERVIEW.md
references:
  - references/ddr-ownership-and-api-contract-rubric.md
  - references/gold-standard-exemplar.md
---

# `data-contract` — Domain Data Ownership, Multi-ORM Schemas & API/Event Contracts

## 1. Primary Goal & Standalone-First Parity
Define conflict-free data ownership (`OWNS / MUTATES / READS`), full-column persistence schemas, multi-tenant isolation rules, and full-lifecycle API/event contracts aligned with `specs/DATA_AND_API.md` and `.iwish/stack-profile.yaml` (`data_api_profile`), while contributing data/privacy highlights to `data-security-and-adr-decisions` in `specs/PROJECT_OVERVIEW.md`.
- **Standalone-First Parity & Stack-Profile Adaptation:** Operates `100%` standalone in both `greenfield` and `brownfield` workspaces (recording missing upstream hubs under `degraded_inputs`), recording and honoring `data_api_profile` in `.iwish/stack-profile.yaml` across `Prisma`, `SQLx`, `Rusqlite`, `Drizzle`, and `SQLAlchemy` plus cross-language `ts-rs <-> Zod` DTO seams (including `orm_dialect: "none"` for stateless/CLI systems).
- **Brownfield Zero-Loss Schema, RLS & Mounted-Route Reachability:** Consult `.iwish/state/brownfield-doc-inventory.json` to preserve legacy database/ORM convention docs, extract `100%` of physical columns and composite indexes across multi-file `prisma/**/*.prisma` schemas (filtering out virtual `@relation(...)` fields and model-array navigations), infer `bounded_context` ownership from `<domain>.prisma` files, and preserve SQL migration `ENABLE/FORCE ROW LEVEL SECURITY` policies and triggers. For brownfield API surfaces, verify physical route mounting against the live server entrypoint (`server.ts`, `main.py`, etc.), explicitly separating **`Active Mounted Routes`**, **`Unmounted / Legacy Orphan Route Files`**, and **`Auth-Guarded Subset`** — never describing unmounted legacy route folders as an active framework runtime (e.g., `Next.js App Router API`) when that runtime is absent.

## 2. Domain Principles & Minimum Quality Floor
1. **Single-Owner DDR & `3-Source Triangulation` (`domain-ontology.yaml`, `entities-and-ddr.md`):**
   - Every stateful Epic owns `>= 1` domain `[@entity:*]` (`OWNS`); sibling contexts declare `READS` or `MUTATES` strictly through public service, API, or event contracts (zero cross-domain ORM `@relation` foreign keys or internal repository imports).
   - Reconcile **3-Source Triangulation** (`Story Delta <-> Macro DATA_AND_API <-> Physical Schema/Routes`) and specify complete column tables: primary keys, `tenant_id` (`NOT NULL` + fail-closed `ENABLE & FORCE ROW LEVEL SECURITY` where multi-tenant), integer/decimal money types (**never `Float`**), optimistic CAS `version`, tenant-first composite indexes, and 4-Tier PII classification (`PUBLIC | INTERNAL | CONFIDENTIAL_PII | RESTRICTED_SECRET`).
2. **Full-Lifecycle CRUD (`Single-Prefix` Golden Rule) & Outbox/`DLQ` (`api-contracts.md`, `events-and-queues.md`):**
   - Specify complete Read + Write routes (`GET` cursor collection, `GET /:id`, idempotent `POST`, CAS `PATCH /:id` `409`, soft-delete `DELETE /:id`) under a **Single-Prefix** convention (preventing controller double-prefix bugs and aligning `ts-rs <-> Zod` / OpenAPI / SDK DTO nullability) with deterministic `400/401/403/404/409/422/429` error envelopes.
   - Define async domain events with Transactional Outbox atomicity, `tenant_id` partitioning, idempotent consumer deduplication, and Dead-Letter Queue (`DLQ`) replay contracts.
3. **Delta-Only Story Mode (`G-MICRO-SPEC-DELTA-ONLY`) & Safe Migrations (`ops.destructive_migration`):**
   - Keep minor single-story column/route tweaks inline inside `story.md §3.1`; emit `<story_dir>/data-spec.md` (`spec_lifecycle: active_delta`) only for net-new aggregates, multi-table changes, Outbox/`DLQ` topics, or Expand-and-Contract migrations (referencing unchanged entities via `1`-line `REUSE_PTR`), and require explicit user confirmation on 1-Way Door `ops.destructive_migration` DDL.

## 3. References
- [DDR Ownership Matrix, Multi-ORM/DTO Seams, Schema/PII Integrity & API Contract Rubric](references/ddr-ownership-and-api-contract-rubric.md)
- [Gold-Standard Hub #4 Multi-Tenant DDR, CRUD Lifecycle & Outbox/DLQ Exemplar](references/gold-standard-exemplar.md)
