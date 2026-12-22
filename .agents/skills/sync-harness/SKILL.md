---
name: sync-harness
version: "2.10.0"
aliases:
  - model-catalog-sync
  - harness-sync
  - models-sync
category: model-governance
binds_flow: sync-harness
control_mode: outer_wall_free_loop
default_hitl_profile: milestone
description: "Synchronizes multi-harness skill mounts, Core-5 agents, native hooks, and tool registries across Antigravity, Claude Code, Codex, and Cursor workspaces. Use when configuring IDE environments. For hubs use sync-hub."
composes_skills:
  - skill-architect-and-migrator
use_when:
  - "Probing installed harnesses (`antigravity`, `claude`, `codex`, `cursor`), syncing derived mounts (`.agents`, `.claude`, `.cursor`, `.codex`), `HostMCPInventory`, and `iwish-mcp` (`--surface v10`)"
  - "Syncing LLM model catalogs, running the interactive `--select-model` picker with live quota percentage, verifying Cross-Vendor Judge routing (`PlatformModelRouter`), running 3-Tier Diff Triage, or executing 4-Gate Capability Bounties"
do_not_use_when:
  - "Designing schemas/APIs (`data-contract`), UI systems (`design-portal-workbench`), or capacity ADRs (`architect`)"
  - "Synchronizing the 8 Core project Hubs (`sync-hub`)"
reads_hubs:
  - .iwish/agent-model-routing.yaml
  - .iwish/harness-profile.yaml
  - .iwish/tooling-registry.yaml
  - .iwish/runtime-governance.yaml
mutates_hubs:
  - .iwish/agent-model-routing.yaml
  - .iwish/harness-profile.yaml
  - .iwish/skill-registry.yaml
required_anchors:
  - '[@adr:ADR-MODEL-ROUTING]'
provides_contracts:
  - schema:model-catalog.v2
  - schema:harness-profile.v2
  - anchor:[@adr:ADR-MODEL-ROUTING]
outputs:
  - .iwish/harness-profile.yaml
  - .iwish/agent-model-routing.yaml
  - .iwish/state/model-catalog.json
  - .iwish/state/skill-catalog.json
consumes_contracts:
  - schema:harness-adapter.v2
default_tools:
  - "Dual-Surface Plane B tools: `iwish_sync_ssot`, `iwish_harness_inventory`, `iwish_harness_install_mcp`, `iwish_context_index`, `iwish_verify_static_check`, `iwish_verify` (Interactive V10 MCP) or `iwish harness probe|sync|bounty|inventory|install-mcp|bind-companion`, `iwish models status|sync-catalog|ingest-live-catalog|--select-model`, `iwish skill sync|validate`, `iwish cli status|setup`, `iwish check` (Headless CLI)"
  - "Native workspace inspection of `src/iwish/harnesses/*.yaml` and derived mount directories"
references:
  - references/harness-probe-and-core4-routing-rubric.md
---

# `sync-harness` — V10 Multi-Harness Mount, MCP Inventory & Model Routing Synchronizer

## 1. Primary Goal & Wave-Stepped Execution
Maintain a zero-hardcode, empirically probed registry of installed harnesses, exposure-tiered skill mounts (`mount_tier: auto`, Tier-0 `<= 3,600` chars + SQLite FTS5 `jit-index.db`), Core-5 agents, lifecycle hooks, `HostMCPInventory`, and Cross-Vendor Core-4 model routing across **`antigravity`**, **`claude` (`claude_code`)**, **`codex`**, and **`cursor`** (`[@adr:ADR-MODEL-ROUTING]`).
- **Wave-Stepped Dispatch (`Pattern 5.3`):** Run `iwish brief sync-harness` to load Node 1 (Probe & Compile), require concise `mode:return-to-caller` worker receipts (record 1-line `skip_rationale` if skipped), and advance fail-closed via `iwish brief sync-harness --wave next` to Node 2 (`skill-architect-and-migrator` parity audit).
- **Standalone-First Parity:** Bootstraps safely from `src/iwish/harnesses/*.yaml` even when `.iwish/harness-profile.yaml` or `.iwish/agent-model-routing.yaml` is missing (`degraded_inputs` logged).

## 2. Four-Pillar V10 Harness Governance Floor
1. **Empirical 4-Harness Probe & Exposure-Tiered Mounts:** Merge `Adapter Preset < Live Probe < User Override` (`iwish harness sync`), compile Core-5 agents + 4/4 native hooks + Tier-0 mounts (never edit `.agents`/`.claude`/`.cursor`/`.codex` directly), scan external `native_skill_globs` read-only through the 4-Gate Quarantine filter (including live `disable-model-invocation: true` `manual_trigger_superpowers` discovery synced into `.iwish/harness-profile.yaml` for Copy-Paste Handoff), and emit `.iwish/state/reports/harness-leverage-report.md`.
2. **V10 `HostMCPInventory`, `install-mcp` & 4-Tier Native-First Precedence:** Audit host MCPs via `iwish_harness_inventory` (`iwish harness inventory`), install/upgrade `iwish-mcp` with timestamped `.bak` backup via `iwish_harness_install_mcp` (`iwish harness install-mcp --global --surface v10`), bind companions via `iwish harness bind-companion`, and enforce `Tier 1 Native Superpowers -> Tier 2 Official Plugins/MCP -> Tier 3 External CLIs (agy/claude/codex/omp/pi) -> Tier 4 Plane B`.
3. **Core-4 Routing, Cross-Vendor Judge Check (`pstack/setup-pstack`) & Auth Compliance:** Route all 12 sub-roles with `effort: auto` (`min_effort: high` + `allow_weaker_fallback: false` on `auditor`/`security`/`sentinel`), restrict `"inherit"` exclusively to `antigravity`, verify via `PlatformModelRouter.verify_cross_vendor_judge_routing()` that judge vendor differs from builder vendor when `>= 2` vendors exist and every model ID exists in live catalog, and enforce `G-GEMINI-AUTH-COMPLIANCE` + `G-NO-SECRET-IN-CHAT` (`pbpaste | iwish setup set-env-key --var ... --stdin`).
4. **3-Tier Diff Triage, 4-Gate Capability Bounty & `Unified Inline Ask`:** Auto-sync Tier 1 additive shifts, repair Tier 2 stale bindings/mounts, and escalate Tier 3 breaking/bounty shifts via `iwish harness bounty` + `/party-mode` Gate 4 + `Unified Inline Ask` (with `(Recommended)` first, pause-to-read option, and Manual Input; full matrices in [4-Harness Probe, Native Superpower Mounts, 3-Tier Diff Triage, 4-Gate Bounty & Core-4 Routing Rubric](references/harness-probe-and-core4-routing-rubric.md)).

## 3. References (Progressive Disclosure)
- [4-Harness Probe, Native Superpower Mounts, 3-Tier Diff Triage, 4-Gate Bounty & Core-4 Routing Rubric](references/harness-probe-and-core4-routing-rubric.md)
