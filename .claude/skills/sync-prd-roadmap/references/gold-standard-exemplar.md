# Gold-Standard Exemplar — Multi-Portal Enterprise FR Matrix, Horizon Preservation & Mechanical `CS >= 7` Split (`sync-prd-roadmap`)

> **Purpose:** Demonstrates a realistic **5-Portal Enterprise AI Operations SaaS** (`auth`, `tenant`, `admin`, `developer`, `marketing`) obeying the **Atomic FR Law** (decomposing Wiki, Drive, ACL, Versioning, and Hybrid RAG into distinct atomic FRs rather than cramming them into 1 row), **100% Active-Portal Parity**, **Zero Silent Scope Erasure** across `P0_MVP` (`Now`), `P1_CORE` (`Next`), and `P2_SCALE` (`Later`), and **Mechanical `CS` Slicing** with an explicit `CS = 9 >= 7` `ask_question` HITL split gate (zero `cs: 6` gaming).

---

## 1. Domain-Grouped Multi-Portal Functional Requirements Matrix (`specs/product/prd-and-functional-reqs.md`)

```markdown
<!-- BEGIN AUTO-UPSERT:PRD-FR-CATALOG -->
| FR ID | Portal | Subsystem | Atomic Requirement & Acceptance Invariant | Horizon (`P0_MVP` / `P1_CORE` / `P2_SCALE`) | Covered By |
| :--- | :--- | :--- | :--- | :---: | :--- |
| `[@fr:FR-01]` | `auth` | `Identity & Session` | Passwordless magic-link + OIDC SSO sign-in issuing stateful revocable session tokens (`p95 < 250ms`, brute-force rate limit `5/min/IP`) — Event: `session_authenticated` | `P0_MVP` | `[@persona:tenant-operator]`, `[@epic:EPIC-01]`, `[@api:POST-auth-login]` |
| `[@fr:FR-02]` | `tenant` | `Identity & Session` | Provision isolated multi-tenant workspace with default roles (`Owner`, `Editor`, `Viewer`) and fail-closed PostgreSQL `tenant_id` RLS — Event: `workspace_provisioned` | `P0_MVP` | `[@persona:tenant-admin]`, `[@epic:EPIC-01]`, `[@entity:Tenant]` |
| `[@fr:FR-03]` | `tenant` | `Knowledge Wiki` | Collaborative block-based Wiki page authoring (`Draft -> Published -> Archived`) with optimistic concurrency (`version` CAS) — Event: `wiki_page_published` | `P0_MVP` | `[@persona:tenant-operator]`, `[@epic:EPIC-02]`, `[@entity:WikiPage]` |
| `[@fr:FR-04]` | `tenant` | `Document Drive` | Presigned multipart upload (`<= 100MB`), MIME/magic-byte verification, and folder tree organization for binary assets — Event: `drive_file_uploaded` | `P0_MVP` | `[@persona:tenant-operator]`, `[@epic:EPIC-02]`, `[@entity:DriveAsset]` |
| `[@fr:FR-05]` | `tenant` | `Knowledge Governance` | Resource-level ACL inheritance & explicit override (`workspace -> folder -> page/file`) returning `403` on unauthorized cross-role access — Event: `resource_acl_updated` | `P0_MVP` | `[@persona:tenant-admin]`, `[@epic:EPIC-02]`, `[@entity:ResourceAcl]` |
| `[@fr:FR-06]` | `tenant` | `Knowledge Governance` | Immutable content snapshot history on publish with 1-click diff preview and atomic version rollback — Event: `wiki_version_restored` | `P1_CORE` | `[@persona:tenant-operator]`, `[@epic:EPIC-05]`, `[@entity:WikiRevision]` |
| `[@fr:FR-07]` | `tenant` | `Hybrid RAG & Search` | Async semantic chunking + hybrid lexical/vector/graph retrieval returning inline grounded citations (`p95 < 1.2s`, graceful FTS fallback on embedding outage) — Event: `knowledge_query_answered` | `P0_MVP` | `[@persona:tenant-operator]`, `[@epic:EPIC-03]`, `[@api:POST-rag-query]` |
| `[@fr:FR-08]` | `tenant` | `Workflow Engine` | Co-created DAG workflow execution with human-in-the-loop approval nodes, idempotency keys, and DLQ replay — Event: `workflow_run_completed` | `P0_MVP` | `[@persona:tenant-operator]`, `[@epic:EPIC-04]`, `[@entity:WorkflowRun]` |
| `[@fr:FR-09]` | `admin` | `Platform Governance` | Global tenant health console, noisy-neighbor rate-limit throttle overrides, and immutable support impersonation audit log — Event: `tenant_policy_overridden` | `P0_MVP` | `[@persona:platform-sre]`, `[@epic:EPIC-01]`, `[@api:PATCH-admin-tenant-quota]` |
| `[@fr:FR-10]` | `marketing` | `Growth & Self-Serve` | Public interactive product tour, transparent tier calculator, and self-serve trial signup routing cleanly into `/auth/signup` — Event: `trial_signup_started` | `P0_MVP` | `[@persona:prospective-buyer]`, `[@epic:EPIC-01]`, `[@pattern:PAT-TOUR-HERO]` |
| `[@fr:FR-11]` | `developer` | `Extensibility & Webhooks` | Scoped API key lifecycle (`create / rotate / revoke`) and HMAC-SHA256 outbound webhook subscriptions with delivery log inspector — Event: `webhook_endpoint_registered` | `P1_CORE` | `[@persona:partner-developer]`, `[@epic:EPIC-06]`, `[@entity:WebhookEndpoint]` |
| `[@fr:FR-12]` | `tenant` | `Billing & FinOps` | Tiered subscription plans (`Starter / Growth / Enterprise`), seat + AI token metering, and Stripe webhook invoice reconciliation — Event: `subscription_plan_upgraded` | `P1_CORE` | `[@persona:tenant-admin]`, `[@epic:EPIC-07]`, `[@entity:Subscription]` |
| `[@fr:FR-13]` | `tenant` | `Agency B2B2B` | Parent agency organization managing isolated client sub-workspaces with delegated billing and cross-client template cloning — Event: `subworkspace_delegated` | `P1_CORE` | `[@persona:agency-director]`, `[@epic:EPIC-07]`, `[@entity:AgencyLink]` |
| `[@fr:FR-14]` | `tenant` | `Executive Analytics` | Automated ROI attribution dashboard quantifying hours saved, AI COGS per workflow, and SLA compliance trends — Event: `roi_report_exported` | `P1_CORE` | `[@persona:tenant-admin]`, `[@epic:EPIC-08]`, `[@api:GET-analytics-roi]` |
| `[@fr:FR-15]` | `admin` | `Private VPC AI` | Customer-dedicated VPC SLM endpoint registration with zero-retention telemetry proof and automatic cloud fallback — Event: `vpc_slm_endpoint_bound` | `P2_SCALE` | `[@persona:platform-sre]`, `[@epic:EPIC-09]`, `[@adr:ADR-006]` |
| `[@fr:FR-16]` | `tenant` | `Desktop Companion` | Signed macOS/Windows local companion agent executing sandboxed OS file/browser actions under explicit per-action HITL consent — Event: `desktop_action_approved` | `P2_SCALE` | `[@persona:tenant-operator]`, `[@epic:EPIC-10]`, `[@entity:DeviceSession]` |
<!-- END AUTO-UPSERT:PRD-FR-CATALOG -->
```

