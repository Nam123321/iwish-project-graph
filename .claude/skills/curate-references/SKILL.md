---
name: curate-references
version: "2.9.0"
category: product-discovery
aliases:
  - reference-library
  - references
description: "Synthesizes official docs, papers, and NotebookLM sources into verified citation ledgers and local FTS5 library packs. Use when grounding S1-S5 evidence. For repo cloning use absorb-repo; for multi-wave research use deep-research."
do_not_use_when:
  - Extracting full architectural and behavioral DNA from an external repository or book -> use `absorb-repo`
  - Running multi-wave market, competitor, and technical discovery research -> use `deep-research`
provides_contracts:
  - file:specs/_index/library.yaml
  - schema:reference-library-curated.v1
outputs:
  - specs/_index/library.yaml
---

# `curate-references` — Curated Reference Library, NLM 5-Gate & Citation Provenance

## 1. Primary Goal, Lookup-Before-Search & Standalone-First Parity
Own the cohesive knowledge-curation boundary across `specs/library/` (`rd-benchmarks`, `notebooks`, `absorbed`, `design-refs`, `playbooks`) and `specs/_index/library.yaml` so agents reuse verified prior art before spending tokens on redundant searches.
- **Lookup-Before-Search & Standalone-First Parity:** Inspect `specs/_index/library.yaml`, `notebook-catalog.yaml`, and Read-Through Synthesis Cache (`syntheses/*.md`) first. Works `100%` standalone without an active Flow; when catalog or license-policy files are absent, inspect `specs/library/*` directly, apply permissive SPDX defaults (`MIT`, `Apache-2.0`, `BSD-2/3-Clause`, `ISC`), and record `degraded_inputs`.

## 2. 5-Gate NLM, `sdd-cache`, `S1..S5` Provenance & 5-Axis Anti-GIGO
1. **License & Enrich-vs-Create Hygiene:** Screen packages against `specs/ops/dependency-and-license-policy.yaml` (flagging `GPL/AGPL/SSPL`). Match topics against `notebook-catalog.yaml`: **`> 60%` overlap -> Enrich** existing notebook; **`< 60%` overlap or `>= 3` new sub-topics -> Create** (`inherits_from` supported).
2. **5-Gate NLM Firewall & Fast-Call Gating:** Verify Specificity (`>= 3/5`), Dimensions (`>= 4`), Anti-Pattern Exclusions (`>= 1`), Mode Justification, and Target Resolution before querying, invoking live NotebookLM MCP only when `confidence < 0.75 and mcp_enabled and notebook_accessible` per [NLM Oracle Fast-Call Guide](references/nlm-oracle-fast-call-guide.md).
3. **`sdd-cache` Revalidation & `S1..S5` Ledger:** Cache docs by `sha256(url)` using `If-None-Match` (`ETag`) / `If-Modified-Since` (`304 Not Modified` only; never cache validator-less responses) and grade claims `S1..S5` (`S5` requires `>= 2` triangulated sources; R&D benchmarks compare `>= 2` options across `>= 4` dimensions).
4. **FTS5 Packs & 5-Axis Anti-GIGO Gate:** Index curated docs into local SQLite FTS5 (`local_fts5` `< 20ms`), quarantine scratch stubs (`QUARANTINE_AGENT_SCRATCH`) across `GIGO-Provenance/Locality/Freshness/BlindSpot/Verdict`, classify vault tiers (`NB-T0_EMPTY`, `NB-T1_SMALL_STATIC`, `NB-T2_HIGH_DUPLICATE` at `dup_ratio >= 0.25`, `NB-T3_MEGA_VAULT`), and register upstream radar watchlocks.

## 3. References
- [nlm-5gate-and-citation-ledger-rubric.md](references/nlm-5gate-and-citation-ledger-rubric.md)
- [NLM Oracle Fast-Call Guide](references/nlm-oracle-fast-call-guide.md)
