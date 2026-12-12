# Reference: Hubs #5 (`AI_AND_AGENTS`), #6 (`SECURITY_AND_OPS`) & #7 (`QUALITY_AND_RELEASE`) Domain Synthesis Rubric (`sync-hub`)

## 1. Anti-Boilerplate & Zero Framework-Leak Law (Product-Plane Purity)
Historically, Hubs #5, #6, and #7 suffered from passive boilerplate projection when agents focused only on Product/Architecture/Design/Data spokes and left `specs/ai/*`, `specs/ops/*`, and `specs/quality/*` un-authored or contaminated by developer-CLI vocabulary. `sync-hub` enforces **100% Product-Plane Domain Authorship**:

- **Strictly Forbidden Self-Referential Framework Leaks:** NEVER allow I-Wish CLI internal symbols or generic framework stubs inside a target project's `specs/ai/*`, `specs/ops/*`, or `specs/quality/*` spokes:
  - Ban CLI slice-reader class names (such as `PointerSliceReader`) inside `specs/ai/rag-and-graph-topology.md`.
  - Ban CLI secret-scrubber helper names (such as `redact_secrets` or `"CLI process boundary"`) inside `specs/ops/privacy-and-audit-trace.md` or `specs/ops/access-control-policy.yaml`.
  - Ban hardcoded `pnpm test` when `iwish.config.yaml` (`commands.test`) uses a different stack runner (`pytest`, `cargo test`, `go test`, `python3 -m unittest`, etc.).
  - Ban blanket `SSPL-1.0` / `BSL-1.1` prohibitions in `specs/ops/dependency-and-license-policy.yaml` that contradict out-of-process engines adopted in `specs/ARCHITECTURE.md` (`[@adr:*]`)—model every ADR-approved engine explicitly under `adapter_isolated_exceptions`.

---

## 2. Hub #5 (`specs/AI_AND_AGENTS.md` & `specs/ai/*`) Mandatory Authoring Floor
Whenever `project.ai_features == true` in `iwish.config.yaml` (or AI/RAG/Agent capabilities appear in `specs/PRODUCT.md` or brownfield code), author all 3 AI spokes with concrete product-plane invariants:

1. **`specs/ai/model-routing-policy.yaml` (`[@spoke:model-routing-policy]`):**
   - **Inference Tiers & Fallback Chains:** Define product latency SLOs (`p95`), timeouts, retryable HTTP statuses (`429/5xx`), circuit-breaker thresholds, and provider/local-SLM fallback chains.
   - **Agent Tool-Calling Safety Boundaries:** Bound `max_tool_hops_per_turn`, `max_wall_clock_seconds`, `zero_cross_tenant_context_sharing: true`, XML/IDPI untrusted tool-output tagging, and explicit `hitl_required_tool_classes` (billing mutations, destructive deletes, external outbound messages, privilege changes).
   - **FinOps & Unit Economics:** Specify attribution keys (`tenant_id`, `workspace_id`, `workflow_id`), target gross-margin floor (`%`), **monthly COGS ceiling per seat (`USD`)**, soft-alert (`80%`) vs. hard-throttle/tier-downgrade (`100%`) budget enforcement, and tenant-partitioned semantic cache rules.
2. **`specs/ai/rag-and-graph-topology.md` (`[@spoke:rag-and-graph-topology]`):**
   - **Ingestion & Idempotent Indexing:** Document MIME/size limits, semantic heading/table chunking, content-addressed `SHA-256(tenant_id + doc_id + version + chunk_idx)` idempotency, and outbox-driven vector/graph projection.
   - **Hybrid Retrieval & Fail-Closed Isolation:** Enforce mandatory pre-filter `tenant_id` + `acl_principals` before lexical (`BM25`/`tsvector`), dense vector (`ANN`), or property-graph traversal; `RRF` + reranking; mandatory inline chunk citations; and automatic lexical degradation on embedding/vector outage.
3. **`specs/ai/prompt-templates-registry.md` (`[@spoke:prompt-templates-registry]`):**
   - Register product `[@prompt:*]` anchors, typed structured output schemas (`Zod`/`Pydantic`/JSON Schema), Indirect Prompt Injection (`IDPI`) untrusted delimiters, egress PII/secret scrubbing, and golden-eval regression gates.

---

## 3. Hub #6 (`specs/SECURITY_AND_OPS.md` & `specs/ops/*`) Mandatory Authoring Floor
Author all 5 Security & Operations spokes grounded in `iwish.config.yaml` (`project.portals`, `infrastructure.ports`), target market jurisdictions in `specs/PRODUCT.md`, and `specs/ARCHITECTURE.md`:

