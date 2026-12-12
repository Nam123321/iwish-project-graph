---
name: absorb-repo
version: "2.10.0"
category: product-discovery
aliases:
  - repo-absorber
  - absorb-book
description: "Ingests external source repos, skill libraries, or static PDF/EPUB books into clean-room repo-dna.md and FTS5 pack artifacts. Use when absorbing third-party codebases or books. For evaluation use rd-evaluate; for binaries use rea."
do_not_use_when:
  - Inspecting standalone compiled binaries, Electron ASAR, APK, WASM, or HAR/PCAP traces with no source tree -> use `rea`
  - Running fast offline prior-art catalog triage before cloning -> use `awesome-re`
  - Running 6-round sandbox build-vs-buy benchmarking before committing to absorption -> use `rd-evaluate`
provides_contracts:
  - file:specs/library/absorbed/<slug>/repo-dna.md
  - anchor:[@lib:dna-<slug>]
outputs:
  - specs/library/absorbed/<slug>/repo-dna.md
---

# `absorb-repo` — 5-Phase Clean-Room Repo, Product & Book DNA Absorber (`absorb-book`)

## 1. Primary Goal, AST Determinism & Standalone-First Parity
Execute the **`5-Phase` Repo & Book Absorption Protocol** across Tech and Behavioral layers into clean-room `specs/library/absorbed/<slug>/repo-dna.md` (`[@lib:dna-<slug>]`) pinned to upstream commit/artifact `SHA-256` in `source_hash`—never hallucinating TOCs or copying verbatim upstream code.
- **Standalone-First Parity:** Works `100%` standalone from any local path, GitHub URL, Markdown book repo, or static PDF/EPUB book; when `specs/ARCHITECTURE.md` is absent, emit `degraded_inputs: ["missing_architecture_baseline"]` and ground comparisons against `iwish.config.yaml` and user constraints.

## 2. Intake Quarantine, Zero-Bias Classifier, Hybrid Mid-Pipeline `/rea` & Mandatory Value/Gap Gate
1. **Step 1 — `awesome-re` Prior-Art Check, Community Caveat Triage & `L1/L2/L4` Quarantine:** Check `awesome-re` first (`ADOPT_PRIOR_ART` handoff), inspect community & ecosystem caveats (open GitHub Issues/PRs, maintenance pulse, GoodAIList telemetry), quarantine clones strictly inside `.iwish/state/scratch/intake-<slug>/` (`--ignore-scripts`, zero symlinks, zero `node_modules/`/`dist/`/`*.min.js`, L2 instruction-vs-data firewall, L4 `$HOME` exfiltration strip).
2. **Step 2 — Deterministic `invocation_surface` Zero-Bias Track Classifier:** Run `RepoAbsorberEngine.classify_invocation_surface_track()` to prevent confirmation bias toward `MERGE_MODULES`, routing into **`MODE_A_ENGINE_CANDIDATE`** (route to `/rd-evaluate` benchmark first) | **`SKILL_PACK_MERGE`** | **`TIER_3_ADAPTER`** | **`APP_PATTERN_EXTRACT`** | **`MODULE_EXTRACT`** | **`REFERENCE_ONLY`**.
3. **Tri-Type Indexer Topology (`Type A` Code + Hybrid `/rea` | `Type B` Docs Repo | `Type C` Static Book PDF/EPUB):**
   - **Type A (Code/Skill Repo):** Map entry points and behavioral edges (`[P0.5]`, `[P1.5]`, `[P4]` progressive priority) with `file:line` coordinates; invoke **`Hybrid /rea`** on embedded binary sub-artifacts **AND** (when `js_ts_rea_recommended == true`, i.e. `>= 25` JS/TS files or JS bundles `> 30KB`, and `rea` MCP is available) run read-only `analyze_javascript_application` / `trace_application_feature` / `compare_javascript_export_shapes`; execute mandatory 4-Pillar `Agent Usage Flow & Runtime Mechanics Dissection` whenever readable source/skills are present.
   - **Type B (Markdown Book/Docs Repo):** Extract deterministic heading/link AST topology (`repo-topology.json`) before summarizing chapters.
   - **Type C (`/absorb-book` — Static PDF/EPUB via `notebooklm-mcp` + Local Fallback):** Validate SHA-256, `<= 100MB` cap, and symlink jail; ingest via `notebooklm-mcp` (or clean local text fallback); run Multi-Book Overlap `/party-mode` when absorbing `> 1` books; emit `85%` static `repo-dna.md` + local FTS5 `.db` and bind `NB-T3` dynamic oracle via `iwish tools bind --bind-oracle notebooklm-mcp`.
