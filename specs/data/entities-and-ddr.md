---
id: "spoke:entities-and-ddr"
type: "spoke"
hub: "DATA_AND_API.md"
status: "ACTIVE"
summary: "Canonical Database Entities ([@entity:*]), Full-Column Schemas, Fail-Closed RLS & Single-Owner DDR Matrix (OWNS / MUTATES / READS)"
applies_when: "Creating or modifying database schemas, checking stateful Epic table ownership, or auditing cross-epic mutations"
tags: ["data", "entities", "ddr", "schema", "rls", "indexes"]
links_to:
  - "[@hub:DATA]"
---
# 🗃️ Entities & Data Decision Records (`[@spoke:entities-and-ddr]`)

> **Authoring Invariants (`data-contract`):**
> 1. **100% Stateful Epic Ownership:** Every stateful Epic in `specs/ROADMAP.md` MUST `OWNS` `>= 1` domain entity below.
> 2. **Zero 4-Field Bootstrap Stubs:** Every `[@entity:*]` in Section 2 MUST specify its full column table (`Field / DB Column`, `SQL/ORM Type`, `Nullability & Default`, `4-Tier PII Classification`, `Constraints / Loose Cross-Domain Scalar Ref`), `PK` + `tenant_id`-leading composite indexes, optimistic CAS `version` (when mutable), and fail-closed PostgreSQL `FORCE ROW LEVEL SECURITY` predicate.

## 1. Entity Catalog & DDR Ownership Matrix (`[@entity:*]`)
| Entity Anchor | Bounded Context | Classification | Owning Epic (`OWNS`) | Mutating Epics (`MUTATES`) | Isolation / RLS Policy |
| :--- | :--- | :--- | :--- | :--- | :--- |
<!-- BEGIN AUTO-UPSERT:ENTITIES-DDR-ROWS -->
| `[@entity:CoreRecord]` | `core` | `INTERNAL` | `[@epic:EPIC-01]` | `[@epic:EPIC-01]` | Row-level owner/tenant scope |
<!-- END AUTO-UPSERT:ENTITIES-DDR-ROWS -->

## 2. Detailed Full-Column Entity, Index & RLS Specifications
<!-- BEGIN AUTO-UPSERT:ENTITIES-DETAILS -->
### `[@entity:CoreRecord]`
- **Owner:** `backend`
- **Fields:** `id`, `created_at`, `updated_at`, `status`
<!-- END AUTO-UPSERT:ENTITIES-DETAILS -->
