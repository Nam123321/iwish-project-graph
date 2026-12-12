# `/bootstrap` Brownfield Full-Scan Protocol, Debt Ratchet & Editorial Spec Review Rubric

> **Purpose:** Canonical reference for onboarding existing brownfield repositories (`bootstrap-existing-project`, `onboard-repo`, `brownfield-init`), preserving 100% of `full-scan-protocol.md` depth, `G-NO-WIPE` preservation, legacy static debt ratcheting, and `editorial_spec_review` quality gates.

---

## 1. Brownfield Context Matrix (`context-light | context-partial | context-rich` x `light | standard | deep`)

### 1.1. Repository Context Classification (`Node 0`)
| Context Tier | Observable Disk Signals | Recommended Default Action |
| :--- | :--- | :--- |
| **`context-light`** | Zero or minimal `specs/`, no `iwish.config.yaml`, raw source directories (`src/`, `app/`, `prisma/`, `package.json`, `pyproject.toml`) only | Initialize `mode: brownfield`, extract AST/schema/route topology, reconstruct Case B1–B3 Atomic FRs, and materialize 8 Core Hubs. |
| **`context-partial`** | Existing `README.md`, `docs/`, OpenAPI/Swagger, ADRs, or partial `specs/` missing `specs/index.yaml` or full 8-Hub anchors | Absorb existing documentation additively (`G-NO-WIPE`), reconcile schema/route parity (`--from-code`), and fill missing Hub spokes. |
| **`context-rich`** | Existing `specs/PRODUCT.md .. ROADMAP.md` or extensive architecture docs alongside active code | Preserve user prose intact (`G-NO-WIPE`), rebuild `specs/index.yaml`, snapshot `.iwish/state/audit-baseline.json`, and run `editorial_spec_review`. |

### 1.2. Scan Depth Tiers (`--depth light | standard | deep`)
| Depth Tier | Scope & Minimum Verification Floor (`>= N`) |
| :--- | :--- |
| **`light`** | `iwish init --mode brownfield` + `iwish cgc build` + `ToolingAndPortRegistry` probe + `.iwish/state/audit-baseline.json` + baseline `PRODUCT.md`, `ARCHITECTURE.md`, `ROADMAP.md` skeletons. |
| **`standard`** *(Recommended)* | Full `light` scope + Case B1–B3 Atomic FR reconstruction (`specs/product/`), `DATA_AND_API.md` (`OWNS/MUTATES/READS` + schema parity), `DESIGN.md` (`host-shell-contract` + DTCG token probe), `iwish sync --from-code`, and `editorial_spec_review`. |
| **`deep`** | Full `standard` scope + `rea` deep module/control-flow reconstruction + `absorb-repo` external SDK knowledge packs + deep `AI_AND_AGENTS.md` / `SECURITY_AND_OPS.md` / `QUALITY_AND_RELEASE.md` spokes + `party-mode` adversarial spec stress-test. |

---

## 2. Non-Negotiable Brownfield Safety Invariants

### 2.1. `G-NO-WIPE` Additive Preservation
- **Never** wipe, truncate, or replace existing user-authored `README.md`, `docs/`, or `specs/*.md` files.
- Merge machine-derived tables and anchors strictly under `<!-- BEGIN AUTO-UPSERT:... --> ... <!-- END AUTO-UPSERT:... -->` blocks or new additive sections; surface semantic conflicts via `Unified Inline Ask` (`hub_sync.on_hub_conflict`).

### 2.2. Legacy Static Debt Ratchet (`.iwish/state/audit-baseline.json`)
- Existing brownfield codebases routinely contain legacy technical debt (`anti_swallow`, `symbol_safety`, `script_path`, unbaselined TypeScript patterns).
- Snapshot existing legacy findings into `.iwish/state/audit-baseline.json` separating `in_scope_findings` (active touched scope) from `baseline_debt_warnings` (`legacy_symbol_and_path_debt`, `findings`).
- Subsequent Story deliveries are strictly gated on **`0` new violations** (`in_scope_findings == 0`), preventing false-positive blocks on untouched legacy modules while ratcheting debt downward over time.

### 2.3. Universal Project Census (`Reference Minimum Floor Only`), `Macro ↔ Meso ↔ Micro` Stratification & `Spec ↔ Code` Reconciliation
- Detect `.iwish/stack-profile.yaml` (`worktree_cache`, languages, ORM, frameworks, test runner) first and inspect readable repository source code directly (never invoke binary reverse-engineering `rea` on readable source code; reserve `rea` strictly for compiled/opaque binary artifacts under `--depth deep`).
- **Universal Blacklist-Only Exclusion & Reference-Only Census (`iwish cgc census` -> `.iwish/state/project-scan-census.json`):**
  1. Never rely on hardcoded project-specific folder allowlists: Plane B honors project `.gitignore`/`.ignore` rules plus universal structural cache markers (`node_modules`, `__pycache__`, `dist`, `build`, `pyvenv.cfg`, `CACHEDIR.TAG`, `.iwish` machine runtime state) while logging every excluded directory in `excluded_dirs_summary` and any non-excluded hidden/tool folders in `hidden_or_tool_roots` (`Zero Silent Skip`).
  2. Treat `reference_hints` (`prose_and_spec_hints`, `contract_and_schema_hints`, `design_and_ui_hints`) strictly as a **Minimum Floor Reference**, NEVER a closed ceiling; Plane A MUST inspect `unclassified_artifacts_by_cluster` (`.pdf`, `.docx`, `.drawio`, `.feature`, `.ipynb`, custom formats), `hidden_or_tool_roots`, and raw source files directly.