---

## 2. Zero Silent Scope Erasure — Horizon Deferral & Preservation Ledger

| Deferred Capability (From Seed Brief) | Preserved Anchors | Target Horizon | Explicit `deferred_reason` & Architectural Reservation | Promotion Trigger |
| :--- | :--- | :---: | :--- | :--- |
| **Wiki Version History & Atomic Diff Rollback** | `[@fr:FR-06]`, `[@epic:EPIC-05]` | `P1_CORE` (`Next`) | `P0_MVP` ships `version` integer CAS on `WikiPage` first; immutable `WikiRevision` diff UI follows immediately after core authoring validation. | `EPIC-02` `P0_MVP` QA sign-off |
| **Developer API Keys & Signed Webhooks** | `[@fr:FR-11]`, `[@epic:EPIC-06]` | `P1_CORE` (`Next`) | Core internal outbox events (`[@spoke:events-and-queues]`) stabilize in `EPIC-04` before exposing external webhook schemas. | Stable `v1` domain event envelope |
| **Tiered Billing & B2B2B Agency Sub-Workspaces** | `[@fr:FR-12]`, `[@fr:FR-13]`, `[@epic:EPIC-07]` | `P1_CORE` (`Next`) | `Tenant` schema reserves nullable `parent_agency_tenant_id` and `plan_tier` in `EPIC-01` (`Now`) so `P1_CORE` monetization requires zero destructive DDL. | `>= 5` design-partner workspaces active |
| **Executive ROI & FinOps Attribution** | `[@fr:FR-14]`, `[@epic:EPIC-08]` | `P1_CORE` (`Next`) | Token/latency spans emit to append-only ledger from Day 1 (`EPIC-03`); aggregation charts unlock once multi-week baseline data exists. | `>= 14` days of production telemetry |
| **Private VPC SLM & Native Desktop Agent** | `[@fr:FR-15]`, `[@fr:FR-16]`, `[@epic:EPIC-09]`, `[@epic:EPIC-10]` | `P2_SCALE` (`Later`) | Model router adapter (`[@spoke:model-routing-policy]`) and action approval protocol stay provider-agnostic in `Now`, isolating enterprise VPC/OS packaging risk to `P2_SCALE`. | Enterprise security tier demand |

