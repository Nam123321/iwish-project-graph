# Deep Modules, DDIA Data Guarantees & Production Stability Lenses

*Distilled from John Ousterhout (`A Philosophy of Software Design`), Martin Kleppmann (`Designing Data-Intensive Applications`), and Michael Nygard (`Release It!`), adapted for I-Wish Hub #2 (`specs/ARCHITECTURE.md`, `specs/architecture/tech-stack-phasing.yaml`, and `specs/architecture/adr/ADR-*.md`).*

## 1. Ousterhout Module Depth & Information-Hiding Lens
Evaluate colocation boundaries (`specs/architecture/colocation-profile.yaml`) and service/module splits by **Module Depth** rather than line-count minimalism:

> **Module Depth Ratio:** $\text{Depth} = \frac{\text{Functionality Delivered}}{\text{Interface Complexity Exposed to Callers}}$

1. **Deep Modules vs. Shallow Modules:**
   - **Deep Module (Target):** Narrow, stable public contract hiding substantial internal policy, edge-case handling, retries, serialization, or state transitions (e.g., Unix file I/O, storage engines, `PlaneBFacade`).
   - **Shallow Module (Red Flag):** Verbose configuration, wide parameter lists, or tiny wrapper classes/microservices whose interface cognitive load nearly equals their implementation.
2. **Information Hiding & Leakage Smells to Block in ADRs & Colocation Rules:**
   - **Pass-Through Methods & Layers:** Controllers -> Managers -> Services -> Helpers forwarding identical signatures with zero policy transformation. Collapse pass-through layers or enrich them into deep domain boundaries.
   - **Temporal Decomposition Leakage:** Splitting `readConfig -> parseConfig -> validateConfig -> applyConfig` into separate caller-managed modules that secretly share exact schema assumptions. Reunite shared secrets inside one deep module.
   - **Back-Door Shared-State Leakage:** Two "decoupled" services reading/mutating the same database tables or cache keys directly without a single owning contract (`DDR OWNS`).
   - **Pull Complexity Downward:** Module authors absorb edge cases and sensible defaults internally rather than exporting dozens of tuning knobs to every caller.
   - **Define Errors Out of Existence:** Prefer idempotent semantics (e.g., `delete_if_present`, upsert by `anchor_id`, bounded default pagination) over throwing routine exceptions across boundaries.

---

## 2. Kleppmann DDIA Storage, Replication & Concurrency Anomalies Lens
Whenever `specs/ARCHITECTURE.md` or an ADR selects databases, caches, queues, or multi-node workflows across Phase 1 -> Phase 3, audit exact data-model and concurrency invariants:

1. **Storage Engine Fit:**
   - **B-Tree (`PostgreSQL`):** Predictable point/range reads, strong transactional constraints, in-place page updates; watch write amplification and connection pool saturation (`PgBouncer` trigger).
   - **LSM-Tree (`RocksDB` / `Cassandra` / write-heavy logs):** High sequential write ingestion; watch compaction CPU/IO spikes and read amplification.
   - **Columnar (`ClickHouse` / `DuckDB` / `Parquet`):** Analytical aggregations over wide tables; never use OLTP row stores for heavy unbounded analytics scans once utilization crosses Phase 2 thresholds.
2. **Isolation Anomalies Under Concurrent Load (`Read Committed` / `Snapshot Isolation` Defaults):**
   Default database isolation does **NOT** equal serializability. Explicitly check every invariant-critical write path (quotas, seat limits, double-booking, wallet balances, unique state transitions):
   | Concurrency Anomaly | Failure Mechanism Under Concurrent Requests | Architectural Mitigation (`[@adr:*]`) |
   | :--- | :--- | :--- |
   | **Lost Update** | Two workers read-modify-write the same JSON/row; second commit silently overwrites first | Atomic SQL increment, `COMPARE-AND-SET` (`WHERE version = expected`), or row lock `SELECT ... FOR UPDATE` |
   | **Write Skew / Phantom** | Two transactions read overlapping rows (e.g., checking `active_seats < limit`), each inserts/updates a disjoint row, breaking the cross-row invariant | `SERIALIZABLE` (`SSI`), explicit materialized lock row (`SELECT FOR UPDATE` on tenant/quota parent), or unique DB constraint |
   | **Read-After-Write Drift on Replicas** | User mutates primary then immediately reads stale async follower replica, seeing their change "disappear" | Route user's own session reads to primary for monotonic window or track LSN/replication watermark |
   | **Zombie Worker Split-Brain** | GC pause or lease expiry lets Worker A resume writing after Lock Server granted lease to Worker B | Monotonically increasing **`Fencing Token`** verified by the storage/target resource on every write |
3. **System of Record vs. Derived Data Views:**
   - Keep a single authoritative System of Record (`PostgreSQL` / immutable event log) and derive search indexes, vector stores, and caches asynchronously via **Transactional Outbox / CDC + Idempotent Consumers**—never dual-write to DB + Redis/Search in best-effort application code without recovery semantics.

---

