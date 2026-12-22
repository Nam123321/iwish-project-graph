---
name: mcp-architect
version: "2.10.0"
category: architecture
aliases:
  - build-mcp
  - mcp-plugin-architect
  - audit-mcp
description: "Designs, packages, and audits 2026 MCP servers and dual-harness full plugins into specs and manifests. Use when building or hardening MCP servers. For skill authoring use skill-architect-and-migrator."
use_when:
  - "Designing, building, packaging, or security-auditing an MCP server (`Streamable HTTP` or `STDIO`) and its dual-harness Full Plugin bundle (`Tools + Skills + Playbooks + MCP Apps`)"
  - "Hardening an MCP surface against IDPI, tool-schema rug-pulls, OAuth token passthrough, or REST-to-tool context bloat (`SFR > 0.20`)"
do_not_use_when:
  - "Simply invoking an already-installed native harness MCP plugin (rely on native host lazy-load + `AGENTS.md §1.2` Post-Plugin SSOT Sync)"
  - "Authoring pure I-Wish domain skills or GL-4 composite flows without an MCP server (use `skill-architect-and-migrator`)"
provides_contracts:
  - file:specs/architecture/mcp-server-spec.md
  - anchor:[@adr:MCP-SERVER-ARCH]
outputs:
  - specs/architecture/mcp-server-spec.md
  - server.json
consumes_contracts:
  - file:specs/ARCHITECTURE.md
  - file:specs/SECURITY_AND_OPS.md
default_tools:
  - "Dual-Surface Plane B tools: `iwish_discover`, `iwish_reference_slice`, `iwish_context_index(action=\"radar_shortlist\")`, `iwish_verify_static_check` (V10 MCP) or `iwish harness inventory`, `iwish radar shortlist`, `iwish verify static` (Headless CLI)"
  - "Read-only codebase inspection (`rg`, `read_file`) and file editing (`write_file`, `edit_file`)"
references:
  - references/mcp-2026-and-full-plugin-packaging-rubric.md
---

# `mcp-architect` — 2026 MCP Server, Security Gateway & Dual Full-Plugin Architect

## 1. Primary Goal & Build-vs-Consume Boundary
Design, build, package, and security-audit production **2026 Model Context Protocol (MCP) servers** and **Full Plugins** (`Tools + Skills + Playbooks + MCP Apps`) into `specs/architecture/mcp-server-spec.md` (`[@adr:MCP-SERVER-ARCH]`) and `server.json`.
- **Zero-Redundancy Native Consume Rule:** Never duplicate native harness MCP consumption mechanics (`tool_search`, OAuth sign-in cards, plugin toggles). Use `iwish harness inventory` (`HostMCPInventory`) to inspect active `capability_slots`, and use `mcp-architect` strictly for **building, packaging, wrapping, or security-auditing** MCP servers & plugins.
- **GoodAIList Ecosystem Check:** Before building a custom MCP server from scratch, check existing servers via `iwish radar shortlist --artifact-type mcp_server --search "<domain>"` (with 3-Gate anti-hype verification) to confirm build vs wrap.

## 2. 2026 MCP Architecture, Security & Dual-Packaging Floor
1. **Protocol & Transport Modernization (2026 Baseline):**
   - Prefer **Streamable HTTP** (with strict session `MCP-Session-Id` & `Origin` header mirroring/validation and SSE streaming when needed) for remote/multi-tenant servers, and **STDIO** strictly for local single-user binaries.
   - Support **Elicitation** (Form & URL modes) for interactive user input and **Async Tasks** (`202` + status polling/progress notifications) for long-running jobs instead of blocking tool calls past timeout ceilings.
   - Support **MCP Apps** (`io.modelcontextprotocol/ui`) when rich interactive UI beats text dumps, and annotate every tool accurately with `readOnlyHint`, `destructiveHint`, `idempotentHint`, and `openWorldHint`.
2. **Zero-Trust Auth & PEP Security Gateway:**
   - Enforce **OAuth 2.1 + PKCE + Protected Resource Metadata (`RFC 9728`) + CIMD**; strictly forbid **OAuth Token Passthrough** (validate audience/issuer at the MCP Resource Server and exchange scoped tokens cleanly).
   - Enforce Policy Enforcement Point (**PEP**) filtering on `tools/list` per caller RBAC/tenant scope, SHA-256 tool schema pinning against rug-pull mutations, `< 50ms` middleware ceilings (Idempotency `400/409` + `24h` TTL, fail-closed rate limits, `5m` anti-replay), and **IDPI Output Delimiters** (`0` stack traces or hidden prompt injections).
3. **Intent Aggregation & Dual-Harness Full-Plugin Packaging:**
   - Collapse noisy 1:1 CRUD REST endpoints into coarse-grained Business Intent tools keeping **`SFR <= 0.20`** and active eager tools `<= 12` (`max_items <= 50`, `max_chars <= 5000`, `single_core_port`).
   - Emit Registry-compliant **`server.json`** alongside dual plugin manifests (`.claude-plugin/plugin.json` + Antigravity `plugin.json`) bundling `MCP + Skill + Playbook + Golden Eval`.
4. **Worktree-Safe Config & Tri-State Transport Contract (`ADR-006` / `G-WORKTREE-CONFIG-SSOT`):**
   - Any MCP wrapper or adapter persisting project settings MUST declare `config_tier: team_policy | shared_overlay | worktree_local` and read/write exclusively through Layer-0 `paths.read_project_config()` / `paths.write_project_config()` (`<git-common-dir>/iwish/local.yaml` for per-machine overlays; never ad-hoc `project_root / ".iwish/<tool>.yaml"` writes).
   - Declare both `capability_slot` (e.g., `cap:security-audit`, `cap:design-canvas`, `cap:call-graph`) and `cli_fallback` so headless verification stays operational whenever a host MCP exposes `tool_names: []`.

## 3. References (Progressive Disclosure)
- [2026 MCP Protocol, OAuth 2.1 / PEP Security & Dual Full-Plugin Packaging Rubric](references/mcp-2026-and-full-plugin-packaging-rubric.md)