1. **`specs/ops/access-control-policy.yaml` (`[@spoke:access-control-policy]`):**
   - **100% Multi-Portal RBAC/PBAC Parity:** Every active portal in `iwish.config.yaml` (`tenant`, `admin`, `developer`, `auth`, `marketing`, etc.) MUST have explicit authentication, role/permission scope, and step-up MFA / audited impersonation rules.
   - **Fail-Closed Tenant RLS Invariants:** Mandate server-derived `tenant_id` binding (`SET LOCAL app.current_tenant_id = ...`), deny-all (`0` rows / `403`) when tenant context is NULL/empty, nested parent-child `tenant_id` equality checks, and `tenant_id`-prefixed cache/queue/vector keys.
2. **`specs/ops/privacy-and-audit-trace.md` (`[@spoke:privacy-and-audit-trace]`):**
   - Map product entities to the **4-Tier Sensitivity Taxonomy** (`PUBLIC | INTERNAL | CONFIDENTIAL_PII | RESTRICTED_SECRET`), enforce application-boundary PII masking/HMAC hashing + `/24` IP truncation before logs/OTel spans, document GDPR export/RTBF cryptographic shredding, and require transactional immutable audit records on all mutating auth/ACL/billing/admin actions.
3. **`specs/ops/infra-and-ports.yaml` (`[@spoke:infra-and-ports]`):**
   - Bind local stateful containers strictly to `127.0.0.1:<owned_port>`, keep `owned_ports` strictly disjoint from `prohibited_ports` (preserving brownfield owned ports without moving them into `prohibited_ports`), and enforce container healthchecks.
