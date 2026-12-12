---
id: "spoke:api-contracts"
type: "spoke"
hub: "DATA_AND_API.md"
status: "ACTIVE"
summary: "Full Read+Write CRUD Lifecycle Endpoint Registry ([@api:*]), Single-Prefix Client SDK Bindings, Pagination & Error Envelopes"
applies_when: "Adding or modifying API routes, client SDK methods, request/response DTOs, idempotency keys, or rate limits"
tags: ["data", "api", "endpoints", "sdk", "dto", "idempotency"]
links_to:
  - "[@hub:DATA]"
---
# 🔌 API Contracts & Client SDK Registry (`[@spoke:api-contracts]`)

> **Authoring Invariants (`data-contract`):**
> 1. **Full Read + Write Lifecycle Coverage:** Every stateful resource MUST register its complete lifecycle (`GET` cursor-paginated list, `GET /:id` detail, `POST` create with `Idempotency-Key`, `PATCH /:id` update with CAS `version` `409`, `DELETE /:id` soft-delete) — `GET /api/health`-only stubs are invalid.
> 2. **Single-Prefix Golden Rule:** Register routes once in shared SDK constants (`src/api`); never double-prefix controllers and always preserve parent resource IDs on nested routes (`:parentId/children/:childId`).

## 1. Registered Endpoints Master Table (`[@api:*]`)
| API Anchor | Method & Path | Auth / Scope | Client SDK Binding | Idempotent | Owning Story / Epic |
| :--- | :--- | :--- | :--- | :---: | :--- |
<!-- BEGIN AUTO-UPSERT:API-CONTRACTS-ROWS -->
| `[@api:health-check]` | `GET /api/health` | `Public` | `api.system.healthCheck()` | `true` | `[@epic:EPIC-01]` |
<!-- END AUTO-UPSERT:API-CONTRACTS-ROWS -->

## 2. Standard Error Taxonomy (`400..429`), Idempotency & Cursor Pagination Contract
- **Error Envelope:** `{ error: { code, message, correlation_id, details } }`
- **Pagination:** Cursor-based (`cursor`, `limit`, `has_more`) for all collection endpoints.
