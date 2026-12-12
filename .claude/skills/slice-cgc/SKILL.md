---
name: slice-cgc
version: "2.9.0"
aliases:
  - cgc-context-architect
category: context-architecture
description: "Assembles minimal-token Context Governance Capsules (CGC) from `specs/index.yaml`, hubs, and Slot 4 memory into bounded context briefs. Use when packing subagent context. For admitting heuristics use reflect."
use_when:
  - Assembling 5-slot prefix-cache-friendly JIT context bundles for LLM coding harnesses
  - Resolving two-phase section boundaries and slicing owned spec sections via UTF-8 safe byte pointers without full-file token bloat
  - Filtering `SUPERSEDED` / stale specs or memory heuristics before JIT bundle assembly and auto-tagging spec section markers
do_not_use_when:
  - Dissecting an external GitHub repository or technical book into `repo-dna.md` (use `absorb-repo` / `repo-absorber`)
  - Running static symbol, swallowed-exception, or Axis-2 Spec-to-Code drift verification (use `audit-codebase-drift` / `codebase-drift-auditor`)
  - Scoring and admitting raw experiences into `.iwish/memory/` JSONL ledgers (use `reflect`)
reads_hubs:
  - specs/index.yaml
  - specs/PRODUCT.md
  - specs/ARCHITECTURE.md
  - specs/DESIGN.md
  - specs/DATA_AND_API.md
mutates_hubs: []
required_anchors:
  - '[@pattern:CGC-2-0-PREFIX-CACHE-JIT]'
provides_contracts:
  - schema:jit-context-bundle.v2
  - anchor:[@pattern:CGC-2-0-PREFIX-CACHE-JIT]
outputs:
  - .iwish/state/cgc-bundle.json
consumes_contracts:
  - schema:spec-index.v2
default_tools:
  - "Dual-Surface Plane B tools: `iwish_discover`, `iwish_context_index`, `iwish_context_section`, `iwish_context_jit_bundle`, `iwish_verify_static_check`, `iwish_verify_gates_run` (Interactive MCP) or `iwish nav --section`, `iwish jit auto-tag`, `iwish jit parse-sections`, `iwish cgc build`, `iwish check`, `iwish gate` (Headless CLI)"
  - Native workspace file read and search tools (`read_file` / `Read`, `rg`)
---

# `slice-cgc` — 5-Slot Prefix-Cache JIT & Boundary Slicer (`[@pattern:CGC-2-0-PREFIX-CACHE-JIT]`)

## 1. Primary Goal & 5-Slot Prefix-Cache Architecture
Maximize native prompt-cache hit rates (`Anthropic Prompt Caching`, `OpenAI Prefix Caching`, `Gemini Context Caching`) while eliminating full-document token bloat by assembling deterministic **5-Slot Prefix-Cache JIT Context Bundles** ordered strictly from static invariant to dynamic delta:
- **Slot 1 (`Constitutional Invariant`):** `AGENTS.md` + `iwish.config.yaml` + `specs/index.yaml` progressive disclosure index (with `search_before_when`, `apply_to_globs`, and `byte_offset`/`byte_len`/`file_sha256` pointers).
- **Slot 2 (`Active Skill & Domain Reference`):** Active `SKILL.md` body and linked `references/*.md` documentation.
- **Slot 3 (`Owned Spec Slices`):** Active, non-superseded spec/story sections sliced via `TwoPhaseSectionParser` and `PointerSliceReader`.
- **Slot 4 (`Admitted Memory Heuristics & User-Global Inheritance`):** Active, non-superseded operational heuristics filtered from `.iwish/memory/heuristics.jsonl` via `DomainValidityPolicy.check_memory_validity`, enriched with inherited cross-project `user_global` heuristics matching active stack tags (`react`, `typescript`, `python`) from `~/.iwish/memory/heuristics.jsonl`, filtering out demoted entries where ACE `harmful_count > helpful_count`.
- **Slot 5 (`Ephemeral Task Delta`):** Current user prompt, active diff summary, and execution ticket nonce.

