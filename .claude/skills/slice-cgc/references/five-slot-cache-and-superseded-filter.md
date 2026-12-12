# 5-Slot Prefix-Cache Architecture, Auto-Derived CGC Budgets & `SUPERSEDED` Spec/Memory Filter (`slice-cgc`)

> **Canonical Reference:** Supports `skills/slice-cgc/SKILL.md` (`aliases: ["cgc-context-architect"]`, `[@pattern:CGC-2-0-PREFIX-CACHE-JIT]`) and Plane B engine `src/iwish/sync_engine/progressive_jit_engine.py` + `src/iwish/sync_engine/section_parser.py`.

---

## 1. 5-Slot Prefix-Cache Ordering & Cache-Hit Invariants
To maximize KV-cache / prompt-cache prefix hits across `Anthropic Prompt Caching`, `OpenAI Prefix Caching`, and `Gemini Context Caching`, keep static prefixes first and volatile deltas last:

| Slot | Name | Contents | Stability | Validity & Filtering Rule |
| :--- | :--- | :--- | :--- | :--- |
| **Slot 1** | `slot_1_constitutional_invariant` | `AGENTS.md`, `iwish.config.yaml`, `specs/index.yaml` | Highest (Static) | Exclude deprecated rules; preserve verbatim prefix order |
| **Slot 2** | `slot_2_active_skill_workflow` | Active `SKILL.md` + linked `references/*.md` | High (Per-Skill) | Capsule-local only; zero `_shared/` or `../` escapes |
| **Slot 3** | `slot_3_owned_spec_slices` | Owned Hub/Spoke/Story section slices (`TwoPhaseSectionParser`) | Medium (Per-Task) | Exclude `status: SUPERSEDED` (`superseded`) specs; verify `file_sha256` & self-heal via `fallback_anchor` |
| **Slot 4** | `slot_4_admitted_memory_heuristics` | Top relevant heuristics from `.iwish/memory/heuristics.jsonl` | Medium-Low | Run `DomainValidityPolicy.check_memory_validity`; inject ONLY `ACTIVE` (`confidence >= 0.5`); exclude `SUPERSEDED` & `STALE_NEEDS_REVERIFY` |
| **Slot 5** | `slot_5_ephemeral_task_delta` | User prompt, active diff hunk, ticket nonce | Volatile (Turn-Level) | Never place ephemeral turn data ahead of Slots 1–4 |

---

## 2. Auto-Derived CGC Token Budgets (`24K / 48K / 80K`)
Per-skill token budget keys (`cgc_budget_profile`, `party_token_budgets`) are **prohibited** inside `SKILL.md` frontmatter and `.iwish/bindings.yaml`. Instead, `derive_cgc_budget_profile` and `resolve_cgc_budget` resolve budgets dynamically from the runtime `cognitive_posture` and `role`:

| `cognitive_posture` | Mapped Roles | Auto-Derived Profile | Default Token Budget |
| :--- | :--- | :--- | :--- |
| `READ_ONLY_SCOUT` | `scout`, `cleanse` | `compact_scout` | `24,000` |
| `GENERATOR`, `DETERMINISTIC_GUARD` | `builder`, `default` | `standard_jit` | `48,000` |
| `SYNTHESIZER`, `INDEPENDENT_VERIFIER`, `ADVERSARIAL_CHALLENGER` | `planner`, `auditor`, `architect`, `security`, `strategic_author`, `learning` | `deep_synthesis` | `80,000` |

Overrides belong exclusively in `.iwish/runtime-governance.yaml` (`runtime_thresholds.cgc_budgets`). When `approx_tokens > eff_max_tokens`, `assemble_5_slot_jit_bundle` sets `compacted: true` — triggering a **Unified Inline Ask** whenever critical Slot 3 contract lines risk truncation.

---