4. **`specs/ops/dependency-and-license-policy.yaml` (`[@spoke:dependency-and-license-policy]`):**
   - **License-vs-ADR Parity Check:** Cross-check every database, cache, graph, queue, and SDK in `specs/ARCHITECTURE.md` (`[@adr:*]`) and `package.json` / `pyproject.toml` / `Cargo.toml` against license categories. Any source-available or weak-copyleft engine (`SSPL-1.0`, `BSL-1.1`, `MPL-2.0`, `LGPL`) adopted by an ADR MUST be explicitly declared in **`adapter_isolated_exceptions`** with `governing_adr`, `isolation_boundary: out_of_process_tcp_wire_protocol_adapter_only`, and swap-ready repository seam invariants (zero silent contradiction between Hub #2 and Hub #6).
5. **`specs/ops/regional-compliance-matrix.yaml` (`[@spoke:regional-compliance-matrix]`):**
   - **Reusable Multi-Region Regulatory Grounding & Coverage Gap Matrix:** Extract target countries/regions from `specs/PRODUCT.md`, `specs/research/*`, and `iwish.config.yaml`, research live authoritative statutes via `search_web` (verify repealed vs effective-in-force statutes, statutory citation numbers, and official regulator URLs — never invent law IDs), and classify every regulatory control with `id`, `region_code`, `region_label`, `framework`, `legal_citation`, `effective_date`, `official_url`, `category` (`privacy | data_residency | ai_governance | security_cert | cross_border`), `requirement_summary`, `coverage_status` (`COVERED | PARTIAL | MISSING | NOT_APPLICABLE`), `implemented_by` (verified project anchors/files), `gap_summary`, and `remediation_epic`.
   - **Radar Auto-Detection Handoff:** Declare the target `jurisdictions[]` cleanly so `/radar` (`iwish radar seed` -> `declared_jurisdictions`) automatically proposes subscribing to `global-regulatory-and-ai-compliance` topics matching those markets.

---

## 4. Hub #7 (`specs/QUALITY_AND_RELEASE.md` & `specs/quality/*`) Mandatory Authoring Floor
Author all 4 Quality & Release spokes synchronized `1:1` with `iwish.config.yaml` (`commands.test`, `commands.build`, `tech_stack.languages`):

1. **`specs/quality/test-strategy.md` (`[@spoke:test-strategy]`):**
   - Bind every verification layer (`UT`, `IT & Tenant RLS`, `API/DTO Contract`, `Live-Origin E2E`, `Multi-Persona Simulation`) to the exact `commands.test` / `commands.build` configured in `iwish.config.yaml`. Require real DB fixtures for `IT`/RLS cross-tenant negative tests (`Tenant B -> Tenant A` returns `403/404`) and ban mocking the unit/SQL under test.
2. **`specs/quality/quality-gates.yaml` (`[@spoke:quality-gates]`):**
   - Enforce `command_bindings.test_command_source: "iwish.config.yaml#commands.test"`, mechanical `max_story_complexity_score: 6` (`CS >= 7` HITL split gate), `rls_cross_tenant_leak_tolerance: 0`, and quantitative **FMEA RPN Gates** (`RPN = S * O * D`: mandatory mitigation + test ID when `RPN >= 120`, release block on unmitigated `RPN >= 200`, post-mitigation residual `RPN <= 100`).
3. **`specs/quality/release-and-rollback.md` (`[@spoke:release-and-rollback]`):**
   - Define **Expand-and-Contract** zero-downtime migration rules (`N-1` compatibility), progressive Canary rollout (`5% -> 25% -> 100%`), quantitative halt triggers (`5xx > 1%`, `p95 > 2x`, `RLS anomaly > 0`), and a deterministic `< 5 minute` traffic-drain + feature-flag rollback runbook (never destructive down-DDL during live incidents).
4. **`specs/quality/qa-scenarios-index.yaml` (`[@spoke:qa-scenarios-index]`):**
   - Index cross-portal E2E journeys and every `RPN >= 120` FMEA regression scenario to concrete test IDs.

---

## 5. Mandatory `hub_architecture_gate` (`ask_question` HITL Checkpoint — Zero Silent Auto-Resolve)
Before compiling final workbenches or marking the 8 Hubs `ACTIVE` inside `.iwish/flows/hub-and-workbench-synthesis.yaml`:
- Execute **`hub_architecture_gate`** (`council_and_hitl_gate`, `autonomous_behavior: "require_human_confirm"`), pausing to present a concise **8-Hub Cross-Consistency Audit Summary** via **`Unified Inline Ask`** (`ask_question` / `iwish_flow_step`):
  - Verify `0` License-vs-ADR contradictions (`adapter_isolated_exceptions`), `100%` Active-Portal RBAC/FR parity, stack-synced `commands.test` parity, FinOps COGS/seat guardrails, and `0` self-referential CLI leaks.
  - Present `(Recommended)` approval/remediation option first, **`"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt"` / `"Pause so I can read the detailed file first"`** pointing to `specs/AI_AND_AGENTS.md`, `specs/SECURITY_AND_OPS.md`, and `specs/QUALITY_AND_RELEASE.md`, plus native **Manual Input**—**never silently auto-resolve architectural or security trade-offs**.

---

## 6. Brownfield Code & Legacy-Policy Mining Floor (Zero Operational Knowledge Loss)
When running inside brownfield repositories (`/bootstrap` Wave 2C or `/sync-hub` Wave 3 after Stack, Portals, Entities, and ADRs exist), inspect `.iwish/stack-profile.yaml`, `.iwish/state/brownfield-doc-inventory.json`, and physical repository modules before authoring Hubs #5, #6, and #7:

1. **Hub #5 (`specs/AI_AND_AGENTS.md` & `specs/ai/*`) — Real Inference, Cache & Graph Excavation:**
   - Mine actual LLM/embedding gateways, prompt routers, KV/semantic caches, vector indexes, and property-graph stores wired in `src/` and root manifests (`package.json`, `pyproject.toml`, `Cargo.toml`, `go.mod`); when `project.ai_features == false` and zero AI SDKs exist, keep Hub #5 truthful to the non-AI architecture rather than inventing synthetic RAG pipelines.
2. **Hub #6 (`specs/SECURITY_AND_OPS.md` & `specs/ops/*`) — Legacy PBAC, Port & Sidecar License Preservation:**
   - Migrate `100%` of existing RBAC/PBAC permission matrices, auth middleware guards, and audit/privacy policies from legacy docs and `src/`.
   - Sync `owned_ports` directly from `iwish.config.yaml`, compose manifests, `.env.example`, and dev-server configs without misclassifying project-owned ports into `prohibited_ports`.
   - Reconcile every out-of-process datastore, cache, queue, or graph sidecar adopted in `specs/ARCHITECTURE.md` (`[@adr:*]` / `TDR-*`) into `adapter_isolated_exceptions` inside `specs/ops/dependency-and-license-policy.yaml` (`0` `TEMPLATE_EXAMPLE_INACTIVE` leftovers).
3. **Hub #7 (`specs/QUALITY_AND_RELEASE.md` & `specs/quality/*`) — Real Stack Test Runner & Suite Binding:**
   - Bind `test-strategy.md`, `quality-gates.yaml`, and `qa-scenarios-index.yaml` to the exact `unit_test_cmd` resolved in `.iwish/stack-profile.yaml` and `iwish.config.yaml#commands.test` (`vitest`, `jest`, `pytest`, `cargo test`, `go test ./...`, etc.) alongside real test directories and CI workflows on disk.