4. **Stage 3 — Mandatory Value, Gap & Expected-Outcome Gate + `/party-mode` Socratic Challenge:** Before proposing any code/skill mutation (`ADOPT_WHOLE | MERGE_MODULES | WRAP_AS_PLUGIN`), complete the `5-Column Gap Matrix` (`>= 3` concrete bloat/security risks), explicitly fill **`pain_addressed` + `iwish_gap_closed` + `expected_measurable_outcome`** (demoting vague merge lists to `REFERENCE_ONLY`), run a `/party-mode` Socratic challenge on non-trivial integration proposals, index into local FTS5, and register upstream watchlocks in `/radar`.
5. **Quarantine & Scope Checkpoints:** Confirm `ADOPT_PRIOR_ART` scope, monorepo `packages/<target>` isolation, `GPL/AGPL` or IPI alerts, and any canonical `skills/` or `Brownfield` mutation before integrating upstream patterns.
6. **Step 6 — Conditional Post-Decision Handoff Pipeline (`skill-architect-and-migrator` -> `code-tdd` -> `audit-360`):**
   - **`REFERENCE_ONLY | ABSORB_KNOWLEDGE | SKIP`:** Stop cleanly after writing `specs/library/absorbed/<slug>/repo-dna.md`, registering `/radar` watchlock, and passing `iwish sync` + `iwish gate` (`0ms` skip on downstream handoffs — **do NOT invoke** `skill-architect-and-migrator`, `code-tdd`, or `audit-360`).
   - **Any Mutating Integration (`ENRICH_EXISTING | LAZY_SKILL_PACK | COMPOSITE_FLOW_ADAPTER | FULL_MERGE | DUAL_TRACK_ABSORB_AND_OPT_IN_CHALLENGER | WRAP_AS_PLUGIN`):** After explicit user approval via `ask_question`, execute the 3-stage handoff:
     1. **`/skill-architect-and-migrator` (Stage H1 — 6-Unit Placement & Gate 9 Pre-Flight):** Read `iwish://protocol/skill-flow-and-binding-spec.md`, assign each delta to the correct 6-Unit target (keep generic mechanisms like `/arena` pure; place workflow-specific arms on Composite `step_overrides` + `optional_ecosystem_repos`), and satisfy `schemas/bindings.schema.json` + Gate 9 metadata (`tech_volatility`, `consumes_knowledge_tiers`, `upstream_repo`, `dual_track_sync`).
     2. **`/code-tdd` (Stage H2 — Runtime Wiring & `RED -> GREEN` Tests, whenever `src/` or `bindings` behavior changes):** Wire live Plane B consumers (`0` dead YAML keys; enforce `require_user_installed` in `JITBindingResolver`/`FlowSpecEngine`/`ControlPlaneServer` using canonical `mcp:<id>` arm IDs) and prove both installed and uninstalled paths via `RED -> GREEN` tests.
     3. **`/audit-360` (Stage H3 — Verification Closeout):** Audit `iwish skill validate`, live `iwish brief`, Control Plane snapshot parity, `iwish viz` (`LIVE_DYNAMIC`), `iwish sync`, `iwish verify static`, and all framework gates.

## 3. References
- [agent-usage-flow-dissection.md](references/agent-usage-flow-dissection.md)
- [rap-5-phase-and-book-topology.md](references/rap-5-phase-and-book-topology.md)