## 3. Two-Phase Section Boundary Parser & UTF-8 Continuation-Byte Alignment
1. **Phase 1 (`PHASE_1_EXPLICIT_MARKER`):** Matches literal `<!-- BEGIN IWISH-SECTION: <section_id> --> ... <!-- END IWISH-SECTION: <section_id> -->` blocks.
   - Literal 1-row syntax contract:
     ```markdown
     <!-- BEGIN IWISH-SECTION: my-section-id -->
     ## 2. My Section Title
     <!-- END IWISH-SECTION: my-section-id -->
     ```
2. **Phase 2 (`PHASE_2_HEADING_AST_FALLBACK`):** Uses CommonMark fence-aware `MarkdownASTParser` on `##` / `###` headings (`slugify_heading`), ignoring headings inside fenced code blocks, and re-tags non-destructively via `iwish jit auto-tag --file <path>`.
3. **UTF-8 Safe Binary Slicing (`_align_utf8_bounds`):**
   - Reads raw bytes with `open(target, "rb")`.
   - Walks `start` backward (up to 3 bytes) while `(buf[start] & 0xC0) == 0x80` and `end` forward (up to 3 bytes) while `(buf[end] & 0xC0) == 0x80` so multi-byte UTF-8 sequences (e.g., Vietnamese glyphs) are never corrupted.
   - On `expected_sha256 != current_sha`, invokes `locate_anchor_or_heading_bytes(buf, fallback_anchor)` to heal offsets dynamically.

---

## 4. `SUPERSEDED` Spec, Story & Memory Exclusion Protocol
Refactored or replaced specs (`status: SUPERSEDED` / `superseded`) and retired memory heuristics are a top cause of split-brain hallucinations. Enforce these mandatory pre-injection filters:

| Artifact Type | Detection Signal | Required Action |
| :--- | :--- | :--- |
| **Spec / Story / Hub (`Slot 3`)** | Tier-1 `specs/index.yaml` `status == "SUPERSEDED"` (or frontmatter `status: superseded`) | **EXCLUDE** from Slot 3 (`injectable: False, reason: "SUPERSEDED"`); resolve replacement `ACTIVE` target if linked, or consult user via `Unified Inline Ask`. |
| **Spec Drift (`Slot 3`)** | `DomainValidityPolicy.check_spec_slice_validity` returns `SHA256_DRIFT` or `FILE_MISSING` | On `SHA256_DRIFT`, self-heal byte range via `fallback_anchor` or run `iwish sync`. On `FILE_MISSING`, tag `degraded_inputs` and omit. |
| **Memory Heuristic (`Slot 4`)** | `DomainValidityPolicy.check_memory_validity` returns `status == "SUPERSEDED"` | **EXCLUDE** permanently from Slot 4 (`valid: False, injectable: False`). |
| **Stale Memory (`Slot 4`)** | `status == "STALE_NEEDS_REVERIFY"` or `confidence < 0.5` | **EXCLUDE** from Slot 4 (`injectable: False`) until re-verified via `reflect` (`iwish evolve admit`). |

---

## 5. Standalone-First Parity (`degraded_inputs`) & CLI/MCP Surface
- **When `specs/index.yaml` is missing:** Emit `degraded_inputs: ["missing_spec_index"]` and slice target Markdown files directly using `PointerSliceReader.read_section_slice(path, section_slug)`.
- **When `.iwish/memory/heuristics.jsonl` is missing:** Emit `degraded_inputs: ["missing_memory_heuristics"]` with an empty Slot 4 rather than failing bundle assembly.
- **CLI / MCP Quick Reference:**
  - Interactive MCP: `iwish_context_index`, `iwish_context_section`, `iwish_context_impact`, `iwish_context_jit_bundle`, `iwish_verify_static_check`, `iwish_verify_gates_run`, `iwish_verify`.
  - Headless CLI: `iwish nav --section <path>#<slug>`, `iwish jit parse-sections --file <path>`, `iwish jit auto-tag --file <path>`, `iwish cgc build`, `iwish check`, `iwish gate`.
