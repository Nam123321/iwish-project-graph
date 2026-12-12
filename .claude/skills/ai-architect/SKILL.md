---
name: ai-architect
version: "2.10.0"
category: architecture
aliases:
  - ai-ops
  - llm-architect
  - rag-architect
  - llmops
  - finetuning
  - prompt-engineering
  - agent-harness
  - agent-loop
description: "Authors Hub #5 AI inference planes, hybrid RAG pipelines, agentic loops, fine-tuning, and LLM FinOps into specs/AI_AND_AGENTS.md. Use when architecting LLM features or evals. For macro systems use architect; for MCP servers use mcp-architect."
use_when:
  - "Designing or auditing a product's AI/LLM inference plane, multi-model routing, prompt caching, hybrid/GraphRAG retrieval, NL2SQL guardrails, agentic harness loops, fine-tuning vs prompt engineering trade-offs, or LLM FinOps budgets"
  - "Authoring or updating Hub #5 (`specs/AI_AND_AGENTS.md`) and Hub #5 domain spokes (`specs/ai/*`) with verifiable latency, recall, safety, and unit-cost SLOs"
do_not_use_when:
  - "Designing macro system topology, datastores, or Little's Law capacity phasing across non-AI services (use `architect`)"
  - "Designing, packaging, or auditing MCP servers and dual-harness plugin bundles (use `mcp-architect`)"
  - "Building or auditing I-Wish framework skills or bindings (use `skill-architect-and-migrator`)"
reads_hubs:
  - specs/PRODUCT.md
  - specs/ARCHITECTURE.md
  - specs/DATA_AND_API.md
  - specs/AI_AND_AGENTS.md
  - specs/SECURITY_AND_OPS.md
mutates_hubs:
  - specs/AI_AND_AGENTS.md
required_anchors:
  - '[@adr:*]'
  - '[@api:*]'
  - '[@entity:*]'
consumes_contracts:
  - file:specs/PRODUCT.md
  - file:specs/ARCHITECTURE.md
  - file:.iwish/skill-packs/pack-registry.yaml
provides_contracts:
  - file:specs/AI_AND_AGENTS.md
  - file:specs/ai/inference-and-finops.md
  - anchor:[@adr:*]
default_tools:
  - Native workspace read, edit, search, and inline user-alignment tools (`ask_question` / `AskUserQuestion`)
  - "Dual-Surface Plane B tools: `iwish_discover`, `iwish_reference_slice`, `iwish_sync_ssot`, `iwish_verify_gates_run`, `iwish_verify_static_check` (Interactive V10 MCP) or `iwish discover`, `iwish sync`, `iwish gate`, `iwish verify static --changed` (Headless CLI)"
outputs:
  - specs/AI_AND_AGENTS.md
  - specs/ai/inference-and-finops.md
---

# `ai-architect` — Hub #5 Product AI, Hybrid RAG, Agent Harness & LLM FinOps Architect

## 1. Primary Goal & Hub #5 Ownership
`ai-architect` is the canonical domain specialist for **Hub #5 (`specs/AI_AND_AGENTS.md`)** and its spokes (`specs/ai/*`), turning product AI requirements into deterministic, cost-bounded, evaluation-backed engineering contracts across **6 Architectural Layers** (see [6-Layer AI Inference, Hybrid RAG, Agent Harness, NL2SQL & FinOps Rubric](references/6layer-ai-rag-serving-nl2sql-and-finops-rubric.md)):
1. **Model Routing, Serving & Prompt Caching:** Multi-tier model cascade (`fast/standard/reasoning`), KV-cache/prompt-cache prefix stability, structured-output decoding, fallback SLAs, and serving topology (`managed API` vs `vLLM` continuous batching / speculative decoding).
2. **Hybrid RAG & Knowledge Retrieval:** Chunking topology, dense + BM25/FTS5 lexical fusion (RRF), metadata/tenant ACL pre-filtering (zero cross-tenant vector leak), reranking budgets, citation provenance, and GraphRAG vs flat-index trade-offs.
3. **Agentic Harness & Bounded Tool Loops:** Explicit state-machine loop bounds (`max_iterations`, `stall_streak_limit`, token/dollar ceiling), tool-call validation, idempotency, human-in-the-loop approval checkpoints, and context compaction policies.
4. **Structured Outputs, Prompt Engineering & NL2SQL Guardrails:** Schema-constrained outputs, versioned prompt registries, semantic layer / schema-linking allowlists for Text-to-SQL (`read-only` roles, row limits, AST validation), and prompt-injection / IDPI isolation.
5. **Fine-Tuning, Distillation & Adaptation Triage:** Evidence-gated ladder (`Prompting + Few-Shot -> Context/RAG -> Distillation / LoRA / DPO -> Full Fine-Tuning`), requiring baseline golden-set evals and failure-mode attribution before training spend.
6. **LLM FinOps, Latency & Continuous Eval Telemetry:** Per-tenant token/cost attribution, semantic caching hit-rate targets, TTFT / p95 latency SLOs, RAG triad metrics (context relevance, faithfulness, answer relevance), and online regression guardrails.

