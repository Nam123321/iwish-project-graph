# Reference: 6-Layer AI Inference, Hybrid RAG, Agent Harness, NL2SQL & FinOps Rubric

## 1. Layer 1 — Model Routing, Serving & Prompt Caching

| Dimension | Baseline Contract | Failure Mode to Prevent |
| :--- | :--- | :--- |
| **Tiered Routing Cascade** | Route deterministic classification/extraction to fast/low-cost tier, synthesis/coding to standard tier, and high-ambiguity planning/auditing to frontier reasoning tier. | Sending every lightweight classification or heartbeat request to the most expensive frontier model. |
| **Prompt-Cache Prefix Stability** | Keep static system instructions, tool schemas, and frozen reference blocks in an immutable prefix; place dynamic per-request variables strictly at the suffix. | Inserting volatile timestamps, random IDs, or shuffled tool lists at the top of the prompt, destroying KV/prompt cache hit rates. |
| **Self-Hosted Serving (`vLLM` / `SGLang`)** | Specify GPU VRAM sizing, PagedAttention KV-cache budget, continuous batching limits, quantized weight format (FP8/AWQ), and speculative decoding where latency-sensitive. | Provisioning dedicated GPUs without break-even utilization math against serverless API pricing. |
| **Graceful Degradation** | Define explicit timeout budgets, exponential backoff with jitter, provider fallback chain, and non-AI fallback behavior for Tier-0 user flows. | Cascading provider outages locking worker pools or causing silent infinite retries. |

---

## 2. Layer 2 — Hybrid RAG, GraphRAG & Tenant-Safe Retrieval

1. **Hybrid Retrieval Floor:** Combine dense embeddings with lexical BM25/FTS5 search via Reciprocal Rank Fusion (`RRF`), followed by a bounded cross-encoder or lightweight reranker when precision@5 lags.
2. **Pre-Filter Tenant & ACL Isolation (Non-Negotiable):** Apply `tenant_id`, workspace scope, and document RBAC filters **inside the retrieval query** before top-k scoring—never post-filter an unfiltered vector scan (which leaks existence and degrades recall).
3. **Chunking & Provenance:** Preserve structural boundaries (Markdown H2/H3, AST symbols, table headers), attach immutable source URIs + byte/line offsets + freshness timestamps, and reject uncited factual claims in grounded QA flows.
4. **GraphRAG Triage:** Adopt entity-relation graph traversal ONLY when queries require multi-hop synthesis across disjoint documents and flat hybrid RAG fails empirically on a golden query set.

---

## 3. Layer 3 — Agentic Harness & Bounded Tool Loops

- **Triple-Bounded Execution Loops:** Every autonomous agent loop MUST specify `max_iterations`, `stall_streak_limit` (identical error or zero-progress turns), and `max_cost_usd` / `max_tokens` hard breakers.
- **Tool Contract Hygiene:** Enforce strict JSON Schema inputs, explicit `readOnlyHint` / `destructiveHint` / `idempotentHint` annotations, deterministic dry-run previews for mutating tools, and compact structured tool outputs (`<= 2–4KB` summarized slices rather than raw megabyte dumps).
- **Context Engineering & Compaction:** Prefer progressive disclosure (load schemas/references on demand) and explicit milestone compaction over unbounded append-only chat transcripts.
- **Human-in-the-Loop (HITL) Checkpoints:** Require explicit user confirmation before external side effects (billing, emails, production DB mutations, destructive deletions).

---

## 4. Layer 4 — Prompt Engineering, Structured Outputs & NL2SQL Guardrails

- **Prompt Versioning & Regression:** Store production system prompts as versioned artifacts tied to eval suites; never silently hot-edit prompts without baseline vs candidate regression diffs.
- **Schema-Constrained Outputs:** Use native structured outputs / JSON Schema grammar decoding paired with server-side validation and bounded repair retries (`<= 2`).
- **NL2SQL / Text-to-SQL Safety Stack:**
  1. Bind generation to a curated **Semantic Layer / Schema-Linking Allowlist** (approved views/tables/columns only).
  2. Parse generated SQL via an AST parser enforcing `SELECT`-only, mandatory tenant predicates, explicit `LIMIT` ceiling, and statement timeout.
  3. Execute exclusively under a least-privilege **read-only DB role** with query-plan cost limits.
- **IDPI (Indirect Prompt Injection) Boundary:** Wrap retrieved docs, web content, and external MCP responses in explicit untrusted-data delimiters; never allow untrusted data to override system policies or trigger privileged tools without verification.

---

## 5. Layer 5 — Fine-Tuning, Distillation & Adaptation Ladder

Follow this strict evidence-gated progression (justify every step up with offline eval failure analysis):
1. **Stage 1 — Prompt Engineering + Structured Outputs:** Fix instruction clarity, few-shot exemplars, and output schema constraints first.
2. **Stage 2 — Retrieval & Context Engineering:** Add Hybrid RAG, dynamic tool routing, or domain lenses when errors stem from missing knowledge rather than capability.
3. **Stage 3 — Distillation / LoRA / Preference Tuning (DPO/GRPO):** Pursue only when `>= 500–2,000` curated golden/production traces prove either (a) consistent style/format/domain-reasoning errors despite optimal context, or (b) high-volume cost/latency savings from distilling a frontier teacher into a smaller student model.
4. **Stage 4 — Continual Eval & Rollback:** Keep a frozen holdout benchmark + safety red-team set; block model promotion if safety or core task accuracy regresses.

---

## 6. Layer 6 — LLM FinOps, Latency & Eval Telemetry

- **Unit Economics Formula:** Track `cost_per_successful_task = (input_tokens * p_in * (1 - cache_hit_discount) + output_tokens * p_out + tool_api_cost) / task_success_rate` by tenant, feature, and model tier.
- **RAG & Agent Eval Triad:**
  - *Retrieval:* Recall@k, MRR, Context Precision/Relevance.
  - *Generation:* Faithfulness / Groundedness (zero hallucinated citations), Schema Validity Rate, Answer Relevance.
  - *Agentic:* Task Completion Rate, Tool-Call Error Rate, Mean Steps to Resolution, Token/Cost per Completed Task.
- **Observability & Privacy:** Emit OpenTelemetry GenAI semantic conventions (`gen_ai.system`, `gen_ai.request.model`, `gen_ai.usage.*`, latency, cache hits) while redacting PII/secrets before trace export.
