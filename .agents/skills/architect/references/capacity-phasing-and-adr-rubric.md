# Capacity-Driven Phasing, Domain-Native Bottleneck Math, TDR Coherence & MADR Rubric (`architect`)

## 1. Quantitative Domain-Native Bottleneck & Little's Law Evaluation Model
When populating `specs/architecture/tech-stack-phasing.yaml`, apply **Little's Law** ($L = \lambda \times W$) and **queueing utilization** ($\rho = \lambda / (\mu \times c)$) grounded in the **project's real architecture archetype** (never copy-pasting generic SaaS `$1,450/mo..$2,800/mo` defaults when unmeasured—record missing numbers in `degraded_inputs`):

- $\lambda$: Arrival rate (requests/sec, files/sec, or events/sec).
- $W$: Mean residency / processing time in seconds ($L$ = average concurrent in-flight operations).
- $\mu$: Service rate per worker/slot ($1 / W_{\text{service}}$), $c$: concurrency slots (workers, DB pool connections, file-lock lanes).
- **Hockey-Stick Tipping Point:** Queue wait grows super-linearly as $\rho \to 1.0$ ($W_q \propto \frac{\rho}{1 - \rho}$). Upgrade triggers MUST fire at $\rho \ge 0.75\text{–}0.80$ (`75%–80%` utilization) before saturation collapse.

| System Archetype | Phase 1 -> Phase 2 -> Phase 3+ Domain-Native Bottleneck Dimensions | Example Quantitative "Gonna Crash" Trigger |
| :--- | :--- | :--- |
| **Web / SaaS / API** | CCU, QPS, `p95_base_ms`, DB connection pool, Redis queue lag, verified cloud spend | DB pool $\rho > 0.75$, write lock contention $> 20\%$, or API `p95 > SLA` |
| **CLI / Compiler / Framework** | Tracked specs/files count, AST parse throughput, POSIX `flock` contention, SQLite FTS5 latency | Cold sync $> 1.5\text{s}$, lock wait $> 200\text{ms}$, or parallel worker CPU saturation |
| **Offline Workbench / Client UI** | Bundle size KB, mounted Story count, DOM node depth, frame render time | Initial parse + mount $> 300\text{ms}$ or reflow frame budget $> 16\text{ms}$ |

*Minimum Floor:* Declare at least `>= 3` phases (`phase_1`, `phase_2`, `phase_3`) and `>= 3` architectural nodes per phase with domain-authentic capacity envelopes, `upgrade_trigger`, and `next_phase_action`.

---

## 1B. DevOps & Infrastructure Direct/Indirect Cost Phasing & Gross Profit Model (`specs/architecture/unit-economics-and-finops.yaml`)
Whenever an architecture is created or modified (or new infrastructure components are added), survey and record DevOps & infrastructure costs alongside product pricing to evaluate **Gross Profit** and **Gross Margin %**:

1. **Mandatory Evidence Honesty (`pricing_evidence_mode`):** Label the model `PUBLIC_LIST_BENCHMARK` (when derived from official cloud/vendor pricing pages + stated workload assumptions) or `MEASURED_LIVE_BILL` (when backed by real telemetry/invoices). Never fabricate unlabeled dollar numbers.
2. **Required Citations (`citations[]`):** Record `provider`, `service`, `region`, `url` (official pricing link), and `retrieved_date` for every compute, storage, queue, sandbox, networking, observability, and security line item.
3. **Separate Direct vs Indirect Costs Across Every Phase (`P0_MVP -> P1_CORE -> P2_SCALE`):**
   - **Direct Infrastructure & AI Costs (`direct_costs[]`):** App/API/MCP compute pods, OLTP DB + Read Replicas, vector RAM/NVMe (`pgvector` / Qdrant), queue/cache (`Valkey`), sandbox MicroVMs (`E2B`), CDN/egress, and managed AI token tiers (separated cleanly by `billingSource`: `BYOS = $0`, `BYOK = $0 LLM COGS`, `MANAGED_ENTERPRISE = blended token COGS`).
   - **Indirect DevOps & Platform Overhead (`indirect_costs[]`):** Observability ingestion/retention (`OTel / Loki / Tempo / Mimir`), PITR backups & snapshots, Multi-AZ NAT Gateways + traffic processing, KMS/Vault key operations, WAF/DDoS protection, CI/CD runners & container registry, compliance audit evidence retention.
4. **Unit Cost Drivers & Gross Margin Formula:**
   - Compute `Fixed Baseline Shared Infra COGS / Tenant / Month`, `Incremental COGS / Active Seat`, `Incremental COGS / 1k Workflows or Sandbox Hr`, `Incremental COGS / 100k Vectors`, and `Managed AI COGS / 1M Blended Tokens`.
   - Measure **Gross Profit (`$`)** and **Gross Margin (`%`)** per pricing tier:
     $$\text{Gross\_Margin\_Pct} = \frac{\text{Tenant\_MRR} - \text{Tenant\_Infra\_COGS}_{\text{direct+indirect}} - \text{Tenant\_LLM\_COGS}}{\text{Tenant\_MRR}} \times 100$$

---