- **Standalone-First Parity:** Operates directly on any Markdown spec, story, or repository path even when `specs/index.yaml`, `.iwish/memory/heuristics.jsonl`, or GraphDB is unavailable (`degraded_inputs: ["missing_spec_index" | "missing_memory_heuristics" | "missing_graphdb"]`), falling back cleanly to `TwoPhaseSectionParser` AST heading discovery and `PointerSliceReader` on-disk byte slicing.
- **Dual-Surface PA4+ Execution:** Prefer `iwish_discover`, `iwish_context_index`, `iwish_context_section`, `iwish_context_jit_bundle`, `iwish_verify_static_check`, and `iwish_verify` in Interactive MCP sessions; use 1:1 equivalent `iwish nav --section`, `iwish jit parse-sections`, `iwish jit auto-tag`, `iwish cgc build`, `iwish check`, and `iwish gate` in Headless CI / shell hooks (never invoke both surfaces redundantly for the same step).

## 2. Boundary Resolution, UTF-8 Pointer Slicing & `SUPERSEDED` Filtering

### 2.1. Two-Phase Section Boundary Resolution (`TwoPhaseSectionParser`)
1. **Phase 1 (`Explicit Boundary Markers`):** Matches literal HTML boundary markers in `O(1)` regex pass:
   ```markdown
   <!-- BEGIN IWISH-SECTION: domain-ontology -->
   ## 3. Domain Ontology
   <!-- END IWISH-SECTION: domain-ontology -->
   ```
2. **Phase 2 (`Markdown Heading AST Fallback`):** When explicit markers are absent or removed by manual editing, parses CommonMark fence-aware headings (`^#{2,3}` via `MarkdownASTParser`) and normalizes deterministic slugs (`slugify_heading`), re-injecting markers non-destructively via `iwish jit auto-tag --file <path>`.

### 2.2. UTF-8 Safe Binary Pointer Slicing & Auto-Derived CGC Budgets (`PointerSliceReader`)
- **Binary Continuation-Byte Alignment (`[EDGE-CASE-P1]`):** Always read slice ranges in binary mode (`open("rb")`) and align start/end offsets off UTF-8 continuation bytes (`0x80..0xBF`) so multi-byte characters (such as Vietnamese diacritics) are never split mid-codepoint.
- **SHA-256 Drift Self-Healing (`[EDGE-CASE-P12]`):** Verify `file_sha256` before slicing; on drift, relocate `fallback_anchor` or heading bytes via `locate_anchor_or_heading_bytes` and mark `healed: true`.
- **Auto-Derived CGC Budgets (Zero SKILL Frontmatter Hardcode):** `derive_cgc_budget_profile` and `resolve_cgc_budget` derive token caps dynamically from the caller's `cognitive_posture` / `role` (`READ_ONLY_SCOUT` / `scout` -> `24,000` `compact_scout`; `GENERATOR` / `DETERMINISTIC_GUARD` / `builder` -> `48,000` `standard_jit`; `SYNTHESIZER` / `INDEPENDENT_VERIFIER` / `ADVERSARIAL_CHALLENGER` / `planner` / `auditor` / `architect` -> `80,000` `deep_synthesis`), overridable only via `.iwish/runtime-governance.yaml` (`runtime_thresholds.cgc_budgets`). NEVER embed `cgc_budget_profile` inside `SKILL.md` frontmatter.

### 2.3. Mandatory `SUPERSEDED` & `PROMOTED_TO_HUB` Exclusion (`DomainValidityPolicy` & `CGCGraphEngine`)
Before admitting ANY slice into **Slot 3**, **Slot 4**, or 1-hop CGC neighbor packs, enforce deterministic lifecycle filtering so refactored, promoted, or retired artifacts never cause Split-Brain context poisoning:
1. **Slot 3 (`Spec / Story / Hub Slices` — `SUPERSEDED` & `PROMOTED_TO_HUB` Hard Filter):**
   - Reject and exclude any file or Tier-1 `CommonTier1Envelope` whose Tier-1 index `status` or frontmatter `status` / `spec_lifecycle` is `superseded` / `SUPERSEDED`, or whose `FILE_MISSING` check fails; on `SHA256_DRIFT`, trigger anchor re-location or re-sync (`iwish sync`) before injection.
   - **Rule 4 (`PROMOTED_TO_HUB` Hard Exclusion — closing `F-04`):** Any Story micro-spec (`data-spec.md`, `ui-spec.md`, `impl-plan.md`, or Tombstone) whose `status == "PROMOTED_TO_HUB"`, `spec_lifecycle == "promoted_to_hub"`, or `status == "completed"` MUST return `injectable: False` (`reason: "PROMOTED_TO_HUB_USE_MACRO_SSOT"`) in `DomainValidityPolicy.check_spec_slice_validity()`, `PointerSliceReader.read_slice()`, `assemble_5_slot_jit_bundle()`, and `CGCGraphEngine.build_lite_graph()`. Downstream stories read living state exclusively from the `8` Macro Hubs and Domain Spokes (`specs/*.md`, `specs/<domain>/*`).
