---
id: "HUB-AI_AND_AGENTS"
type: "core-hub"
status: "ACTIVE"
summary: "Agent Token FinOps, 3-Zone KV-Cache Context Slicing & Optional P1 Lazy Semantic Vectors (`RotSQ` 4-Bit)"
applies_when: "Optimizing agent tool context budgets, 3-Zone external CLI context, or P1 offline semantic similarity"
tags: ["ai", "agents", "finops", "kv-cache", "semantic", "rotsq", "mcp"]
---
# AI_AND_AGENTS.md — Agent Context FinOps & Semantic Signals Hub

> **Index Shard:** `specs/_index/ai.yaml` | **Updated:** `2026-12-08`

---

## 1. Zero-LLM-Token Extraction & Agent Context Budget

- **Cold Index LLM Cost:** `$0.00` (100% deterministic Rust AST + SQLite + FTS5).
- **MCP Tool Surface Budget:** Exactly `10` active tools (`<= 12` ceiling), short parameter descriptions, bounded inline return (`<= 5,000` chars / `<= 50` rows), preventing tool-schema bloat across multi-agent swarms.
- **3-Zone Prompt Prefix Support (`[@fr:FR-11]`):** `pg context-pack` outputs immutable repo architectural overview + `base_sha` summary for Zone 1 (KV-cache hit across agents), 1-hop diff blast radius + top-3 FTS5 Vault session capsules (`<= 600 tokens`, redacted & IDPI-fenced) for Zone 2, leaving volatile instructions clean in Zone 3.

---

## 2. Optional `P1_CORE` Lazy Semantic Pack (`[@fr:FR-12]`)

- **Core Profile (`default`):** `0` semantic vector weights embedded in the binary (`-30.8 MiB`), `0` RAM overhead.
- **Opt-In Semantic Profile (`--enable-semantic` + external `mmap` vector file):** Combines TF-IDF + Random Indexing (768d seeded lazily from external read-only `mmap` table) + MinHash + AST profile + RotSQ 4-bit quantization (`~0.5 KB`/function) to surface non-lexical synonym matches safely offline.
