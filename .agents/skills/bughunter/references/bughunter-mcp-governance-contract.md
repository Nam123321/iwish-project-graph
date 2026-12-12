# Reference: `bughunter` MCP Permission Matrix, SOW HITL Gate & SDLC Handoff (`MCP-WRAPPER-GOV-v1`)

## 1. Two-Tier Allowlist Matrix (`bh` MCP Server)

| Tool Name | Tier | Default Profile | Purpose | Hard Constraints |
| :--- | :---: | :--- | :--- | :--- |
| `bh_detect_project` | Tier-1 (`readOnlyHint`) | `defensive` | Stack + drift fingerprint into `.bughunter/project-profile.yaml` | Read-only repo inspect; never installs `rg` or dependencies silently |
| `bh_surface_map` | Tier-1 (`readOnlyHint`) | `defensive` | Hybrid AST route/auth/handler attack-surface map | Path confined to `project_root`; capped summary output |
| `bh_skill_slice` | Tier-1 (`readOnlyHint`) | `defensive` | Retrieve H2/H3 `FTS5` AppSec verification slices | Blocked fail-closed (`ELICITATION_REQUIRED`) on unconfirmed offensive slices |
| `bh_scan_agent_and_leaks` | Tier-1 (`readOnlyHint`) | `defensive` | Dual-signal secret entropy + MCP/agent poisoning + baseline diff | Must redact all secret values before persistence; IDPI data-only handling |
| `bh_closure_audit` | Tier-1 (`readOnlyHint`) | `defensive` | Audit ledger completeness and mandatory `## Not tested` disclosure | Must list all untested routes/profiles transparently |
| `bh_scope_validate` | Tier-2 (`HITL-Gated`) | `authorized-pentest` | Validate domain/wildcard/CIDR allowlist + deny-wins + resolved IP pinning | Fail-closed if SOW unconfirmed or target touches `PROHIBITED PORTS` |
| `bh_verify_finding` | Tier-2 (`HITL-Gated`) | `defensive` (local mock/unit) / `authorized-pentest` (live target) | Replay Oracle defeating soft-404 and encoded-XSS false positives | Live HTTP/network replay requires explicit HITL SOW + `bh_scope_validate` PASS |

## 2. Fail-Closed SOW HITL Escalation & Kill-Switch
- Any request involving `authorized-pentest` or live network traffic triggers `Unified Inline Ask` showing: exact target URLs/CIDRs, SOW scope constraints, excluded paths, and `(Recommended)` defensive-only safe option first.
- Halt immediately (kill-switch) on:
  - Unexpected upstream tool names/schemas outside the 7 `bh_*` tools (`OWASP MCP03` rug-pull protection).
  - Unredacted credential output or `PROHIBITED PORTS` reference.
  - IDNA-2008 / SSRF / DNS-rebinding drift reported by `bh_scope_validate`.

## 3. SDLC Integration Matrix & Redacted Receipt Contract

### 3.1 SDLC Attachment Modes
- **`audit-360` (Wave 1 Parallel Leaf):** Executes Tier-1 `defensive` (`bh_detect_project` -> `bh_surface_map` -> `bh_scan_agent_and_leaks` -> `bh_closure_audit`) in parallel with `code-review`; findings enter Wave 2 (`interrogate` + `iwish review adjudicate`).
- **`build-story` (Stage S4a) & `build-epic` (Stage E2):** Runs via `capability_mode: arena_graft`, `capability_arms: [fast-anything, iwish-bughunter]` in read-only `defensive` mode and merges (`grafts`) verified AppSec findings into the Story/Epic review report.
- **`interrogate` (`M4` Proof Court):** Invokes `bh_verify_finding` (replay oracle) + `bh_closure_audit` as optional `assist` evidence on security claims.
- **`ship-verify` (Stage 5 Post-QA):** Optional `defensive` surface verification or SOW-confirmed `authorized-pentest` staging check before PR closeout.
- **`fix-bug` (Downstream Consumer):** Consumes `PROVEN_ACT_ON` findings from `.iwish/receipts/bughunter-latest.receipt.json` or `.iwish/state/audit-360-report.json` to drive RED regression tests, root-cause patches, 3-hop sibling sweeps, and targeted re-verification.

### 3.2 Redacted Output & Receipt Schema
- Persist sanitized findings in `.iwish/state/bughunter/findings-redacted.json` and seal `.iwish/receipts/bughunter-latest.receipt.json` with:
  - `schema_version`, `wrapper_skill: "bughunter"`, `mcp_server: "bh"`, `upstream_repo: "https://github.com/Nam123321/iwish-bughunter"`
  - `profile` (`"defensive"` | `"authorized-pentest"`), `sow_confirmed` (`bool`)
  - `tools_invoked` (list from the 7 allowlisted tools), `redaction_applied: true`
  - `findings` (ID, severity, location, verified proof summary — zero raw tokens/cookies)
  - `not_tested` (`## Not tested` explicit coverage disclosures) and `degraded_inputs`.
