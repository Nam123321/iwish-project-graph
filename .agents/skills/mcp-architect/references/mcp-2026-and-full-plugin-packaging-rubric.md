# Reference: 2026 MCP Protocol, OAuth 2.1 / PEP Security & Dual Full-Plugin Packaging Rubric (`mcp-architect`)

## 1. 2026 MCP Protocol Compliance Checklist
| Pillar | 2026 Production Standard | Non-Compliant Anti-Pattern (Reject) |
| :--- | :--- | :--- |
| **Transport** | Streamable HTTP (`POST /mcp` + optional SSE stream, `Origin` check, `MCP-Session-Id`) for remote; `STDIO` for local sandboxed binaries | Deprecated legacy dual-endpoint SSE or unauthenticated `0.0.0.0` HTTP bind |
| **Auth & OAuth 2.1** | OAuth 2.1 + PKCE + `RFC 9728` Protected Resource Metadata + CIMD; strict audience validation | Raw static API keys in prompt/URL, or **Token Passthrough** forwarding client tokens verbatim to downstream APIs |
| **Elicitation & Async** | Structured Elicitation (Form/URL) for missing human params; Async Task handle (`task_id` + poll/cancel) for jobs `> 10s` | Blocking HTTP tool calls `> 60s` or hallucinating missing user inputs |
| **Tool Annotations & Apps** | Every tool declares `readOnlyHint`, `destructiveHint`, `idempotentHint`, `openWorldHint`; UI surfaces declare `io.modelcontextprotocol/ui` | Unannotated mutating tools or 20KB raw JSON blobs where a scoped view/MCP App belongs |
| **Intent Footprint (`SFR`)** | Coarse-grained Business Intents (`single_core_port`), `SFR <= 0.20`, eager tools `<= 12`, `max_items <= 50` | 1:1 OpenAPI-to-MCP auto-dump exposing 80+ CRUD endpoints into system prompt |

## 2. PEP Gateway & Supply-Chain Defense
1. **Per-Tenant `tools/list` Filtering:** Never advertise admin/destructive tools to read-only principals; enforce server-derived `tenant_id` on every tool execution (never trust client-supplied `tenant_id`).
2. **Tool Schema SHA-256 Pinning:** Hash tool names, descriptions, and JSON schemas at lock time; halt and alert on unexpected upstream description/schema mutations (anti-rug-pull / tool-poisoning defense).
3. **IDPI Boundary & Error Sanitization:** Wrap untrusted third-party tool outputs in data-only envelopes, scrub secrets/PII, and return LLM-safe semantic error objects with zero internal stack traces or host paths.

## 3. Dual-Harness Full-Plugin Packaging (`server.json` + `.claude-plugin/plugin.json` + Antigravity `plugin.json`)
Package every reusable capability as a complete plugin bundle:
- **`server.json`:** Official MCP Registry descriptor (`name`, `version`, `repository`, `packages`/`remotes`, `transport`, `environment_variables` with `is_secret: true`).
- **`.claude-plugin/plugin.json` & Antigravity `plugin.json`:** Declare `mcpServers`, bundled `skills/*/SKILL.md` (with negative routing), `commands/`, and golden eval smoke tests so users install once and gain tools + playbooks + guardrails together.
- **Tech-Volatility Watch:** Because MCP specs evolve rapidly (`tech_volatility: high`), register `mcp-architect` and custom server specs in `/radar --scope skills` to catch protocol revisions early.