---

## 3. Active-Portal Parity Audit (`5/5` Portals Covered) & Pre-PRD Unknowns

- **Active-Portal Parity (`100%`):**
  - `auth`: `[@fr:FR-01]` | `[@persona:tenant-operator]` | `[@journey:JRN-AUTH-01]` (Happy: Magic-link -> Workspace; Recovery: Expired token -> 1-click resend preserving `redirect_to`).
  - `tenant`: `[@fr:FR-02..08, 12..14, 16]` | `[@persona:tenant-admin]`, `[@persona:tenant-operator]`, `[@persona:agency-director]` | `[@journey:JRN-TENANT-01..03]` (Happy + `409` CAS conflict merge recovery).
  - `admin`: `[@fr:FR-09, 15]` | `[@persona:platform-sre]` | `[@journey:JRN-ADMIN-01]` (Happy: Quota override; Recovery: Invalid step-up MFA -> audit block & retry).
  - `developer`: `[@fr:FR-11]` | `[@persona:partner-developer]` | `[@journey:JRN-DEV-01]` (Happy: Webhook test ping; Recovery: `5xx` endpoint -> DLQ inspection & replay).
  - `marketing`: `[@fr:FR-10]` | `[@persona:prospective-buyer]` | `[@journey:JRN-MKT-01]` (Happy: Tier calculator -> Trial; Recovery: Existing workspace email -> SSO sign-in handoff).
- **Pre-PRD Unknown (`unknowns-ledger.yaml`):**
  - `UNK-PRD-01`: Embedding provider regional outage during `[@fr:FR-07]` ingestion/query (`RPN = S(8) * O(4) * D(4) = 128` -> mitigated by transactional outbox retry + automatic PostgreSQL `tsvector` lexical fallback in `EPIC-03`).

---

## 4. Mechanical `CS` Calculation & Mandatory `CS >= 7` HITL Split Gate (`specs/ROADMAP.md`)

- **Candidate Slice Evaluated:** `STORY-02.1` (*Unified Wiki Authoring, Presigned S3 Drive Upload & ACL Inheritance*)
  - `owned_entities` = `3` (`WikiPage`, `DriveAsset`, `ResourceAcl`)
  - `mutated_entities` = `1` (`WorkspaceQuotaLedger`)
  - `portals_touched` = `1` (`tenant`)
  - `external_integrations` = `1` (S3-compatible Object Storage presigned multipart API)
  - `async_queues` = `1` (`drive.virus-and-mime-scan` worker)
  - `state_machine_branches_gt_3` = `2` (`Draft -> Published -> Archived -> Quarantined -> Deleted` = `5` transitions -> `5 - 3 = 2`)
  - **Deterministic Total:** `CS = 3 + 1 + 1 + 1 + 1 + 2 = 9` (**`CS >= 7` — Mandatory HITL Split Gate Triggered!**)
- **`Unified Inline Ask` (`ask_question`) Resolution Executed (Zero `cs: 6` Gaming):**
  Presented the exact `CS = 9` arithmetic breakdown to the user and split cleanly along **Subsystem / Lifecycle boundaries** into three cohesive vertical stories:
  1. **`STORY-02.1` (`[@fr:FR-03]`, Wiki Block Authoring & Optimistic CAS):** `CS = 1 (owned: WikiPage) + 0 (mutated) + 1 (portal) + 0 (ext) + 0 (queue) + 1 (branches>3) = 3` (`Lite`).
  2. **`STORY-02.2` (`[@fr:FR-04]`, Presigned Multipart Drive Upload & Async MIME Scan):** `CS = 1 (owned: DriveAsset) + 1 (mutated: WorkspaceQuotaLedger) + 1 (portal) + 1 (ext: S3) + 1 (queue: scan) + 0 (branches>3) = 5` (`Standard`).
  3. **`STORY-02.3` (`[@fr:FR-05]`, Hierarchical Folder/Page ACL Inheritance & `403` Enforcement):** `CS = 1 (owned: ResourceAcl) + 2 (mutated: WikiPage, DriveAsset) + 1 (portal) + 0 (ext) + 0 (queue) + 0 (branches>3) = 4` (`Standard`).
