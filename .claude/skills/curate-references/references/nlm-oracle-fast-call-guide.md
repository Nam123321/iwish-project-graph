# NLM Oracle Fast-Call Guide (`references/nlm-oracle-fast-call-guide.md`)

> [!IMPORTANT]
> **Plane A Fast-Call Mandate:** Do NOT waste agent turns scanning `<appDataDir>/mcp/notebooklm-mcp/*.json` schemas or calling `notebook_list` to guess IDs.
> Follow this **Zero-Guesswork 3-Step Protocol** to resolve queries in `<15ms` locally and dispatch the exact MCP tool call in 1 turn with zero schema trial-and-error.

---

## 1. Zero-Guesswork 3-Step Fast-Call Protocol

```
+-----------------------------------------------------------------------------------------+
| STEP 1: <15ms Plane B Pre-Flight & Gating                                               |
| Call iwish_reference_slice(...) or consult_knowledge_pack(...)                             |
| -> Checks Local SQLite FTS5 (<20ms) + Synthesis Cache (syntheses/*.md) + Tri-Source Hubs|
| -> Returns oracle_invocation_hint + should_query_live_notebooklm                        |
+--------------------------------------------+--------------------------------------------+
                                             |
                     +-----------------------+-----------------------+
                     | confidence >= 0.75 OR | confidence < 0.75 AND |
                     | Synthesis Cache HIT   | MCP Enabled & Needed  |
                     +-----------------------+-----------------------+
                     |                                               |
                     v                                               v
        +-------------------------+             +-----------------------------------------+
        | DONE: Offline Synthesis |             | STEP 2: 1-Look MCP Tool Dispatch        |
        | Immediate local answer  |             | Use oracle_invocation_hint arguments    |
        | live_nlm_needed: false  |             | Dispatch exact MCP Tool (sync/async)    |
        +-------------------------+             +--------------------+--------------------+
                                                                     |
                                                                     v
                                                +-----------------------------------------+
                                                | STEP 3: Write-Through Synthesis Cache   |
                                                | Save response with S1..S5 provenance to |
                                                | specs/library/notebooks/syntheses/      |
                                                +-----------------------------------------+
```

### Step 1: `<15ms` Plane B Pre-Flight & Gating Check
Before invoking any external or MCP tool, Plane A agents query Plane B:
```python
res = consult_knowledge_pack(
    pack_id_or_topic="ai-and-agent-ops",  # or specific topic / lens
    query="paged attention kv cache memory bound",
    confidence=0.50,                      # current agent confidence
    compare_project_hubs=True             # cross-checks ARCHITECTURE, PRODUCT, DATA_AND_API
)
```
**Gate Decision:**
- If `res["should_query_live_notebooklm"] is False` (e.g. FTS5 exact hit, cache hit, or confidence >= 0.75):
  Use `res["fts5_results"]` or `res["cached_synthesis"]` directly. **0 MCP turns, 0 token waste.**
- If `res["should_query_live_notebooklm"] is True`:
  Extract `res["oracle_invocation_hint"]` and proceed directly to **Step 2**.

---

## 2. 1-Look MCP Tool Dispatch Table (`Zero Schema Guesswork`)

All `notebooklm-mcp` tools are lazy-loaded. Use this table directly—do not inspect tool definition schemas:

| Scenario / Vault Size | Recommended MCP Tool | Server Name | Exact Parameter Contract | Failure Avoidance / Crucial Notes |
| :--- | :--- | :--- | :--- | :--- |
| **Small / Medium Vault (`<= 150` sources)**<br>e.g., `Book 4` (63 srcs), `0c75f258` (97 srcs), `NB-T1` / `NB-T2` | `notebook_query` | `notebooklm-mcp` | `{"notebook_id": "<resolved_id>", "query": "<4D_query>", "conversation_id": null, "source_ids": null, "timeout": 120.0}` | **CRITICAL WARNING:** NEVER call `research_start` when querying curated vaults! `research_start` runs web crawler searches and ignores existing sources. |
| **Mega Vault (`150–600` sources)**<br>e.g., `Book 5` (600 srcs), `Book 6` (586 srcs), `NB-T3_MEGA_VAULT` | `notebook_query_start`<br>followed by<br>`notebook_query_status` | `notebooklm-mcp` | **Start:** `{"notebook_id": "<resolved_id>", "query": "<4D_query>", "conversation_id": null, "source_ids": null}`<br>**Status:** `{"task_id": "<task_id>"}` | **Anti-Timeout Pattern:** Synchronous `notebook_query` times out over SSE on vaults >= 150 sources. Always use async start + status polling. |
| **Multi-Notebook Triangulation**<br>(cross-check 2–3 vaults, e.g. Book 5 + Book 6) | `cross_notebook_query` | `notebooklm-mcp` | `{"query": "<4D_query>", "notebook_names": "<id_1>,<id_2>", "tags": null, "all": false}` | **Strictly forbid `"all": true`:** Passing `all: true` queries all registered vaults, triggering severe rate limits and context saturation. |
| **Raw Source Document Export**<br>(extract original text of 1 paper/book) | `source_get_content` | `notebooklm-mcp` | `{"source_id": "<source_uuid>"}` | Ultra-fast (`<2s`), deterministic text retrieval, consumes **0 LLM inference tokens**. |
| **Authentication Error (`401 Unauthorized`)** | Shell Terminal | `host` | Run `nlm login` in shell | If terminal CLI fails, fallback to `save_auth_tokens` with refreshed browser cookies as last resort. |

