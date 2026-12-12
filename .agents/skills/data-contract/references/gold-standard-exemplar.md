# Gold-Standard Exemplar — `data-contract` (Multi-Tenant DDR, Full Columns, CRUD Lifecycle & Outbox/DLQ)

> **Purpose:** Demonstrates enterprise-grade Hub #4 spoke authoring across all 4 required artifacts (`specs/data/domain-ontology.yaml`, `specs/data/entities-and-ddr.md`, `specs/data/api-contracts.md`, and `specs/data/events-and-queues.md`) with zero 4-field stubs and zero framework CLI self-references.

---

## 1. Bounded Context Ontology (`specs/data/domain-ontology.yaml`)

```yaml
schema_version: "2.0"
id: "spoke:domain-ontology"
hub: "DATA_AND_API.md"
status: "ACTIVE"
summary: "Bounded Contexts, Stateful Epic Ownership, Ubiquitous Language & Cross-Domain Event Seams"
applies_when: "Naming entities, checking bounded-context isolation, or auditing cross-epic mutations"
bounded_contexts:
  - context_id: "identity_and_tenancy"
    owning_epics: ["[@epic:EPIC-01]"]
    aggregate_roots: ["[@entity:Tenant]", "[@entity:User]", "[@entity:WorkspaceMembership]"]
    published_events: ["identity.member.invited.v1", "identity.role.updated.v1"]
    consumed_contracts: []
  - context_id: "knowledge_workspace"
    owning_epics: ["[@epic:EPIC-02]"]
    aggregate_roots: ["[@entity:KnowledgeSpace]", "[@entity:KnowledgeDocument]", "[@entity:DocumentChunk]"]
    published_events: ["knowledge.document.published.v1", "knowledge.document.archived.v1"]
    consumed_contracts: ["identity_and_tenancy:verifyMembershipScope"]
  - context_id: "billing_and_metering"
    owning_epics: ["[@epic:EPIC-06]"]
    aggregate_roots: ["[@entity:TenantSubscription]", "[@entity:CreditLedgerEntry]"]
    published_events: ["billing.quota.threshold_reached.v1"]
    consumed_contracts: ["identity_and_tenancy:getTenantPlanContext"]
ubiquitous_language:
  - term: "KnowledgeDocument"
    context_id: "knowledge_workspace"
    definition: "Versioned, tenant-isolated wiki or uploaded source document governed by space ACLs and indexed asynchronously into DocumentChunk vectors."
  - term: "CreditLedgerEntry"
    context_id: "billing_and_metering"
    definition: "Immutable append-only double-entry debit/credit row tracking AI token and workflow execution consumption per tenant."
```

---

## 2. Full-Column Entity & DDR Specification (`specs/data/entities-and-ddr.md`)

```markdown
## 1. Entity Catalog & DDR Ownership Matrix (`[@entity:*]`)
| Entity Anchor | Bounded Context | Classification | Owning Epic (`OWNS`) | Mutating Epics (`MUTATES`) | Isolation / RLS Policy |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `[@entity:KnowledgeDocument]` | `knowledge_workspace` | `CONFIDENTIAL_PII` | `[@epic:EPIC-02]` | `[@epic:EPIC-02]` (direct), `[@epic:EPIC-04]` (via `knowledge.document.published.v1`) | `FORCE ROW LEVEL SECURITY` on `tenant_id` + Space ACL |
| `[@entity:CreditLedgerEntry]` | `billing_and_metering` | `INTERNAL` | `[@epic:EPIC-06]` | `[@epic:EPIC-06]` (via `billingService.recordUsage` outbox consumer) | `FORCE ROW LEVEL SECURITY` on `tenant_id`; append-only (`NO UPDATE/DELETE`) |

## 2. Detailed Entity Specifications

### `[@entity:KnowledgeDocument]` (`@@map("knowledge_documents")`, Owner: `[@epic:EPIC-02]`)
| Field (`@map`) | SQL / ORM Type | Nullability & Default | PII Tier | Constraints & Cross-Domain Scalar Ref |
| :--- | :--- | :--- | :---: | :--- |
| `id` (`id`) | `UUID` (`@id`) | `NOT NULL`, `uuidv7()` | `INTERNAL` | Primary Key (`pk_knowledge_documents`) |
| `tenantId` (`tenant_id`) | `UUID` | `NOT NULL` | `INTERNAL` | Loose scalar ref to `Tenant.id`; `FORCE RLS` partition key |
| `spaceId` (`space_id`) | `UUID` | `NOT NULL` | `INTERNAL` | Same-context FK -> `knowledge_spaces(id) ON DELETE RESTRICT` |
| `authorUserId` (`author_user_id`) | `UUID` | `NOT NULL` | `INTERNAL` | Loose scalar ref to `User.id` (no cross-domain Prisma `@relation`) |
| `slug` (`slug`) | `VARCHAR(160)` | `NOT NULL` | `INTERNAL` | Partial unique per `(tenant_id, space_id, slug) WHERE deleted_at IS NULL` |
| `title` (`title`) | `VARCHAR(280)` | `NOT NULL` | `CONFIDENTIAL_PII` | Non-empty trimmed check (`char_length(trim(title)) >= 1`) |
| `contentMarkdown` (`content_markdown`) | `TEXT` | `NOT NULL`, `''` | `CONFIDENTIAL_PII` | Encrypted at rest; PII-scrubbed prior to embedding |
| `metadataJson` (`metadata_json`) | `JSONB` | `NOT NULL`, `'{}'` | `INTERNAL` | Validated by `DocumentMetadataSchema` (blocks `javascript:` URLs) |
| `status` (`status`) | `DocumentStatus` | `NOT NULL`, `'DRAFT'` | `INTERNAL` | Enum: `DRAFT \| PUBLISHED \| ARCHIVED` |
| `version` (`version`) | `INTEGER` | `NOT NULL`, `1` | `INTERNAL` | Optimistic CAS counter (`version = version + 1` on `PATCH`) |
| `createdAt` (`created_at`) | `TIMESTAMPTZ` | `NOT NULL`, `NOW()` | `INTERNAL` | Immutable creation timestamp |
| `updatedAt` (`updated_at`) | `TIMESTAMPTZ` | `NOT NULL`, `NOW()` | `INTERNAL` | Auto-updated on mutation |
| `deletedAt` (`deleted_at`) | `TIMESTAMPTZ` | `NULL` | `INTERNAL` | Soft-delete tombstone |

- **Indexes & Uniqueness:**
  - `uq_knowledge_documents_tenant_space_slug` UNIQUE `(tenant_id, space_id, slug) WHERE deleted_at IS NULL`
  - `idx_knowledge_documents_tenant_status_updated` `(tenant_id, status, updated_at DESC)`
  - `idx_knowledge_documents_tenant_author` `(tenant_id, author_user_id)`
- **Fail-Closed RLS Invariant:** `ENABLE` + `FORCE ROW LEVEL SECURITY` using `NULLIF(current_setting('app.current_tenant_id', true), '')::uuid = tenant_id` (returns `0` rows when session variable is unset).
```