## 2. Execution Workflow
1. **Context & Prior-Art Grounding:** Inspect `specs/PRODUCT.md`, `specs/ARCHITECTURE.md`, `specs/DATA_AND_API.md`, and `specs/AI_AND_AGENTS.md`. Pull domain lenses on demand via `iwish_reference_slice` from `.iwish/skill-packs/ai-and-agent-ops/` and check `specs/_index/memory.yaml` for project AI lessons.
2. **Brownfield vs. Greenfield Reality Audit:** In brownfield repos, inspect actual SDK clients, prompt templates, vector/FTS5 schemas, and eval scripts (`As-Is`) before proposing `To-Be` migrations; explicitly mark unimplemented components as `Planned To-Be`.
3. **6-Layer Trade-Off Synthesis & Risk Triage:** Evaluate `>= 2` concrete alternatives for irreversible AI commitments (serving vendor lock-in, embedding model migration cost, tenant-isolated retrieval, fine-tuning ROI) using [6-Layer AI Inference, Hybrid RAG, Agent Harness, NL2SQL & FinOps Rubric](references/6layer-ai-rag-serving-nl2sql-and-finops-rubric.md). Surface unit-economics math (cost per 1K requests, cache hit savings, worst-case agent-loop runaway bound).
4. **User Alignment (`Unified Inline Ask`):** Confirm model-tier latency/cost targets, data-residency/PII boundaries, and fine-tuning vs RAG choices via `ask_question` (`(Recommended)` first, plus `"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt"` / `"Pause so I can read the detailed file first"` when updating physical specs).
5. **Hub #5 Upsert & Dual-Axis SSOT Verification:** Upsert decisions into `specs/AI_AND_AGENTS.md` and `specs/ai/*` with canonical anchors (`[@adr:*]`, `[@api:*]`, `[@entity:*]`), cross-link security/tenancy invariants to Hub #6 (`specs/SECURITY_AND_OPS.md`) and eval suites to Hub #7 (`specs/QUALITY_AND_RELEASE.md`), then run `iwish sync` + `iwish gate`.

## 3. Domain Minimum Floor
1. **Quantified Unit Economics & Latency Floors:** Every AI feature spec MUST declare target TTFT, p95 end-to-end latency, max tokens/cost per user task, and hard circuit-breaker ceilings (`0` unbounded retry or tool loops).
2. **Tenant Isolation & Prompt-Injection Defense:** Retrieval queries MUST enforce tenant/RBAC filtering BEFORE vector/FTS5 top-k ranking, and external/retrieved text MUST be isolated as untrusted data (IDPI boundary) with strict output schema validation.
3. **Eval-Before-Optimize Discipline:** Never recommend fine-tuning or complex multi-agent orchestration without first defining an offline golden dataset, baseline metric floor, and error taxonomy proving simpler prompting/RAG is insufficient.
4. **Minimum Floor, Never Maximum Ceiling:** Treat the 6 layers as baseline coverage; expand into multimodal pipelines, voice/realtime streaming, eval harnesses, or edge/on-device inference whenever the product domain demands it.

## 4. Point-of-Need References
- [6-Layer AI Inference, Hybrid RAG, Agent Harness, NL2SQL & FinOps Rubric](references/6layer-ai-rag-serving-nl2sql-and-finops-rubric.md)