## 2. MADR-Standard Architectural Decision Record (`[@adr:ADR-001]`) & 1-Way vs 2-Way Door Rubric
Every ADR in `specs/architecture/adr/ADR-001-<slug>.md` (and subsequent `ADR-002`, `ADR-003`, ...) MUST include:
1. **Status & Lifecycle Metadata:** `PROPOSED | ACTIVE | FUTURE | SUPERSEDED` + `category` + `phase` + `alternatives_rejected` + linked `[@fr:*]` / `[@entity:*]`.
   - **Legacy Archive Hygiene:** Keep `ACTIVE`, `ACTIVE_IN_V2`, and governing `TDR-*` policies primary; group historical `ABSORBED` / `SUPERSEDED` legacy ADRs/TDRs into a separate archived ledger section so active CTO views stay noise-free.
2. **Context & Problem Statement:** Concrete architectural force, scale constraint, or brownfield bottleneck.
3. **Considered Options ($\ge 2$):**
   - **Option 1 (Chosen):** Pros, Cons, Trade-offs, latency/resource envelope, and normalized tech identifier.
   - **Option 2+ (Alternatives Rejected):** Explicit pros/cons and why rejected for the current phase (`alternatives_rejected`).
   - **Defer / Do-Nothing Baseline:** Quantitative threshold at which deferring fails.
4. **Distinct Decision Outcome & Rollback Trigger (1-Way vs 2-Way Door):**
   - Keep `decision_outcome` and `rollback_trigger` distinct (never duplicate prose across both fields).
   - **2-Way Door:** Reversible via adapter interface, feature flag, or config swap; proceed autonomously after recording the rollback trigger.
   - **1-Way Door:** Irreversible or high-blast-radius commitment requiring Socratic council challenge (`party-mode`) and explicit human decision confirmation before locking.

---

## 3. Feature Colocation, Stack Profile & Acyclic Layer Boundary Invariants (`colocation-profile.yaml` & `.iwish/stack-profile.yaml`)
- **Zero Circular Layer Imports:** Lower architectural layers (`core`, `state`, `domain`) MUST NEVER import from higher layers (`runtime`, `sync_engine`, `cli`/`ui`).
- **Repository/Service Isolation:** Database queries and ORM clients reside in repository/service layers, never inside UI components (`R-COLOC-02`).
- **Public Contract Seams:** Cross-feature communication traverses public module index exports or typed Client SDK contracts (`R-COLOC-01`).
- **Worktree & Rust Build Cache Hygiene (`.iwish/stack-profile.yaml`):** Initialize/update `.iwish/stack-profile.yaml` (`worktree_cache`) declaring shared build caches across isolated worktrees — including shared Rust `CARGO_TARGET_DIR`, `debug = "line-tables-only"`, and `sccache` wrapper detection when `Cargo.toml` is present so multi-agent worktrees never exhaust disk space with duplicate `target/` directories.

---

## 4. TDR Coherence, Future-Precedence & 5-State Conflict Classification Matrix
| Classification | Severity | Condition | Required Action |
| :--- | :--- | :--- | :--- |
| `premature-adoption` | `HIGH` | Story/spec uses a technology whose ADR / phasing entry has `status: future` (trigger unmet; **Future-Precedence** rule: `status: future` takes precedence over earlier `alternatives_rejected`) | Use active current-phase tech OR justify promotion with explicit user approval |
| `category-conflict` | `CRITICAL` | Story/spec introduces a competing technology in an active ADR category | Block promotion; remove conflict or raise superseding ADR |
| `deprecated-tech` | `HIGH` | Story/spec uses a `SUPERSEDED` / `alternatives_rejected` technology with no `status: future` ADR | Migrate to active canonical stack |
| `unregistered-tech` | `MEDIUM` | Story/spec references a technology absent from `tech-stack-phasing.yaml` and `ADR-*` | Log to `unknowns-ledger.yaml` and author scoped ADR |
| `aligned` | `PASS` | Every extracted technology matches active current-phase `tech-stack-phasing.yaml` or `ACTIVE` ADR | Proceed to bundle export and simulator authoring |

---

## 5. Zero-Template-Bias Simulator & `SemanticRenderHealthVerifier` Architecture Checks (`A1`..`A5`)
Verify `specs/architecture/visuals/architecture-phasing-simulator.html` (`viz-spec`):
1. **`A1` (Provenance & Live SSOT Bundle):** Carries `<!-- @iwish-viz-provenance: agent-v2v4 -->` and visible `Derived Visual Artifact — NOT SSOT` provenance, consuming `iwish-ssot-bundle.js` (`window.__IWISH_SSOT__`) and `iwish-viz-runtime.js`.
2. **`A2` (Zero-Template-Bias Offline Protocol):** Zero forced color/font/layout/function-name locks: uses local `vendor/tailwind-play.local.js` or self-contained inline `<style>`, while blocking `fetch("./...")` and `<script type="module" src="...">` over `file://`.
3. **`A3` (Domain-Native Phasing & Tipping-Point Fidelity):** Renders `>= 3` phases (`phase_1..3+`) with domain-authentic capacity dimensions and quantitative `"Gonna Crash"` saturation triggers (`0%` fabricated SaaS `$` defaults; explicit `degraded_inputs` when unmeasured).
4. **`A4` (MADR Trade-Off & Reversibility Clarity):** Surfaces active `[@adr:ADR-*]` options, pros/cons, trade-offs, distinct `rollback_trigger`, and `1-Way` vs `2-Way Door` reversibility.
5. **`A5` (XSS, Contrast & Multi-Viewport Render Health):** Escapes untrusted strings via `IWishVizRuntime.esc()`, passes Stage-2 Playwright checks (`0` console/page errors, non-zero bounding boxes, `375/768/1280/1920px` reflow, WCAG AA `>= 4.5:1`), and zero personal path leaks.