### Exact MCP Tool Invocation Snippets

#### 1. Small/Medium Synchronous Query (`<= 150` sources)
```json
{
  "ServerName": "notebooklm-mcp",
  "ToolName": "notebook_query",
  "Arguments": {
    "notebook_id": "<resolved_notebook_id>",
    "query": "<4D_query_string>",
    "conversation_id": null,
    "source_ids": null,
    "timeout": 120.0
  }
}
```

#### 2. Mega Vault Asynchronous Query (`150–600` sources)
```json
// Turn 1: Start Async Task
{
  "ServerName": "notebooklm-mcp",
  "ToolName": "notebook_query_start",
  "Arguments": {
    "notebook_id": "<resolved_notebook_id>",
    "query": "<4D_query_string>",
    "conversation_id": null,
    "source_ids": null
  }
}

// Turn 2: Check Task Status until "COMPLETED"
{
  "ServerName": "notebooklm-mcp",
  "ToolName": "notebook_query_status",
  "Arguments": {
    "task_id": "<task_id_from_turn_1>"
  }
}
```

#### 3. Cross-Notebook Query (2–3 Specific Notebooks)
```json
{
  "ServerName": "notebooklm-mcp",
  "ToolName": "cross_notebook_query",
  "Arguments": {
    "query": "<4D_query_string>",
    "notebook_names": "book-5-mlsd-data-science,book-6-llmops-ai-engineering",
    "tags": null,
    "all": false
  }
}
```

---

## 3. 4D Query Skeleton & Write-Through Synthesis Cache

### The 4D Query Formulation Skeleton
Never send single-line or vague questions to NotebookLM. Formulate queries covering all 4 dimensions:

```text
[DIMENSION 1: Project Hub Constraints]
Context from specs/ARCHITECTURE.md and specs/PRODUCT.md: <State target latency, RPS, memory bounds, or tenant isolation requirements>.

[DIMENSION 2: Candidate Architectures / Options]
We are evaluating between: (Option A) vs (Option B) vs (Option C).

[DIMENSION 3: Quantitative Thresholds & Failure Modes]
What are the empirical capacity limits, degradation modes, edge cases, and memory/compute formulas for these approaches?

[DIMENSION 4: Source Citations & Provenance]
Cite specific source papers, textbook chapter numbers, benchmark tables, and authors present in the notebook.
```

### Write-Through Synthesis Cache Contract
Whenever a live NotebookLM query completes, write the distilled findings into `specs/library/notebooks/syntheses/<topic-slug>.md` to prevent duplicate future queries:

```markdown
---
synthesis_id: <topic-slug>
source_notebook: <logical_notebook_name>
cached_at: <ISO-8601-Timestamp>
provenance_tier: S1..S5
anchors:
  - '[@lib:notebook-<topic-slug>]'
---

# Knowledge Synthesis: <Topic Title>

## 1. Core Architectural Takeaways
...

## 2. Quantitative Formulas & Thresholds
...

## 3. Provenance & Citation Ledger
| Citation ID | Source Title / Chapter | Confidence | Provenance Tier |
| :--- | :--- | :--- | :--- |
| S1 | <Paper Title / Author> | 0.95 | S1_OFFICIAL |
```

---

## 4. Dynamic Topic-to-Notebook ID Resolution

To keep the repository **100% free of hardcoded personal UUIDs**, notebooks are mapped dynamically:

1. **Machine-Local Mapping:** Stored in `~/.iwish/packs/knowledge-registry.yaml`:
   ```yaml
   notebook_mappings:
     book-4-system-design: "<user-private-uuid-1>"
     book-5-mlsd-data-science: "<user-private-uuid-2>"
     book-6-llmops-ai-engineering: "<user-private-uuid-3>"
     ai-market-and-pricing-2026: "<user-private-uuid-4>"
   ```
2. **Plane B Resolution:** `consult_knowledge_pack` automatically checks `~/.iwish/packs/knowledge-registry.yaml`. If present, it injects the real UUID into `oracle_invocation_hint["notebook_id"]`.
3. **Graceful Fallback:** If unmapped, `oracle_invocation_hint["notebook_id"]` provides the logical slug (e.g. `book-6-llmops-ai-engineering`) which can be queried via `cross_notebook_query(notebook_names=...)` or mapped via `notebook_list`.