2. **Dual-Input Control/Data Plane Boundary (`build-story` Stage 3B & Plan-Blind Stage 4):**
   - **Stage 3B (`hermetic_tdd_and_code_implementation`):** Separate the **Control Plane** (`.iwish/state/plans/<story_id>.impl-plan.json` and `story.md §4` / `impl-plan.md` governing task ordering and target files) from the **Data Plane** (Slot 3 slices from Macro Hubs + `story.md` EARS ACs governing schema, API, and token invariants).
   - **Stage 4 (`plan_blind_dual_arena_review`):** Emit Plan-Blind `ReviewPack` (`review_pack.py`), stripping standalone `impl-plan` files and `<!-- BEGIN IWISH-PLAN-BLIND-STRIP --> ... <!-- END IWISH-PLAN-BLIND-STRIP -->` blocks (`Safeguard E1`) while excluding `PROMOTED_TO_HUB` nodes from R2/R3 1-hop neighbor traversal.
3. **Slot 4 (`Admitted Memory Heuristics`):** Run `DomainValidityPolicy.check_memory_validity(entry)` on every candidate record from `.iwish/memory/heuristics.jsonl`:
   - `status: SUPERSEDED` -> `valid: False, injectable: False` (strictly excluded from Slot 4).
   - `status: STALE_NEEDS_REVERIFY` or `confidence < 0.5` -> `injectable: False` (excluded from Slot 4 until re-verified via `reflect`).
   - `status: ACTIVE` with `confidence >= 0.5` -> `injectable: True`.

## 3. Domain Minimum Floor & Unified Inline Ask
- **Minimum Floor (`>= 5` ordered prefix slots, `>= 1` `SUPERSEDED`/staleness validity check, `>= 1` UTF-8 continuation-byte safety guard):** Never drop Slot 1–5 prefix ordering, never skip `SUPERSEDED` filtering, and never impose artificial upper ceilings on valid multi-file exploration when `deep_synthesis` (`80,000` tokens) or explicit section chaining is justified.
- **Unified Inline Ask (`conversational_co_creation`):** Whenever `assemble_5_slot_jit_bundle` hits budget compaction (`compacted: true` / truncation risk on critical `Slot 3` contracts), unresolved `SHA256_DRIFT` (`healed: false`), or a `SUPERSEDED` spec collision with active story references, consult the user via `Unified Inline Ask` (`(Recommended)` option first, both `"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt"` and `"Pause so I can read the detailed file first"` when referencing a detailed file, plus native `"Manual Input"`):
  - *Budget Compaction / Truncation Risk:* `(Recommended)` Narrow slice to owned `section_slug` anchors under `deep_synthesis` (`80K`) vs split into sequential bounded passes vs proceed with compacted summary (`degraded_inputs`).
  - *Superseded Spec Referenced by Active Task:* `(Recommended)` Route to the replacement `ACTIVE` spec/story anchor and exclude `SUPERSEDED` source vs inspect both diffs read-only before deciding.
- **Transaction-Boundary Verification:** Verify sliced boundaries and graph alignment via `iwish_verify_gates_run` / `iwish_verify` (`iwish check && iwish gate`, or `iwish test` when modifying specs/scripts).

## 4. References (Progressive Disclosure)
- [5-Slot Prefix-Cache Architecture, Auto-Derived CGC Budgets & SUPERSEDED Spec/Memory Filter](references/five-slot-cache-and-superseded-filter.md)
