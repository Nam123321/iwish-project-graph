# NLM Oracle Fast-Call Guide (`book-4-distributed-systems`)

> [!IMPORTANT]
> This guide is a zero-guesswork, zero-schema-inspection operational reference for calling `notebooklm-mcp` tools when investigating deep distributed systems architecture questions.
> **Default Rule:** Always query local SQLite FTS5 (`systems-architecture` — covering `system-design-primer`, `ddia-systems.md`, `release-it.md`) first (< 20ms). Consult the live NotebookLM Oracle **ONLY when Complexity Score $\text{CS} \ge 7$ AND local retrieval confidence $< 0.75$**.

---

## 1. One-Look Dispatch Table (`1-Look Dispatch`)

Do NOT read the MCP tool JSON schemas at runtime. Call tools directly according to this dispatch table:

| Scenario / Goal | Target Tool | Mandatory Tool Parameters | Critical Flags & Notes |
| :--- | :--- | :--- | :--- |
| **Query Medium Vault** (`<= 150` sources, e.g. `Book 4` with `63` sources) | `notebook_query` | `{"notebook_id": "<resolved_id>", "query": "<4D_prompt>", "conversation_id": null, "source_ids": null, "timeout": 120.0}` | **Synchronous lookup**. Always pass `timeout: 120.0`. **NEVER** call `research_start` (it triggers web search instead of notebook query!). |
| **Query Large Vault** (`150–600` sources, e.g. `Book 5`, `Book 6`) | `notebook_query_start` $\rightarrow$ `notebook_query_status` | Step 1: `notebook_query_start({"notebook_id": "<resolved_id>", "query": "<4D_prompt>"})`<br>Step 2: Poll `notebook_query_status({"task_id": "<task_id>"})` | **Asynchronous execution**. Prevents SSE connection timeout on massive collections. |
| **Cross-Vault Comparison** (e.g. `Book 4` + `Book 5`) | `cross_notebook_query` | `{"query": "<4D_prompt>", "notebook_names": "<id_1>,<id_2>", "tags": null, "all": false}` | **Strictly keep `all: false`** to avoid rate-limiting across all personal notebooks. |
| **Raw Source Retrieval** (`NB-T1` direct extraction) | `source_get_content` | `{"source_id": "<source_uuid>"}` | Sub-2s raw document fetch without LLM inference overhead. |
| **Authentication Recovery** (`401 Unauthorized`) | Shell execution | `./bin/nlm login` or `nlm login` in terminal | If session expired, instruct user to authenticate via CLI. Do not loop. |

---

## 2. Dynamic Domain-to-Notebook ID Resolution

To prevent personal Google account UUID leakage into version-controlled git repositories:
1. Skills and agents specify only the logical `domain_topic: "book-4-distributed-systems"`.
2. Plane B (`iwish_reference_slice` or `consult_knowledge_pack()`) automatically resolves `domain_topic` against `~/.iwish/packs/knowledge-registry.yaml` on the user's host machine.
3. If MCP is enabled and notebook is accessible, Plane B returns `oracle_invocation_hint`:
   ```json
   {
     "live_nlm_needed": true,
     "domain_topic": "book-4-distributed-systems",
     "resolved_notebook_id": "nb_dist_sys_2026_vault_uuid",
     "call_mode": "sync",
     "recommended_tool": "notebook_query"
   }
   ```
4. Agent calls `notebook_query` directly using the returned `resolved_notebook_id`.

---

## 3. Four-Dimensional (4D) Query Skeleton

When dispatching a query to the NotebookLM Oracle, format the prompt using this strict 4-dimension template to maximize signal and ground answers in empirical system design literature:

```markdown
[PROJECT REALITY & CONSTRAINTS]
Our project operates in domain: <domain from specs/PRODUCT.md>.
Current architecture constraints from specs/ARCHITECTURE.md:
- Target throughput: <QPS baseline>
- SLA requirements: p95 < <N>ms, availability >= 99.9%
- Active persistence: <PostgreSQL / SQLite / DynamoDB>

[OPTIONS UNDER CONSIDERATION]
We are evaluating the following architectural trade-offs:
- Option 1: <e.g., Redis Write-Through with TTL>
- Option 2: <e.g., Transactional Outbox + Debezium CDC to Kafka>
- Option 3: <e.g., Eventual consistency with Saga compensations>

[QUANTITATIVE THRESHOLDS & FAILURE MODES]
What are the empirical breaking points and known failure modes for these options under:
- Network partitions and split-brain scenarios
- Write skew and lost update concurrency anomalies
- Cold start spikes and queue backpressure saturation

[GROUNDING & SOURCE CITATION REQUEST]
Provide quantitative comparisons, concrete configuration invariants, and cite specific book chapter/source titles from this notebook.
```

---

## 4. Write-Through Synthesis Caching

When a live query completes:
1. Synthesize findings into a concise markdown summary.
2. Save to `specs/library/notebooks/syntheses/book-4-distributed-systems-<topic>.md`.
3. Include explicit provenance anchors (`[@insight:NLM-DIST-SYS-*]`).
4. Subsequent agent queries for this topic will hit local cache in $< 10\text{ms}$ without invoking external MCP endpoints.
