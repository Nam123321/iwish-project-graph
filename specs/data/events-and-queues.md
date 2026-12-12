---
id: "spoke:events-and-queues"
type: "spoke"
hub: "DATA_AND_API.md"
status: "ACTIVE"
summary: "Async Domain Events, Transactional Outbox, Partitioning Keys, Idempotent Consumers, Retry Backoff & DLQ Topologies"
applies_when: "Designing background jobs, domain events, webhooks, async indexing pipelines, or outbox workers"
tags: ["data", "events", "queues", "outbox", "dlq", "idempotency"]
links_to:
  - "[@hub:DATA]"
---
# 📨 Domain Events, Queues & Outbox Topology (`[@spoke:events-and-queues]`)

> **Authoring Invariants (`data-contract`):**
> - Every async cross-domain side effect MUST commit atomically via a **Transactional Outbox (`outbox_events`)** in the same DB transaction as the aggregate write.
> - Every consumer MUST enforce an **Idempotent Deduplication Key** (`(tenant_id, event_id)`), per-tenant concurrency partitioning, exponential backoff with jitter, and a named `<topic>.dlq` **Dead-Letter Queue** with replay runbook.

## 1. Event & Queue Catalog
| Event / Queue Topic | Producer | Consumer | Delivery Guarantee & Idempotency Key | Retry / DLQ Policy |
| :--- | :--- | :--- | :--- | :--- |
| `[@event:spec.synced]` | Emitted when `iwish sync` updates index shards | `sync_engine` |
