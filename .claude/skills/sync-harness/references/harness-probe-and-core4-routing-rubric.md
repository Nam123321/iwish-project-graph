# 4-Harness Probe, Native Superpower Mounts, 3-Tier Diff Triage, 4-Gate Bounty & Core-4 Routing Rubric (`sync-harness`)

> **Canonical Reference:** Supports `skills/sync-harness/SKILL.md` (`aliases: ["model-catalog-sync", "harness-sync", "models-sync"]`, `[@adr:ADR-MODEL-ROUTING]`) and Plane B modules `src/iwish/harnesses/detector.py` + `src/iwish/harnesses/model_router.py` + `src/iwish/runtime/model_option_presenter.py`.

---

## 1. 4-Harness Detection & Native Superpower Mount Verification Matrix
All 4 harnesses are probed declaratively from `src/iwish/harnesses/*.yaml` using 3-layer merge (`Adapter Preset < Live Probe < User Override` from `.iwish/harness-overrides.yaml`):

| Harness ID | Probe Markers (`probe_spec`) | Derived Mount Targets (Compiled from Canonical `skills/` & `agents/`) | Native Superpowers & MCP Config |
| :--- | :--- | :--- | :--- |
| **`antigravity`** | `Antigravity.app/Contents/Info.plist`, `agentapi` / `agy` CLI, `ANTIGRAVITY_*` env | `.agents/skills` (symlink dirs), `.agents/agents/*.md` (Adapter Transform-Mount: explicit `tools:` + `GUARD-SURFACE-01` `model:`) | `swarm`, `invoke_subagent`, `chrome-devtools-mcp`, `.iwish/tooling-registry.yaml` |
| **`claude_code`** (`claude`) | `Claude.app/Contents/Info.plist`, `claude` CLI, `CLAUDECODE` / `CLAUDE_CONFIG_DIR` | `.claude/skills`, `.claude/agents/*.md` (Adapter Transform-Mount: `disallowedTools: Write, Edit` for read-only), `.claude/rules/*.md` | `Task(worktree)`, `claude ultrareview`, `.mcp.json`, `.claude/settings.json` hooks |
| **`codex`** | `Codex.app/Contents/Info.plist`, `codex` CLI, `CODEX_SANDBOX` / `CODEX_THREAD_ID` | `.agents/skills`, `.codex/agents/*.toml` (Adapter Transform-Mount: TOML `sandbox_mode = "read-only"` / `"workspace-write"`) | `codex exec --ephemeral`, `codex review`, `spawn_agent`, `.codex/mcp.json`, `.codex/hooks.json` |
| **`cursor`** | `Cursor.app/Contents/Info.plist`, `~/.cursor`, `cursor` CLI, `CURSOR_TRACE_ID` | `.cursor/rules/*.mdc` (`mdc_compile`), `.cursor/agents/*.md` (Adapter Transform-Mount: `readonly: true` for read-only) | `background_agent`, `.cursor/mcp.json`, `.cursor/hooks.json` |

**Mount Hygiene & Read-Only External Skill Discovery Rule:** Never author or edit skills/agents directly inside `.agents/`, `.claude/`, `.cursor/`, or `.codex/`, and treat external `native_skill_globs` (`~/.gemini/**`, `~/.claude/**`, `~/.codex/**`, `~/.cursor/**`) as read-only (`0` writes or pruning outside repo mounts). Author canonical skills in `skills/` and `agents/`, then run `iwish_sync_ssot` (`iwish harness sync` / `iwish skill sync`) to refresh derived mounts, keep tracked `.iwish/skill-registry.yaml` machine-agnostic, and update `.iwish/state/skill-catalog.json` + `.iwish/state/reports/harness-leverage-report.md` via the 4-Gate Quarantine & `SkillArchitectEngine.normalize_native_skill_for_jit()` pipeline (`QUARANTINED_LEGACY_OR_SHADOW`, `HARNESS_INTERNAL_RESTRICTED` with `never_inject_jit: true`, `TIER_A_HIGH_LEVERAGE | TIER_B_ON_DEMAND | TIER_C_DORMANT_DOMAIN_MISMATCH`, and `~/` tilde redaction).

---

## 2. Core-4 Tiers, 12 Sub-Roles & `effort: auto` + `min_effort` Floor
All 12 canonical sub-roles resolve through the Core-4 capability tiers without hardcoded effort ceilings:

| Core-4 Tier | Canonical Sub-Roles | Default `effort` | Optional `min_effort` Floor | `allow_weaker_fallback` |
| :--- | :--- | :--- | :--- | :--- |
| **`planner`** | `planner`, `architect`, `strategic_author`, `learning` | `auto` | Optional (`high` on `architect` / high-CS tasks via `cs_boost_effort`) | `true` |
| **`builder`** | `builder`, `default` | `auto` | None (scales dynamically with task CS) | `true` |
| **`auditor`** | `auditor`, `security`, `sentinel` | `auto` | **`high`** (mandatory floor) | **`false`** (never downgrade) |
| **`scout`** | `scout`, `cleanse`, `decision` | `auto` | None (`cleanse` may opt into lightweight defaults when safe) | `true` |

**Platform `"inherit"` & Fallback Invariant:**
- `"inherit"` is valid **exclusively** for `antigravity` in-turn subagent calls (`allowed_models: [inherit, flash_lite, flash, pro]`).
- For `claude_code`, `codex`, and `cursor`, `PlatformModelRouter.resolve_fallback_chain` resolves concrete platform model IDs (`intra_harness_fallback_chain`) and respects `clamp_effort(harness_id, requested_effort)`.

---

## 3. 3-Tier Diff Triage on Harness or Catalog Shifts

| Triage Tier | Trigger Conditions | Automated / Interactive Action |
| :--- | :--- | :--- |
| **Tier 1 (`Additive / Non-Breaking`)** | New model IDs, shorthand aliases, live quota telemetry, or additive `platform_native_skills` | Auto-compile `.iwish/state/model-catalog.json` (`iwish models sync-catalog`), refresh `.iwish/harness-profile.yaml` (`iwish harness sync`), and sync mounts (`iwish skill sync`). |
| **Tier 2 (`Stale Binding / Mount Drift`)** | `stale_bindings` non-empty in `sync_catalog()`, `"inherit"` leaked to non-`antigravity` harness, or stale symlinks/`.mdc` in `.agents`/`.claude`/`.cursor`/`.codex` | Remap via `intra_harness_fallback_chain` or `Unified Inline Ask` (`--select-model`), re-run `iwish skill sync` + `iwish check`. |
| **Tier 3 (`Breaking / Governance / Bounty`)** | Shift alters `auditor`/`security`/`sentinel` `min_effort` or `allow_weaker_fallback: false`, drops `clean_room_isolation_flags`, or introduces a promotable platform capability | Escalate to **4-Gate Capability Bounty** (`iwish harness bounty`) + `party-mode` Gate 4 before promoting. |

---

## 4. 4-Gate Capability Bounty Checklist (`/harness-sync`)
1. **Gate 1 — Live Binary Proof:** `subprocess.run(probe_cmd, timeout=5.0)` returns `exit_code == 0` with recorded `stdout_sha256`.
2. **Gate 2 — AST / Capability Delta:** `ast_delta_pct >= min_ast_delta` (default `20.0%` from `GovernancePolicyLoader.get_bounty_min_ast_delta()`).
3. **Gate 3 — Downstream Consumer Binding & Static Verification:** `>= 1` existing adapter YAML or `SKILL.md` in `downstream_consumers` verified on disk, plus `iwish_verify_static_check` / `iwish_verify` (`iwish skill validate` / `iwish check`) passes cleanly.
4. **Gate 4 — Mandatory `/party-mode` Socratic Gate & `Unified Inline Ask`:** Requires `.iwish/receipts/bounty-socratic-<id>.json` or `party-evolution.capability_bounty_socratic_gate.receipt.json` (`GUARD-BOUNTY-CIRCUIT-BREAKER` protected) plus user confirmation via `Unified Inline Ask` before emitting `.iwish/receipts/bounty-<id>-<hash>.receipt.json`.

---

## 5. Standalone-First Parity & Dual-Surface Command Map
- **Degraded Inputs (`degraded_inputs`):** When `.iwish/harness-profile.yaml`, `.iwish/agent-model-routing.yaml`, or `.iwish/state/model-catalog.json` is absent, probe `src/iwish/harnesses/*.yaml` directly and bootstrap valid YAML defaults on write.
- **Interactive MCP (`iwish-mcp`):** `iwish_sync_ssot`, `iwish_flow_step` / `iwish_flow_route`, `iwish_context_index`, `iwish_verify_static_check`, `iwish_verify_gates_run`, `iwish_verify` (`legacy_8` compat aliases remain supported).
- **Headless CLI:** `iwish harness probe`, `iwish harness sync`, `iwish harness bounty --capability-id <id> --probe-cmd <cmd> --ast-delta <pct> --consumers <path>`, `iwish models status`, `iwish models sync-catalog`, `iwish models --select-model`, `iwish skill sync`, `iwish check`.
