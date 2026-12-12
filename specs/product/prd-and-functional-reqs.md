---
id: "spoke:prd-and-functional-reqs"
type: "spoke"
hub: "PRODUCT.md"
status: "ACTIVE"
summary: "Domain-Grouped Multi-Portal Atomic Functional Requirements (FR), Zero-Erasure Horizon Ledger & NFR Catalog"
applies_when: "Creating epics/stories, auditing Atomic FR granularity, verifying 100% Active-Portal & Horizon parity, or tracing FR coverage"
tags: ["prd", "fr", "nfr", "requirements", "multi-portal", "horizons"]
links_to:
  - "[@hub:PRODUCT]"
  - "[@spoke:personas]"
  - "[@spoke:user-journeys]"
  - "[@spoke:feature-hierarchy-dag]"
---
# 📋 PRD & Functional Requirements Catalog (`[@spoke:prd-and-functional-reqs]`)

> **Atomic FR Law & Zero Silent Scope Erasure Invariants:**
> 1. **`1 Atomic FR = 1 Primary Actor + 1 Active Portal + 1 Independently Verifiable State Machine / Capability`.** Never cram multiple subsystems (e.g., Wiki + Drive + ACL + Versioning + Hybrid RAG) into a single compound `and` row.
> 2. **100% Active-Portal Parity:** Every portal declared in `iwish.config.yaml` (`project.portals`) MUST own `>= 1` primary `[@fr:*]` row below, `>= 1` `[@persona:*]` in `personas.yaml`, and `>= 1` `[@journey:*]` in `user-journeys.md`.
> 3. **Zero Silent Scope Erasure (`Now / Next / Later`):** Keep `P0_MVP` (`Now`) surgical while preserving `100%` of non-MVP seed capabilities in `P1_CORE` (`Next`) and `P2_SCALE` (`Later`) with an explicit `deferred_reason` in Section 2.

## 1. Domain-Grouped Multi-Portal Functional Requirements Matrix (`[@fr:*]`)
| FR ID | Portal | Subsystem | Atomic Requirement & Acceptance Invariant | Horizon (`P0_MVP` / `P1_CORE` / `P2_SCALE`) | Covered By |
| :--- | :--- | :--- | :--- | :---: | :--- |
<!-- BEGIN AUTO-UPSERT:PRD-FR-CATALOG -->
| `[@fr:FR-01]` | `cli` | `core` | Core System Capability | `P0_MVP` | `[@epic:EPIC-01]` |
<!-- END AUTO-UPSERT:PRD-FR-CATALOG -->

## 2. Horizon Deferral & Zero-Erasure Scope Preservation Ledger (`P1_CORE` & `P2_SCALE`)
<!-- Record every non-MVP capability from the user seed brief or discovery ledger here so 0% of scope vanishes silently. -->
| Preserved FR / Capability | Target Horizon (`P1_CORE` / `P2_SCALE`) | Owning Epic (`[@epic:*]`) | `deferred_reason` & Schema/Adapter Reservation in `P0_MVP` | Promotion Trigger |
| :--- | :---: | :--- | :--- | :--- |
| *None deferred yet (populate during `/sync-prd-roadmap`)* | `P1_CORE` | `[@epic:EPIC-01]` | Document why sequenced after `P0_MVP` and which seam/column is reserved upfront | Measurable adoption or readiness signal |

## 3. Non-Functional Requirements (`[@nfr:*]`)
| NFR Anchor | Category | Target SLO / Threshold | Verification Method |
| :--- | :--- | :--- | :--- |
| `[@nfr:NFR-01]` | Zero-Hardcode & Zero-Hardlink Purity | `BLOCKER` | `0 violations` |
