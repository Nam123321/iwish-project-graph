# NLM-Grounded Hybrid Skill Packaging, 5-Axis Anti-GIGO Audit & 3+1 Scope Rubric

## 1. 7-Step NLM-Grounded Hybrid Skill Packaging Protocol (`NB-T0..NB-T3`)
When ingesting external documentation, books, or repositories into skills, follow the deterministic 7-step protocol:

1. **Step 1: Source Inventory & Tier Classification (`NB-T0..NB-T3`)**
   - Run `classify_notebook_inventory(sources)` to categorize sources:
     - `NB-T0_EMPTY`: 0 sources. Halt and require source ingestion.
     - `NB-T1_SMALL_STATIC`: 1–10 sources, duplicate ratio `< 25%`. Clean baseline for hybrid consultation.
     - `NB-T2_HIGH_DUPLICATE`: Duplicate ratio `>= 25%`. Prune duplicate URLs/titles before consultation.
     - `NB-T3_MEGA_VAULT`: `> 50` sources. Partition into topical sub-notebooks or pre-filter via FTS5.
2. **Step 2: 5-Axis Anti-GIGO Source Audit Gate**
   - Execute `evaluate_source_anti_gigo(text, title, metadata)` across all 5 axes:
     - **GIGO-Provenance:** Verify source URL against official docs or reputable domains.
     - **GIGO-Locality:** Detect project locality leaks (host-absolute home paths, ports, scratch paths).
     - **GIGO-Freshness:** Detect stale APIs and obsolete models (`gpt-3.5-turbo`, `preflight`, etc.).
     - **GIGO-BlindSpot:** Detect truncated content, placeholder tokens (`TODO`, `TBD`), or word count `< 30`.
     - **GIGO-Verdict:** Fail-closed quarantine on agent scratch dumps (`QUARANTINE_AGENT_SCRATCH`).
3. **Step 3: Local SQLite FTS5 Indexing (`< 20ms`)**
   - Build local FTS5 database via `build_fts5_knowledge_pack(pack_id, source_dir, scope)`.
   - Index titles, relative paths, markdown content, and semantic anchors into `documents_fts`.
4. **Step 4: Read-Through Synthesis Cache & Tri-Source Comparison**
   - Check `syntheses/*.md` via `iwish_reference_slice` for cached answers to skip redundant external queries.
   - Cross-compare findings against project reality (`specs/ARCHITECTURE.md`, `specs/PRODUCT.md`, `specs/DATA_AND_API.md` — strictly firewalling framework `Iwish-2.0/specs/` in Project Mode).
5. **Step 5: Gated Live NotebookLM MCP Consultation**
   - Evaluate runtime gating predicate: `should_query_live_notebooklm(confidence, mcp_enabled, notebook_accessible)`.
   - Only invoke live MCP when `confidence < 0.75`, `mcp_enabled: true`, and notebook is accessible.
6. **Step 6: 3+1 Scope Placement & Pure Domain Synthesis**
   - Assign to target scope (`iwish_core` in Dev Mode only; `user_global` or `project_local` in Project Mode) with `exposure: jit_only` in `.iwish/bindings.yaml`.
   - Enforce `G-SKILL-DESC-4PART` concise 4-sentence contract (`15–45 words`, `<= 250 chars`: action+contract, `Use when...`, differentiator, and negative sibling routing).
7. **Step 7: Upstream Radar Auto-Registration**
   - Register source repository or documentation feed into `/radar`:
     `iwish radar register-upstream --asset-id <id> --kind skill_pack --upstream-uri <url>`

## 2. 3+1 Scope Placement Hierarchy
- **`iwish_core` (`skills/` — Framework Dev Mode only):** Universal, framework-agnostic capability skills distributed with I-Wish 2.0.
- **`user_global` (`~/.iwish/skills/`):** Cross-project developer capabilities, personal workflows, and portable stack-tagged heuristics (`promote` sanitized).
- **`project_local` (`.iwish/skills/` & `.iwish/local-skills/`):** Project-specific domain skills or customized overrides (`overrides_core`) bound strictly to the current repository.
- **`+1 Lazy Skill-Packs` (`.iwish/skill-packs/<domain>/`):** Zero-baseline-token on-demand cognitive lenses indexed by `UnifiedJITIndex` and pulled at point-of-need.

## 3. Mandatory `G-SKILL-DESC-4PART` Concise Description Contract
Every skill frontmatter `description` MUST be a single cohesive paragraph containing at least 4 core structural parts (`15–45 words`, `<= 250 chars` hard ceiling per `G-SKILL-DESC-4PART`):
1. **Sentence 1 (Action + Contract/Artifact Target):** Clear action verb with concrete artifact target.
2. **Sentence 2 (Positive Trigger Clause):** Begins with `Use when...` or `Trigger when...`.
3. **Sentence 3 (Key Differentiator — optional if concise):** Core invariant when space permits within `15–45 words / <= 250 chars`.
4. **Sentence 4 (Negative Sibling Routing):** Explicit negative routing clause: `For <domain> use <other-skill>; for <other> use <other-skill>.` (or `For <domain> use <other-skill>.`).
