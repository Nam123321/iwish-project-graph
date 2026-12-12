---
id: "spoke:rag-and-graph-topology"
type: "spoke"
hub: "AI_AND_AGENTS.md"
status: "ACTIVE"
summary: "Product Ingestion, Semantic Chunking, Hybrid Lexical/Vector/Graph Retrieval, Reranking, Graceful Fallback & Tenant Isolation"
applies_when: "Building product search, RAG ingestion, vector indexes, property-graph traversal, or grounded citation verification"
tags: ["ai", "rag", "search", "embeddings", "graph", "isolation"]
links_to:
  - "[@hub:AI]"
  - "[@spoke:model-routing-policy]"
  - "[@spoke:access-control-policy]"
---
# 🕸️ Hybrid RAG & Knowledge Graph Topology (`[@spoke:rag-and-graph-topology]`)

> **Product-Plane Domain Purity:** This spoke specifies the **target product's** runtime ingestion, vector/lexical/graph retrieval, and tenant isolation architecture for `iwish-project-graph` (`Rust 1.82+, SQLite WAL + FTS5, Tree-sitter, MCP 2026 (STDIO)`)—never developer CLI/IDE internals.

## 1. Ingestion, Semantic Chunking & Idempotent Indexing Pipeline
1. **Input Sanitization & MIME Verification:** Validate document size ceilings, magic bytes, and UTF-8 normalization before parsing; strip executable payloads (`<script>`, macros) and scan untrusted documents for Indirect Prompt Injection (`IDPI`) markers.
2. **Structure-Aware Chunking:** Split documents along semantic heading, table, and paragraph boundaries (`chunk_tokens`, `overlap_tokens`) while preserving `document_id`, `section_path`, `version`, and `acl_scope_id` metadata on every chunk.
3. **Content-Addressed Idempotency:** Compute `SHA-256(tenant_id + document_id + version + chunk_index)` so re-indexing or worker retries upsert deterministically without duplicate vector/graph nodes.
4. **Dual Store Synchronization:** Persist canonical metadata in the primary relational store (`OWNS`) and project embeddings / entity-relation triples asynchronously via transactional outbox workers with DLQ replay.

## 2. Hybrid Retrieval, Reranking & Fail-Closed Tenant Isolation Invariants
1. **Mandatory Pre-Filter Tenant & ACL Isolation (Fail-Closed):**
   - Every lexical (`BM25` / `tsvector`), dense vector (`ANN`), and property-graph query **MUST** apply `tenant_id` and caller `acl_principals` as a **mandatory pre-filter** before scoring or graph hop expansion.
   - Queries missing a verified `tenant_id` context MUST fail closed (`0` results + security audit event)—never fall back to global un-scoped search.
2. **Reciprocal Rank Fusion (`RRF`) & Cross-Encoder Reranking:**
   - Fuse top-`K` lexical matches and top-`K` dense/graph candidates via `RRF`, apply cross-encoder reranking within the latency budget defined in `specs/ai/model-routing-policy.yaml`, and drop chunks below minimum relevance threshold.
3. **Citation Grounding & Graceful Degradation:**
   - Every synthesized claim MUST cite `>= 1` retrieved `chunk_id` + `document_id` accessible to the caller; when retrieval confidence falls below threshold, abstain explicitly rather than fabricating answers.
   - If the embedding API or vector/graph store experiences timeout or outage, degrade automatically to tenant-scoped lexical full-text search (`degraded_retrieval_mode: lexical_only`) within SLO.
