---
id: "spoke:privacy-and-audit-trace"
type: "spoke"
hub: "SECURITY_AND_OPS.md"
status: "ACTIVE"
summary: "4-Tier Product PII Classification, Application-Boundary Masking, GDPR/RTBF Lifecycle & Immutable OpenTelemetry Audit Trail"
applies_when: "Handling user PII/secrets in product APIs/DBs, emitting audit logs, implementing GDPR erasure, or instrumenting OpenTelemetry spans"
tags: ["security", "privacy", "pii", "audit", "tracing", "gdpr"]
links_to:
  - "[@hub:SECURITY]"
  - "[@spoke:access-control-policy]"
---
# 🔒 Privacy, PII Protection & Immutable Audit Trace Contract (`[@spoke:privacy-and-audit-trace]`)

> **Product-Plane Privacy & Audit Boundary:** Governs runtime data protection, PII scrubbing, and audit traceability inside `iwish-project-graph` (`cli` (`AppShell`), `mcp` (`AppShell`)) across API gateways, background workers, telemetry pipelines, and storage layers.

## 1. 4-Tier Product Data Sensitivity & PII Masking Policy
| Sensitivity Tier | Representative Product Fields | Storage, Logging & Telemetry Enforcement |
| :--- | :--- | :--- |
| **`PUBLIC`** | Public marketing copy, documentation slugs, plan names | Cacheable at CDN/edge; standard structured request logging allowed |
| **`INTERNAL`** | Workspace settings, non-PII resource IDs, operational counters | Authenticated session + fail-closed `tenant_id` RLS required |
| **`CONFIDENTIAL_PII`** | User emails, phone numbers, full names, IP addresses, billing details | Encrypted at rest; HMAC-SHA256 hashed or masked (`u***@domain.com`, `/24` IPv4 truncation) before application logs, analytics, or OpenTelemetry span attributes; covered by GDPR export & RTBF erasure |
| **`RESTRICTED_SECRET`** | User API keys, OAuth refresh tokens, webhook signing secrets, BYOK LLM keys | Envelope-encrypted (`KMS` / AES-256-GCM) or write-only secret vault; never returned in plaintext GET responses or serialized into error payloads |

## 2. Immutable Audit Trail & OpenTelemetry Correlation Schema
- **Core Event Envelope:** Structured JSONL audit events recording `timestamp`, `actor_id`, `action`, `target_resource`, `correlation_id`, and `outcome`.
- **Mandatory Mutating Action Coverage:** Every authentication event, RBAC/PBAC role change, ACL update, API key/secret rotation, billing plan mutation, admin impersonation action, and destructive delete MUST write an append-only audit record (`tenant_id`, `actor_id`, `impersonator_id`, `portal_id`, `action`, `resource_type`, `resource_id`, `before_redacted_diff`, `after_redacted_diff`, `trace_id`, `ip_subnet`, `outcome`) within the same transaction or durable outbox.
- **GDPR Right-to-Be-Forgotten (`RTBF`) vs. Audit Integrity:** Cryptographically shred or pseudonymize `CONFIDENTIAL_PII` actor profiles on verified RTBF requests while preserving non-PII immutable security audit hashes for compliance retention.
