# System Design Trade-Off, Capacity Phasing & Decision Rubric

## 1. Overview & Objective
This rubric governs the evaluation and documentation of architectural decisions within the `/architect` composite skill (`skills/architect/SKILL.md`). It establishes mathematical grounding, multi-option quantitative comparison matrices, and clear reversibility criteria (1-Way vs. 2-Way Doors) to prevent premature over-engineering while ensuring sustainable system scalability.

---

## 2. Quantitative Trade-Off Matrix Methodology

Whenever designing a new subsystem, migrating persistent infrastructure, or resolving an architectural pivot, the agent MUST evaluate at least `>= 2` (preferably $3$) distinct architectural options across standard dimensions:

- **1-Way Door Pre-Mortem & Availability Calibration:** Before locking any `1-Way Door` ADR in Node 2 (`/party-mode`), run the adversarial component probe checklist in `.iwish/skill-packs/systems-architecture/system-design-primer/sdp-disadvantages-rubric.md`, and calibrate SLA downtime (`9s`) and peak concurrency estimates via `.iwish/skill-packs/systems-architecture/system-design-primer/sdp-capacity-math.md`.

### 2.1 Trade-Off Matrix Template
```markdown
| Evaluation Dimension | Option A (e.g. Lean Monolith / PostgreSQL) | Option B (e.g. Event-Driven Microservices / Kafka) | Option C (e.g. Serverless / DynamoDB) |
| :--- | :--- | :--- | :--- |
| **Peak Throughput Capacity** | Up to 1,500 QPS (single primary + 2 read replicas) | 25,000+ QPS (horizontally partitioned partitions) | 10,000+ QPS (auto-scaling request burst) |
| **Latency Profile (p50 / p95 / p99)** | 12ms / 35ms / 85ms | 25ms / 60ms / 140ms (pub/sub async hops) | 8ms / 22ms / 120ms (cold starts on p99) |
| **Infrastructure Cost Floor** | ~$150 / month (managed RDS db.t4g.medium) | ~$650 / month (Managed Kafka MSK + ECS workers) | Pay-per-request (~$80 / month at baseline) |
| **Operational & Maintenance Burden** | Low (single codebase, ACID migrations) | High (event schema registry, DLQ monitoring) | Medium (IAM role proliferation, cold start tuning) |
| **Primary Failure Modes & Risks** | Primary connection pool exhaustion; write-skew | Kafka consumer partition lag; out-of-order events | Lambda concurrency throttling; DynamoDB hot partition |
| **Reversibility Tier** | **2-Way Door** (can migrate out via Outbox CDC) | **1-Way Door** (deep event schema dependency) | **1-Way Door** (vendor proprietary SDK lock-in) |
| **Verdict / Recommendation** | **(Recommended for Phase 1 MVP)** | Reject for Phase 1 (premature complexity) | Reject (unpredictable latency spikes on p99) |
```

---

## 3. Capacity Phasing & Bottleneck Mathematics

### 3.1 Queueing Utilization & Little's Law
Every tier threshold in `specs/architecture/tech-stack-phasing.yaml` must be derived from queueing theory rather than arbitrary guesswork:
1. **Little's Law:**
   $$L = \lambda \times W$$
   Where $L$ is average concurrent in-flight requests, $\lambda$ is arrival rate (requests per second), and $W$ is mean service residence time in seconds.
   *Example:* At $\lambda = 500\text{ req/sec}$ and $W = 0.040\text{ s}$ ($40\text{ ms}$), the system must support $L = 500 \times 0.04 = 20$ concurrent active threads/connections.

2. **Utilization ($\rho$) & Saturation Wall:**
   $$\rho = \frac{\lambda}{\mu \times c}$$
   Where $\mu$ is service rate per worker and $c$ is the number of parallel workers/connections.
   - When $\rho < 0.60$: Latency remains near baseline service time.
   - When $\rho \ge 0.75$: Queueing delays escalate exponentially (the "hockey stick" saturation curve).
   - **Upgrade Trigger Rule:** Upgrade capacity or scale horizontally whenever peak utilization $\rho \ge 0.75$ or $p95\text{ latency} > 2 \times \text{SLA baseline}$.

### 3.2 Progressive 3-Tier Scaling Phasing
- **Phase 1: MVP (0 – 1,000 DAU, < 50 QPS):**
  * Focus: Maximum development velocity, zero operational overhead, single database of record (PostgreSQL/SQLite), in-memory caching where needed.
- **Phase 2: Growth (1,000 – 100,000 DAU, 50 – 1,000 QPS):**
  * Focus: Redis cache-aside layer, database read replicas, connection pooling (PgBouncer), asynchronous task queue (BullMQ/Celery) with retry budgets.
- **Phase 3: Scale (100,000+ DAU, 1,000+ QPS):**
  * Focus: Sharding / horizontal partitioning, distributed streaming (Kafka), CDN edge compute, multi-region read replicas, circuit breaker bulkheads.

---

## 4. Reversibility Classification (1-Way vs. 2-Way Doors)

Architectural decisions are classified into two strict reversibility tiers to guide council involvement:

| Reversibility Tier | Criteria & Examples | Required Workflow Path |
| :--- | :--- | :--- |
| **1-Way Door (Type 1)** | High-blast-radius, virtually irreversible or cost-prohibitive to revert:<br>• Primary storage paradigm (Relational vs Document vs Graph)<br>• Core runtime & hosting lock-in (Kubernetes vs AWS Lambda vs Fly.io)<br>• Multi-tenancy isolation model (Database Silo vs Shared Pool RLS)<br>• Breaking distributed API / wire contracts | Mandatory **Node 2 `/party-mode` Socratic Review Council** + **Node 3 `Unified Inline Ask`** with human alignment before authoring ADR. |
| **2-Way Door (Type 2)** | Reversible with minimal migration friction and low blast radius:<br>• Cache TTL configuration and eviction policies<br>• Additional secondary database indexes or composite keys<br>• Asynchronous job retry counts and backpressure queue bounds<br>• Adding an auxiliary micro-library or non-breaking API route | **Adaptive Wave Skip**: Node 2 party-mode council is safely skipped. Agent directly presents proposal in Node 3 and compiles simulator in Node 4. |

---

## 5. MADR ADR Authoring Standards
Every confirmed architectural decision MUST produce a concrete MADR ADR (`specs/architecture/adr/ADR-XXX-<slug>.md`) following `templates/spokes/architecture/ADR-template.md`:
1. **Title:** `ADR-XXX: <Imperative Action Phrase>` (e.g., `ADR-002: Adopt Redis Cache-Aside for Session Invalidation`).
2. **Status:** `proposed` | `accepted` | `deprecated` | `superseded by ADR-YYY`.
3. **Context & Problem Statement:** Contextualized with real project parameters from Hub #1 and Hub #2.
4. **Decision Drivers:** Quantitative targets (e.g., reduce p95 latency below 50ms, keep monthly budget under $200).
5. **Considered Options:** Exhaustive pros/cons for all evaluated options from the Trade-Off Matrix.
6. **Decision Outcome:** Chosen option with explicit justification and rollback trigger.
7. **Reversibility:** Stated as `1-Way Door` or `2-Way Door`.