- **Plane A `Macro ↔ Meso ↔ Micro` + `Spec ↔ Code` Reconciliation (`.iwish/state/project-health-reconciliation.yaml`):**
  1. Stratify discovered specs and codebase signals into **`Macro`** (Product vision, Personas, Business/Pricing, ADRs, Security/Compliance/FinOps, Value Streams), **`Meso`** (Domain boundaries, Portals, API modules, DB contexts, Epics), and **`Micro`** (Stories, component specs, individual tables/routes/tests).
  2. Classify every item across `ALIGNED`, `SPEC_ONLY_UNIMPLEMENTED` *(preserve into 8 Hubs/Horizon rather than dropping due to unfinished code)*, `CODE_ONLY_UNDOCUMENTED` *(document back into 8 Hubs)*, and `CONFLICT` (`SPEC_VS_CODE` or `SPEC_VS_SPEC`).
  3. **Mandatory HITL Conflict Pause:** Never silently override a spec-vs-code or spec-vs-spec conflict; record open `CONFLICT` entries in `.iwish/state/project-health-reconciliation.yaml` and pause via `Unified Inline Ask` (`hub_sync.on_hub_conflict`) to record the user's explicit `resolution` before promoting Hubs to `ACTIVE`.
- **Causal `2A -> 2B -> 2C` Waves:**
  1. **Wave 2A (`parallel_brownfield_foundation_wave`):** Run `audit-codebase-drift` (`audit-baseline.json`), `sync-prd-roadmap` (`project-health-reconciliation.yaml`, `PRODUCT.md`, `personas.yaml`, `prd-and-functional-reqs.md` / scale-sharded `fr-catalog/dom-*.md`, `ROADMAP.md`, `epic-dependency-dag.yaml`, `legacy-spec-disposition.yaml`), and `brand-asset-intake` (`specs/brand/tokens/tokens.json` & `brand-guideline.md`) in parallel.
  2. **Wave 2B (`parallel_brownfield_core_domain_wave`):** After `PRODUCT.md`, `ROADMAP.md`, and `tokens.json` exist, run `architect` (preserving WASM/Rust/i18n/gateway policies & `TDR-*`/`ADR-*` IDs), `data-contract` (physical Prisma/SQL columns without virtual `@relation`, `<domain>.prisma` bounded contexts & SQL RLS triggers), and `design-portal-workbench` (`host-shell-contract`, `1920px` breakpoints & component specs aligned `100%` with `tokens.json`).
  3. **Wave 2C (`brownfield_ai_security_quality_wave`):** After Stack, Portals, Entities, and ADRs exist, run `sync-hub` to author Hubs #5 (`AI_AND_AGENTS`), #6 (`SECURITY_AND_OPS` PBAC, owned ports, sidecar license `adapter_isolated_exceptions`), and #7 (`QUALITY_AND_RELEASE` bound to real `stack-profile.yaml` `unit_test_cmd` & test suites).
- Converge all 8 Hubs in Node 3 (`sync-hub` + read-only `party-mode`), compile derived workbenches (`viz-spec` + `preview-fe`) once after all 8 hubs are written, and surface next ready actions via `DeveloperNavigator` (`iwish status` / `iwish help`) without mutating user-global `$HOME` files automatically.

---

## 3. Editorial Spec Review (`editorial_spec_review` — Prose, Structure & Adversarial Pass)

Before marking onboarding complete in Node 3/4, evaluate generated/merged specs against `iwish_eval_rubric_run` (`iwish verify` / `iwish eval-rubric`):
1. **Editorial Prose Clarity (`W #059`):** Active voice, unambiguous actor/action/outcome statements, zero placeholder tokens (`TODO`, `TBD`, `Lorem ipsum`), and explicit domain terminology.
2. **Editorial Structure & Deduplication (`W #060`):** Single authoritative home per Hub/Spoke (`Zero Split-Brain`), valid `[@type:id]` semantic anchors, consistent heading hierarchy, and zero contradictory metrics across hubs.
3. **Adversarial Spec Completeness (`W #159` + `party-mode` when `deep`):** Verify negative paths, multi-tenant RLS boundaries, missing rollback playbooks, and ungrounded assumptions (`AGENT_INFERRED` logged in `.iwish/state/unknowns-ledger.yaml`).
