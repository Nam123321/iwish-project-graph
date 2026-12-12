---
name: artex-verify
version: "2.10.0"
category: verification
aliases:
  - artex
  - staging-pentest
  - artex-bridge
description: "Orchestrates opt-in dynamic security tests via external ARTEX at staging, wave-end, or release gates. Use when running external ARTEX pentests. For static audits use audit-360; for QA use ship-verify."
use_when:
  - "User explicitly configures `.iwish/artex.yaml` (`enabled: true`) and wants loose-coupled dynamic pentest verification against an external standalone ARTEX instance at `staging`, `wave_end`, `release`, or `manual` triggers"
  - "Exporting an ARTEX pentest Target Contract artifact for an external non-production staging target after `.iwish/artex.yaml` is enabled"
  - "Ingesting redacted traffic-proven ARTEX findings into `/interrogate` (failing repro) -> `/fix-bug` -> `iwish sync --from-code` closed-loop remediation"
do_not_use_when:
  - "Designing or authoring database tables, ORM models (Prisma, Drizzle, SQLAlchemy), RLS policies, DTOs, or REST/event API endpoint contracts in `DATA_AND_API.md` (use `data-contract`)"
  - "Auditing repository source code, specs, or PR diffs statically inside I-Wish 2.0 (use `audit-360` or `code-review`)"
  - "Verifying functional localhost UI/API acceptance scenarios and button flows (use `ship-verify`)"
  - "Falsifying a single candidate bug report via local executable repro (use `interrogate`)"
  - "Triaging a live production outage or hotfix emergency (use `incident-ops`)"
reads_hubs:
  - specs/DATA_AND_API.md
  - specs/DESIGN.md
  - specs/SECURITY_AND_OPS.md
  - specs/ROADMAP.md
  - .iwish/artex.yaml
  - specs/library/absorbed/baarai-artex/repo-dna.md
mutates_hubs:
  - specs/SECURITY_AND_OPS.md
provides_contracts:
  - file:.iwish/state/artex/target-contract.json
  - file:.iwish/receipts/artex-latest.receipt.json
consumes_contracts:
  - file:.iwish/artex.yaml
  - file:specs/DATA_AND_API.md
  - file:specs/SECURITY_AND_OPS.md
default_tools:
  - "Native file inspection & surgical edit tools (`read_file`, `edit_file`, `write_file`), inline decision prompt (`ask_question` / `Unified Inline Ask`)"
  - "I-Wish Plane B CLI: `iwish artex doctor --json`, `iwish artex export-contract --json`, `iwish artex trigger --confirm-sow --json`, `iwish artex ingest --json`, `iwish sync --from-code`, `iwish gate`, `iwish verify static --changed`"
  - "User-operated external standalone ARTEX panel/API (only after `.iwish/artex.yaml` verification and explicit operator scope approval)"
outputs:
  - .iwish/state/artex/target-contract.json
  - .iwish/state/artex/findings-redacted.json
  - .iwish/receipts/artex-latest.receipt.json
references:
  - references/artex-bridge-contract.md
---

# Loose-Coupled External ARTEX Verification Bridge (`artex-verify`)

## 1. Legal & Architectural Isolation Boundary (`AGPL-3.0` Clean-Room Separation)
`artex-verify` is a **pure orchestration adapter** connecting I-Wish 2.0 to an **independently installed, self-hosted `BaaRai/ARTEX` instance** over loose file/HTTP contracts (`0` AGPL-3.0 Go/Next.js code embedded inside I-Wish, `0` runtime cost when `.iwish/artex.yaml` is absent or `enabled: false`).
- **Fail-Closed Opt-In Activation:** Before touching any network target or exporting contracts, verify `.iwish/artex.yaml` exists and `enabled: true`. If missing or disabled, STOP cleanly and guide the user to copy `templates/runtime/artex.yaml.example` -> `.iwish/artex.yaml`, install ARTEX separately outside the project repository, and select their preferred `hook_points`.
- **Strict Non-Production Isolation:** Never point external ARTEX runs at production data or live customer environments without explicit written operator approval; default `allowed_environments` strictly to `["staging"]`.
- **Single-Runner Independence:** Works standalone via `/artex-verify` or as an optional post-gate trigger after `ship-verify`, `build-epic`, or `devops-ci` when user-enabled.

## 2. Five-Stage Closed-Loop DevSecOps Protocol
1. **Stage 0 — Standalone Installation & Connectivity Prerequisites:**
   - Run `iwish artex doctor --check-health --json` (validating `.iwish/artex.yaml` safety invariants fail-closed without running `curl ... | sh` installers or `sudo` host scripts).
2. **Stage 1 — Trigger-Point & Authorized Scope Gate (`Unified Inline Ask`):**
   - Identify the active trigger checkpoint (`staging` | `wave_end` | `release` | `manual`) and confirm target staging origin(s) via `Unified Inline Ask` BEFORE proceeding.
3. **Stage 2 — Hub-to-Target Contract Export (`.iwish/state/artex/target-contract.json`):**
   - Run `iwish artex export-contract --trigger-point <point> --json` to extract strictly secret-free staging routes & role placeholders from `specs/DATA_AND_API.md`, `specs/DESIGN.md`, and `specs/SECURITY_AND_OPS.md`.
4. **Stage 3 — External ARTEX Execution & Upstream Guardrail Hygiene:**
   - Run `iwish artex trigger --confirm-sow --json` (or `--dry-run` for manual handoff) against the user's isolated external ARTEX instance; enforce `approved_by_operator=true`, `prove_goal` provenance, and `#966/#967/#969` container hygiene.
5. **Stage 4 — Redacted Finding Ingestion & `/interrogate` -> `/fix-bug` Remediation Loop:**
   - Run `iwish artex ingest --findings <raw.json> --json` to filter `false_positive`/`duplicate`/unproven items, redact tokens/headers/PII into `.iwish/state/artex/findings-redacted.json`, seal `.iwish/receipts/artex-latest.receipt.json`, and route actionable defects into `/interrogate` -> `/fix-bug` -> `iwish sync --from-code` -> `iwish gate`.

## 3. References (Point-of-Need Contract)
- [ARTEX Standalone Bridge Contract, Trigger Matrix & Remediation Schema](references/artex-bridge-contract.md)