## 3. Nygard Production Stability & Crack-Propagation Lens (`Release It!`)
Every external HTTP/RPC API, LLM provider, database pool, queue broker, and webhook boundary in `specs/ARCHITECTURE.md` is an **Integration Point**—the #1 source of cascading outages:

1. **Mandatory 5-Control Integration Guard (Every Cross-Network Edge):**
   - **Explicit Connect + Read/Response Timeouts:** Ban infinite default socket waits; propagate remaining request deadline (`deadline_budget_ms`) across downstream hops so workers abort work already abandoned by upstream callers.
   - **Circuit Breakers (`CLOSED -> OPEN -> HALF_OPEN`):** Trip fast on sustained downstream error/timeout thresholds instead of exhausting every worker thread waiting on a dead dependency; define explicit degraded fallback behavior.
   - **Bulkheads (Fault-Domain Isolation):** Isolate connection pools, worker queues, and memory budgets between critical interactive traffic (auth/checkout/core API) and heavy background/AI batch jobs so one noisy tenant or slow LLM provider cannot sink the entire fleet.
   - **Bounded Retries with Exponential Backoff + Jitter + Retry Budget:** Never fire immediate tight retry loops against a struggling dependency (self-inflicted DDoS); retry only idempotent operations (`idempotency_key`) within a capped fleet retry budget.
   - **Fail-Closed Backpressure & Bounded Queues:** Every in-memory queue, webhook buffer, and stream channel MUST have a finite `max_queue_depth` + load-shedding (`HTTP 429` / `503 Retry-After`) policy. Unbounded queues convert transient slowness into total OOM process death.
2. **Zero-Downtime `Expand -> Migrate -> Contract` Schema Evolution:**
   - Phase 2+ rolling deploys run old and new code versions simultaneously: add nullable/additive columns/endpoints first (`Expand`), dual-write & backfill (`Migrate`), and drop legacy columns only in a subsequent release (`Contract`).

---

## 4. Quick Diagnostic (`0–10` Architecture Depth & Stability Scorecard)
Compute `score = round(rows_passed / 10 * 10)` when authoring or auditing `specs/ARCHITECTURE.md` and `tech-stack-phasing.yaml`:

| # | Diagnostic Check | Pass Criterion | Fix When Failing |
| :--- | :--- | :--- | :--- |
| 1 | **Capacity-Driven Phasing (`L = lambda * W`)** | Phase 1 -> 2 -> 3 upgrades cite quantitative CCU/QPS/p95/utilization (`>= 75%`) triggers, zero Day-1 cargo-cult distributed bloat | Re-ground `tech-stack-phasing.yaml` in Little's Law |
| 2 | **TDR Coherence (`0` Unresolved Conflicts)** | Zero unapproved `category-conflict`, `premature-adoption`, or `deprecated-tech` drift across specs/code | Resolve via ADR update or align story stack |
| 3 | **Deep Module Colocation Boundaries** | `colocation-profile.yaml` enforces acyclic layering (`core/domain` never imports `ui/cli`) with narrow public interfaces and zero pass-through layer bloat | Collapse shallow pass-throughs & hide internal state |
| 4 | **Single System of Record + Derived Sync** | Authoritative write store separated cleanly from caches/search/vector views via Outbox/CDC or idempotent rebuilds (no naive dual-writes) | Document Outbox/idempotent consumer in ADR |
| 5 | **Concurrency & Isolation Invariants** | Quota/balance/booking/state mutations specify protection against `Lost Update` and `Write Skew` (+ `Fencing Tokens` on distributed leases) | Specify `SELECT FOR UPDATE`, CAS, `SSI`, or DB constraint |
| 6 | **Integration-Point Timeouts & Circuit Breakers** | All external/LLM/DB/queue calls specify finite connect+read timeouts, deadline budgets, and circuit-breaker fallback semantics | Add timeout + circuit-breaker rows to Hub #2 |
| 7 | **Bulkheads & Bounded Queue Backpressure** | Interactive request pools isolated from async/AI heavy workers; every queue specifies finite capacity + load-shedding (`429`/`503`) | Split worker pools & cap queue depths |
| 8 | **Idempotent Bounded Retries with Jitter** | Retries require idempotency keys and exponential backoff + jitter (zero retry storms on non-idempotent writes) | Add idempotency + retry budget contract |
| 9 | **1-Way vs. 2-Way Door MADR Completeness** | Every `[@adr:ADR-*]` records `>= 2` options, negative consequences, rollback trigger, and 1-Way/2-Way Door reversibility | Upgrade ADRs via `ADR-template.md` |
| 10 | **Zero-Downtime Migration Path** | Schema/contract breaking transitions specify `Expand -> Migrate -> Contract` compatibility | Add phased compatibility note to ADR |

- **Score Bands:** `9–10` Production-hardened, right-sized architecture | `7–8` Sound topology with minor resilience gaps to document | `5–6` Vulnerable to concurrency anomalies or cascading timeouts under load | `<= 4` Cargo-cult complexity or fragile happy-path-only design -> revise before implementation.
