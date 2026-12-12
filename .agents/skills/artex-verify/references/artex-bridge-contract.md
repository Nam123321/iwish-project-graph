# ARTEX Standalone Bridge Contract & DevSecOps Trigger Guide

## 1. Standalone Deployment & AGPL-3.0 Legal Isolation Boundary
`BaaRai/ARTEX` is licensed under **AGPL-3.0** (root `LICENSE`), runs on a Go + PostgreSQL + Next.js + Docker/Kubernetes + MITM egress proxy stack, and operates as an autonomous dynamic security tester.
- **Why standalone-only:** Keeping ARTEX outside `Iwish-2.0` avoids AGPL-3.0 copyleft coupling, preserves I-Wish's lightweight zero-build Python `>=3.12` SDLC runtime, and keeps offensive pentest containers strictly isolated from the development workspace.
- **Integration boundary:** I-Wish 2.0 and ARTEX communicate ONLY via clean JSON artifacts (`.iwish/state/artex/target-contract.json` out, `.iwish/state/artex/findings-redacted.json` back) — never by importing ARTEX source code or bundling ARTEX Dockerfiles inside I-Wish.

## 2. User Configuration Contract (`.iwish/artex.yaml`) & Trigger-Point Trade-Offs
Copy `templates/runtime/artex.yaml.example` to `.iwish/artex.yaml` in any project where you want to enable external ARTEX runs.

### Supported Trigger Points (`hook_points`)
| Trigger Point | Recommended Setting | Scope Mode | Trade-Off & Cost Profile |
| :--- | :--- | :--- | :--- |
| **`staging`** | `true` | Newly deployed staging build | Ideal pre-QA/post-deploy dynamic sweep after functional staging smoke passes. |
| **`release`** | `true` | `full_staging` (all portals + auth/billing/API surfaces) | Highest confidence before production cutover; justifies 15–60 min runtime & LLM cost. |
| **`wave_end`** | `false` by default (opt-in) | `diff_scoped_routes` ONLY (routes/entities added in that Epic wave) | **Warning:** Full pentest after every dev wave is too slow & expensive. Only enable `wave_end` when scoped strictly to high-risk waves (Auth, Tenant Isolation, Billing, File Upload). |
| **`manual`** | `true` | Operator-selected routes | Run ad-hoc via `/artex-verify` before major demos or external audits. |

## 3. Target Contract JSON Schema (`.iwish/state/artex/target-contract.json`)
Emit a minimal, secret-free Target Contract derived strictly from Hubs (`DATA_AND_API.md`, `DESIGN.md`, `SECURITY_AND_OPS.md`):
```json
{
  "schema_version": "1.0",
  "project_slug": "<project_slug>",
  "trigger_point": "staging | wave_end | release | manual",
  "scope_mode": "diff_scoped_routes | full_staging",
  "environment": "staging",
  "target_urls": ["https://staging.example.internal"],
  "in_scope_routes": [
    {"method": "POST", "path": "/api/v1/resource", "auth_role": "member", "source_anchor": "[@api:API-01]"}
  ],
  "out_of_scope_paths": ["/healthz", "https://prod.example.com"],
  "test_account_placeholders": [
    {"role": "tenant_a_user", "secret_env_ref": "STAGING_TEST_USER_A_TOKEN"},
    {"role": "tenant_b_user", "secret_env_ref": "STAGING_TEST_USER_B_TOKEN"}
  ],
  "requires_operator_approval": true
}
```
Never store raw passwords, bearer tokens, or private keys inside `target-contract.json`; store only environment variable references for the operator's isolated staging test accounts.

## 4. Operator Guardrails & Known Upstream Caveats (`#966/#967/#969`)
When launching ARTEX externally (`BaaRai/ARTEX` pinned baseline `b53eccd`):
1. **Verify `approved_by_operator=true` in ARTEX UI:** Agent-discovered subdomains/routes in ARTEX stay coverage-only (`#968`); never relax operator scope approval.
2. **Container Path & Sandbox Caveat (`#969`):** Under `ARTEX_SANDBOX=required`, verify upstream worker containers properly mount/resolve skill wordlists rather than failing silently on missing `/app/skills/...`.
3. **Command Guard Caveat (`#966/#967`):** Because upstream shell AST wrappers have known fail-open edges on `su -c` / deep nesting / encoded pipes, always run ARTEX workers inside dedicated non-root, cap-dropped containers isolated from workstation credentials and production VPCs.
4. **Never auto-install host packages:** Do not pipe remote shell installers (`curl ... | sh`) through I-Wish; install and patch ARTEX independently via its own release channel.

## 5. Redacted Findings Ingestion, `/interrogate` Repro & `/fix-bug` Closed-Loop Protocol
1. **Redaction & Provenance Gate:** Accept only ARTEX findings verified with captured traffic (`prove_goal` when `require_prove_goal_traffic_evidence: true`), filter out `false_positive` / `duplicate` / severity below `min_finding_severity`, and scrub `Authorization`, `Cookie`, API keys, and PII before writing `.iwish/state/artex/findings-redacted.json`.
2. **Causal Proof First (`/interrogate`):** Turn each imported finding into a local deterministic failing test or HTTP repro command against the codebase (`PROVEN_ACT_ON | DISPROVEN_DISMISSED`).
3. **Defect Closure (`/fix-bug`):** Implement RED-to-GREEN fixes plus 3-hop sibling pattern sweeps, sync security assumptions back to `specs/SECURITY_AND_OPS.md` via `iwish sync --from-code`, verify `iwish gate`, and record final closure status in `.iwish/receipts/artex-latest.receipt.json`.

## 6. Standalone ARTEX Docker/Egress Isolation Runbook & Config Dry-Run Checklist

### Standalone Environment Deployment Checklist
1. **Separate Host / VM / Compose Stack:** Deploy `BaaRai/ARTEX` strictly in its own dedicated directory/VM outside every I-Wish project repository (preserving root `AGPL-3.0` boundary).
2. **Strict Network Egress Policy:** Restrict worker egress proxy allowlists exclusively to dedicated `staging` test hostnames/CIDRs; explicitly block private developer workstation LANs, cloud metadata `169.254.169.254/32`, and all `production` endpoints.
3. **Container Hardening (`#966/#967/#969` Mitigations):**
   - Run workers non-root (`uid 10001`) with `cap-drop ALL` and read-only rootfs where supported.
   - Verify skill/wordlist mounts inside `artex-worker` before launching runs under `ARTEX_SANDBOX=required` (`#969`).
   - Do not rely solely on shell AST wrappers inside workers (`#966/#967`); rely on network/OS container isolation and never mount `~/.ssh`, cloud credentials, or host Docker sockets into workers.

### `.iwish/artex.yaml` Dry-Run Validation Checklist (Before Every Trigger)
Verify these 5 invariants (also enforced automatically via `iwish artex doctor --json`) whenever enabling or modifying `.iwish/artex.yaml`:
1. `enabled` is boolean (`true` only after standalone ARTEX health check succeeds).
2. `allowed_environments` excludes `"prod"` / `"production"` when `forbid_production_without_signed_sow: true`.
3. `wave_end_mode` stays `"diff_scoped_routes"` if `hook_points.wave_end: true` (preventing expensive full scans on routine dev waves).
4. `require_hitl_scope_confirmation: true` and `require_prove_goal_traffic_evidence: true` remain enabled.
5. `auto_redact_secrets: true` remains enabled so imported findings never leak bearer tokens, cookies, or API keys into `.iwish/` receipts.