---

## 3. Full Read+Write CRUD Lifecycle API (`specs/data/api-contracts.md`)

```markdown
| API Anchor | Method & Path | Auth / Scope | Client SDK Binding | Idempotent | Owning Story / Epic |
| :--- | :--- | :--- | :--- | :---: | :--- |
| `[@api:GET-knowledge-documents]` | `GET /api/v1/spaces/:spaceId/documents` | `BEARER + tenant:doc:read` | `apiClient.documents.list(spaceId, { cursor, limit, status })` | `true` | `[@epic:EPIC-02]` |
| `[@api:GET-knowledge-document-by-id]` | `GET /api/v1/spaces/:spaceId/documents/:id` | `BEARER + tenant:doc:read` | `apiClient.documents.getById(spaceId, id)` | `true` | `[@epic:EPIC-02]` |
| `[@api:POST-knowledge-documents]` | `POST /api/v1/spaces/:spaceId/documents` | `BEARER + tenant:doc:write` | `apiClient.documents.create(spaceId, dto, idempotencyKey)` | `Idempotency-Key` (`24h` TTL) | `[@epic:EPIC-02]` |
| `[@api:PATCH-knowledge-document]` | `PATCH /api/v1/spaces/:spaceId/documents/:id` | `BEARER + tenant:doc:write` | `apiClient.documents.update(spaceId, id, { ...dto, version })` | CAS `version` (`409` on conflict) | `[@epic:EPIC-02]` |
| `[@api:DELETE-knowledge-document]` | `DELETE /api/v1/spaces/:spaceId/documents/:id` | `BEARER + tenant:doc:delete` | `apiClient.documents.archive(spaceId, id)` | `true` (`204`, soft-delete) | `[@epic:EPIC-02]` |

- **Pagination & Error Envelope:** Cursor envelope `{ items: DocumentDTO[], next_cursor: string | null, has_more: boolean }`; deterministic error codes `400 VALIDATION_ERROR`, `401 UNAUTHENTICATED`, `403 FORBIDDEN_TENANT_OR_PBAC`, `404 NOT_FOUND`, `409 STATE_VERSION_OR_IDEMPOTENCY_CONFLICT`, `422 UNSAFE_MARKDOWN_URI`, `429 RATE_LIMIT_EXCEEDED` (`Retry-After`).
```

---

## 4. Transactional Outbox & DLQ Topology (`specs/data/events-and-queues.md`)

```markdown
| Event / Queue Topic | Producer | Consumer | Delivery Guarantee | Retry / DLQ Policy |
| :--- | :--- | :--- | :--- | :--- |
| `knowledge.document.published.v1` | `[@epic:EPIC-02]` (`DocumentService` via `outbox_events`) | `[@epic:EPIC-03]` (`HybridChunkIndexerWorker`) | At-least-once Transactional Outbox; dedup key `(tenant_id, event_id, doc_version)` | `5` attempts (`1s, 5s, 25s, 125s, 600s` + jitter) -> `knowledge.document.published.v1.dlq` |
| `billing.usage.recorded.v1` | `[@epic:EPIC-04]` (`AgentRunCoordinator` via `outbox_events`) | `[@epic:EPIC-06]` (`CreditLedgerProjector`) | At-least-once Transactional Outbox; unique ledger key `(tenant_id, run_id, step_seq)` | `6` attempts exponential backoff -> `billing.usage.recorded.v1.dlq` + FinOps pager alert |
```
