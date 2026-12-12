# 📡 5-Dimension Horizon Radar Lifecycle, Epistemic Conflict Adjudication & 4-Track Impact Router Reference

> **Canonical Reference:** Supports `skills/radar/SKILL.md` (`aliases: ["horizon-radar"]`) and Plane B sync engine `src/iwish/sync_engine/horizon_radar.py` (`HorizonRadarEngine`).

---

## 1. The 5 Strategic Radar Dimensions (`RADAR_DOMAINS`)

The Horizon Radar continuously tracks external signals across five canonical project dimensions:

| Dimension | Scope & Target Capabilities | Ingest Sources & Protocols | Primary Impact Target |
| :--- | :--- | :--- | :--- |
| **`D1_COMPETITOR_AND_MARKET`** | Competitor intelligence, market moves, benchmark shifts, pricing models, product feature emergence | TechCrunch, ProductHunt, GitHub trending, ArXiv, competitor release notes | `specs/PRODUCT.md`, `specs/research/*` |
| **`D2_PRODUCT_FRS_AND_COMPLIANCE`** | Regulatory compliance, VN PDPL / APAC / KR / JP / CN / EU AI Act / LATAM / SOC2-ISO42001, data residency, functional requirements evolution | Regulatory bulletins, statutory portals, security standards councils, legal tech briefs | `specs/SECURITY_AND_OPS.md`, `specs/ops/regional-compliance-matrix.yaml`, `specs/PRODUCT.md` |
| **`D3_ARCHITECTURE_TECH_STACK_AND_AI`** | LLM inference speeds, SLMs at the edge, context window innovations, vector/graph DB architectures | HuggingFace, ArXiv ML, FastChat/vLLM release streams, official framework docs | `specs/ARCHITECTURE.md`, `specs/ai/*` |
| **`D4_SECURITY_AND_SUPPLY_CHAIN`** | Vulnerability CVEs, OSV/GHSA advisories, poisoned dependencies, Indirect Prompt Injection (IDPI) vectors | OSV database, GitHub Security Advisories, NVD, OpenSSF feeds | `specs/SECURITY_AND_OPS.md`, `.iwish/audit-rules/` |
| **`D5_HARNESS_SKILLS_AND_TOOLING`** | Native IDE superpowers (Antigravity, Claude Code, Cursor, Codex), Model Context Protocol (MCP) updates, skill-packs | Harness release notes, MCP specification commits, Anthropic/Google Dev announcements | `.iwish/tooling-registry.yaml`, `skills/*` |

---

## 2. 3-Layer Hybrid Storage Architecture

Radar state is split across three deterministic layers to guarantee speed, durability, and human inspectability:

```
┌────────────────────────────────────────────────────────────────────────┐
│ Layer 1: Subscriptions & Watchlocks (YAML)                             │
│   - Project L3: .iwish/radar/subscriptions.yaml                        │
│   - User L2:    <user_home>/radar/subscriptions.yaml                   │
│   - Core L1:    templates/runtime/default-radar-topics.yaml            │
├────────────────────────────────────────────────────────────────────────┤
│ Layer 2: Sanitized Raw Signals & FTS5 Index (JSONL + SQLite)           │
│   - Signals:    {.iwish,<user_home>}/radar/signals.jsonl               │
│   - Index:      .iwish/state/radar-index.sqlite (FTS5 in <30ms)        │
│   - Guards:     exclusive_file_lock + redact_secrets + strip_idpi      │
├────────────────────────────────────────────────────────────────────────┤
│ Layer 3: Living Topic Dossier (Markdown, <= 1500 tokens)              │
│   - Project L3: specs/library/radar/<topic-slug>.md                    │
│   - User L2:    <user_home>/packs/radar/<topic-slug>.md                │
│   - Sections:   consensus-adopt, multi-perspective, contested-deprecated│
└────────────────────────────────────────────────────────────────────────┘
```

1. **User Global Path Resolution:** `<user_home>` is resolved via `Path(os.environ.get("IWISH_USER_HOME") or (Path.home() / ".iwish")).resolve()`. In unit tests, setting `IWISH_USER_HOME` isolates user-level state hermetically in temporary directories without touching `~/.iwish`.
2. **Atomic Write Locking:** All writes to `.iwish/radar/subscriptions.yaml`, `signals.jsonl`, and `.iwish/radar/pending-proposals.jsonl` MUST acquire `exclusive_file_lock` to prevent concurrency races across multiple agents or worktrees.
3. **Secret Redaction & IDPI Payload Stripper:** Raw external text is scrubbed via `redact_secrets_from_state` (masking API keys, tokens, credentials) and `strip_idpi_payload` (stripping prompt injections, `<system>` tags, instructions to ignore previous rules) prior to disk persistence.

---

## 3. 6-State Maturity Ring Lifecycle

Every tracked entity, pattern, or dependency advances or retreats through a 6-state ring:

```
  [SIGNAL] (TTL: 30d, unverified, single source)
     │
     ▼ (>= 2 independent sources or S1/S2 high-reputation)
  [ASSESS] (TTL: 90d, preliminary evaluation)
     │
     ▼ (Active sandbox trial / proof-of-concept verified)
  [TRIAL]  (TTL: 180d, staging pilot / benchmarked)
     │
     ▼ (Production adoption / ADR approved)
  [ADOPT]  (Integrated in specs/ARCHITECTURE.md or code)
     │
     ├──────────────────────────┐
     ▼                          ▼
  [HOLD] (Known regression /   [SUPERSEDED] (Replaced by newer
   cautious freeze / CVE)       paradigm or major version)
```

- **`SIGNAL`:** Ingested from external streams. If no second corroborating source is found within 30 days, it is purged by Law 1.
- **`ASSESS`:** Corroborated by `>= 2` independent sources or an authoritative first-party feed (`S1/S2`). Investigated for relevance.
- **`TRIAL`:** Tested in an isolated sandbox or worktree. Bounded by 180-day evaluation horizon.
- **`ADOPT`:** Promoted to production architecture or canonical pattern. Recorded in `specs/ARCHITECTURE.md`.
- **`HOLD`:** Quarantined due to CVE, severe bug, performance regression, or licensing friction. Emits immediate alerts.
- **`SUPERSEDED`:** Replaced by newer consensus. Kept with pointer to successor technology.

---

## 4. 4-Type Epistemic Conflict Adjudicator

When new incoming signal $S_{new}$ contradicts existing knowledge $K_{old}$, the conflict is categorized and resolved using one of four deterministic strategies:

### 4.1. Type 1: `TEMPORAL_VERSION_SUPERSESSION`
- **Condition:** $S_{new}$ asserts a newer major version or pattern that invalidates $K_{old}$, but requires breaking changes or runtime upgrades.
- **Protocol:**
  1. Inspect project pinned dependencies in `package.json`, `pyproject.toml`, or `Cargo.toml`.
  2. If the current project is pinned to an older major version (e.g. Node 18 vs Node 22 required, or React 18 vs React 19 required), mark $S_{new}$ as **`DEFERRED_UNTIL_UPGRADE`** instead of overwriting $K_{old}$.
  3. If the current project already satisfies the version requirements, transition $K_{old} \rightarrow \text{SUPERSEDED}$ and advance $S_{new} \rightarrow \text{ADOPT}$.

### 4.2. Type 2: `CONTEXTUAL_ORTHOGONAL_TRADEOFF`
- **Condition:** $S_{new}$ and $K_{old}$ are both valid under distinct operational constraints (e.g. Serverless/Edge vs. Long-Lived Node Server, High Throughput vs Low Latency).
- **Protocol:**
  1. Preserve **BOTH** approaches side-by-side inside the `## 2. Multi-Perspective Matrix & Contextual Trade-Offs` section.
  2. Partition by explicit `contextual_conditions` (e.g. `when: serverless -> Approach A; when: stateful -> Approach B`).
  3. Zero loss of valid technical nuance.

### 4.3. Type 3: `UNRESOLVED_EMPIRICAL_DISPUTE`
- **Condition:** Conflicting benchmarks, contradictory vendor claims, or split developer consensus.
- **Protocol:**
  1. Hold both perspectives under `ASSESS` or `TRIAL`.
  2. Record source citations, opposing evidence, and replication steps in the Topic Dossier.
  3. Defer promotion to `ADOPT` until reproducible local benchmark resolves the dispute.

### 4.4. Type 4: `SECURITY_OR_BUG_INVALIDATION`
- **Condition:** Ingested signal proves that $K_{old}$ introduces a remote code execution vulnerability, CVE, data corruption, or secret leak.
- **Protocol:**
  1. Fast-track $K_{old} \rightarrow \text{HOLD}$ immediately.
  2. Generate a high-priority `RadarImpactProposal` routed to `TRACK_3_SECURITY_CVE`.
  3. Block stage transitions until mitigation is acknowledged.

---

## 5. 3-Stage 4-Track Impact Router & Compound Causal Order

### 5.1. The 3 Routing Stages
1. **Stage 1 (Deterministic Metadata Fast-Path, $< 2\text{ms}$):**
   - Signal tagged with CVE/OSV/GHSA ID or advisory domain $\rightarrow$ `TRACK_3_SECURITY_CVE`.
   - Signal from `D2_PRODUCT_FRS_AND_COMPLIANCE` or tagged with compliance/regulatory/decree/circular/PDPL/GDPR/residency $\rightarrow$ `TRACK_5_COMPLIANCE_REGULATORY` (routes via `/sync-hub` to `specs/SECURITY_AND_OPS.md` + `specs/ops/regional-compliance-matrix.yaml` + `specs/PRODUCT.md`, with `follow_up_skills: ["/architect"?, "/epic-sync", "/viz-spec"]` and `supersedes_control_id`).
   - Signal originating from D5 / internal tooling / MCP / skill upstream $\rightarrow$ `TRACK_4_SKILL_TOOL`.
   - Signal originating from D1 / competitor / pricing $\rightarrow$ `TRACK_1_PRODUCT_COMPETITOR`.
2. **Stage 2 (Blast-Radius Anchor & Stack Scan, $< 10\text{ms}$):**
   - Scans `specs/index.yaml` and manifests to match keywords with project anchors (`[@api:*]`, `[@entity:*]`, `[@adr:*]`, `[@fr:*]`, `[@pattern:*]`).
   - Populates `impacted_anchors` and `impacted_hubs`.
3. **Stage 3 (Tier-2/Tier-3 Decision Cascade for Ambiguous Signals):**
   - When a signal crosses multiple domains or confidence $< 0.85$, invokes `DecisionProviderRegistry.evaluate_tier2(...)` to determine primary track, secondary tracks, severity, and urgency.

### 5.2. Strict Compound Track Causal Execution Order
When an external event triggers multiple tracks simultaneously, proposals MUST be executed in strict causal sequence:

$$\text{TRACK\_3\_SECURITY\_CVE} \longrightarrow \text{TRACK\_5\_COMPLIANCE\_REGULATORY} \longrightarrow \text{TRACK\_1\_PRODUCT\_COMPETITOR} \longrightarrow \text{TRACK\_2\_ARCH\_STACK} \longrightarrow \text{TRACK\_4\_SKILL\_TOOL}$$

1. **`TRACK_3_SECURITY_CVE` First:** Patch security and supply-chain vulnerabilities first (`SECURITY_AND_OPS.md`, `.iwish/audit-rules/`).
2. **`TRACK_5_COMPLIANCE_REGULATORY` Second:** Update regional compliance obligations, statutory supersessions (`supersedes_control_id`), and Hub #6 controls (`sync-hub` on `SECURITY_AND_OPS.md` + `regional-compliance-matrix.yaml`), then cascade to architecture/roadmap/workbench (`architect`, `epic-sync`, `viz-spec`).
3. **`TRACK_1_PRODUCT_COMPETITOR` Third:** Adjust product scope, functional requirements, or market positioning (`diverge-idea`, `idea-challenger`, `sync-prd-roadmap`).
4. **`TRACK_2_ARCH_STACK` Fourth:** Re-architect components, upgrade frameworks, or adjust capacity thresholds (`party-mode`, `architect`, `viz-spec`, `sync-hub`).
5. **`TRACK_4_SKILL_TOOL` Fifth:** Upgrade tooling, MCP servers, or agent skills to support the new stack (`self-evolve`, `reflect`).

### 5.3. Zero Silent SSOT Mutation
All proposals are written to `.iwish/radar/pending-proposals.jsonl`. The Horizon Radar NEVER mutates canonical `specs/*.md` or `specs/index.yaml` silently during background scans. Application of changes requires explicit proposal approval (`dispatch_approved_proposal` or human gate).

---

## 6. The 5 Compaction & Pruning Laws

To prevent unbounded knowledge explosion, `compact_and_prune` enforces 5 strict laws:

1. **Law 1: Unverified Signal TTL Purge & Assess Archival:**
   - Any `SIGNAL` with only 1 source older than 30 days is purged.
   - Any `ASSESS` signal without active trial progression older than 180 days is archived.
2. **Law 2: Stack-Pruning of Inactive Packages:**
   - Topics or signals tracking dependencies no longer present in `package.json`, `pyproject.toml`, or `Cargo.toml` are pruned or set to `INACTIVE_PRUNED`.
3. **Law 3: ACE Harm Eviction:**
   - In alignment with Agent Continuous Evolution (ACE), any heuristic or signal with `harmful > helpful` feedback is evicted immediately.
4. **Law 4: Post-Graduation Compaction:**
   - When a topic graduates to `ADOPT`, intermediate assessment and trial logs are compressed into a single canonical pointer (`graduated_to: "[@adr:...]" | "[@pattern:...]"`) and the dossier is streamlined.
5. **Law 5: Living Dossier Token Cap ($\le 1,500$ tokens):**
   - Each topic dossier (`specs/library/radar/<topic-slug>.md`) is capped at 1,500 tokens (~6,000 characters). Older historical logs in `contested-and-deprecated` are compacted into bullet summaries when this threshold is exceeded.
6. **Rejection Memory TTL (90 days):**
   - Rejected proposal fingerprints in `.iwish/radar/rejected-fingerprints.jsonl` suppress duplicate re-alerting for 90 days and are pruned automatically by `compact_and_prune()`.

---

## 7. 3-Ring Competitor Taxonomy (`D1_COMPETITOR_AND_MARKET`)

When Plane A synthesizes `D1` topics in Wave 1, it MUST span all three concentric rings so strategic threats from outside 1:1 clones are never missed:
1. **Ring 1 — `direct`:** Products solving the exact same core problem for the same ICP and segment.
2. **Ring 2 — `feature_overlap`:** Products outside the primary category that share one or more core workflows, UX patterns, or AI capabilities (risk of horizontal expansion or benchmarkable UX innovation).
3. **Ring 3 — `same_icp_budget`:** Alternative suites, ERPs, agencies, spreadsheets/manual workflows, or general-purpose AI agents competing for the same buyer's budget and daily habit.

---

## 8. 2-Axis Anti-Bias Evaluation & Zero-Novelty Honesty Mandate

### 8.1. Independent 2-Axis Matrix (Plane A Judgment -> Plane B Validation & Storage)
- **Axis 1 — Relationship to Current Baseline (`alignment`):** `ALIGNED` | `CONTRARIAN` | `ADJACENT`.
- **Axis 2 — Strategic Action Lane (`strategic_stance`):**
  - 🔴 **`ACT_NOW`:** Critical CVEs, imminent breaking changes affecting pinned stack, mandatory regulatory deadlines.
  - ⚡ **`CHALLENGE_ASSUMPTIONS`:** Obsolescence threats, contrarian industry trends contradicting current `ARCHITECTURE.md` / `PRODUCT.md` / Anti-Goals, or major adjacent pivot opportunities.
  - 🟡 **`TRIAL_OR_EVALUATE`:** Promising competitor features, new libraries, or benchmark shifts worthy of a bounded spike.
  - 🔵 **`WATCH_HORIZON`:** Single-source early signals (`SIGNAL`) or newer major versions pinned as `DEFERRED_UNTIL_UPGRADE`.
  - ⚪ **`NOISE_FILTERED`:** Strictly reserved for low-signal PR/clickbait lacking S1–S3 evidence or completely unrelated to the industry, stack, competitors, and ICP. **Plane B enforces an anti-bias guard:** any `CONTRARIAN` signal tagged `NOISE_FILTERED` is automatically elevated to `CHALLENGE_ASSUMPTIONS`.

### 8.2. Zero-Novelty & Failure Honesty Mandate
- If no genuinely new material event occurred since `last_checked_at`, Plane A MUST call `mark_topic_scanned(..., outcome="NO_NEW_SIGNALS_DETECTED")` (or `"CORROBORATION_ONLY"` when only additional sources confirm an already-tracked event). NEVER fabricate findings.
- If all fetches fail, record `"SCAN_FAILED"` so `last_checked_at` is NOT advanced and the failure appears transparently in `DIGEST.md` Section 7 (*Source Health & Scan Failure Warnings*).

---

## 9. Deterministic Cross-Source Dedup, Proposal Lifecycle & `DIGEST.md`

1. **Cross-Source Dedup Precedence (`ingest_signal`):**
   - Step 0: Suppress if matched against active 90-day `.iwish/radar/rejected-fingerprints.jsonl`.
   - Step 1 (Exact): Match `canonical_event_key` (CVE ID or release tag).
   - Step 2 (Exact): Match canonicalized URL (`utm_*`/`ref`/`fbclid` stripped) within 60 days.
   - Step 3 (Fallback only when no conflicting event keys AND no conflicting version tokens like `19.1` vs `19.2`): Character 3-gram title Jaccard $\ge 0.65$ OR word 4-gram body Jaccard $\ge 0.65$ within 60 days on the same topic.
   - Match result: Merge into existing signal's `sources[]` (`CORROBORATING_SOURCE_MERGED`), auto-promote `SIGNAL -> ASSESS` ONLY at `>= 2` independent publishers (`canonical_publisher_key`: multi-tenant aware `github.com/{owner}`, `huggingface.co/{org}` vs standalone domain), emit zero duplicate proposals.
2. **Anti-Fatigue Proposal Funnel & On-Demand Horizon Promotion:**
   - Only actionable stances (`ACT_NOW`, `CHALLENGE_ASSUMPTIONS`, `TRIAL_OR_EVALUATE`) or explicit CVEs auto-emit into `pending-proposals.jsonl`.
   - `WATCH_HORIZON` signals remain clean **Horizon Reference Pulse** items in `DIGEST.md` Section 4 with their `signal_id`; users can promote any reference item on demand via `iwish radar promote --signal-id <id>`.
3. **Proposal Resolution & 1-Click R&D Handoff (`resolve_proposal`):**
   - `approve` / `dispatch` -> marks `dispatched` and emits concrete `handoff_plan` (`target_skill`, `target_repo_url`, `invalidates_assumption`, `impacted_hubs`, `impacted_anchors`, `dossier_path`, `digest_path`, `next_step_prompt`). Open-source GitHub repo discoveries in `TRIAL_OR_EVALUATE` route directly to `/absorb-repo <url>`; HuggingFace/SLM benchmarks route to `/tech-solution-research`.
   - `defer` -> marks `deferred` with `snooze_until` (suppressed from hooks & readiness checks until expiry).
   - `reject` -> marks `rejected` with rationale + records 90-day fingerprint in `rejected-fingerprints.jsonl`.
4. **Differential Executive Briefing, Full Crawled Catalog & Timestamped History (`specs/library/radar/`):**
   - Rendered deterministically via `iwish radar digest`:
     - Stable latest pointers: `specs/library/radar/DIGEST.md` (Section 0 *30-Second Executive Delta*, 5 stance lanes with `Why Not Actioned` / `triage_rationale`, Section `4B` *Crawled Horizon Catalog Summary*, Zero-Novelty ledger, Empty-Source Guard, and Section `8` *Chronological Scan History*) + `specs/library/radar/LAST_SCAN_CATALOG.md` (100% of deduplicated crawled items with links, descriptions, metrics & disposition).
     - Collision-free human-browsable timeline: `specs/library/radar/history/YYYY-MM-DD_HH-MM_rNN_digest.md` & `..._rNN_catalog.md` (plus legacy `.iwish/radar/digests/YYYY-MM-DD.md`).

---

## 10. Radar v4.1 Parallel Collectors & Modular Domain Watchpacks (`templates/runtime/radar-packs/`)

1. **Project-Selective Modular Watchpacks (9 Curated Packs — NEVER forced global):** Plane A inspects `available_watchpacks`, `declared_jurisdictions`, and `cost_benchmark_sources` in Wave 1 and applies ONLY packs matching the project's domain (`ai-models-and-local-slm`, `agent-harness-and-sdlc`, `security-and-supply-chain`, `web-cloud-saas`, `vietnam-sme-saas-and-compliance`, `fintech-and-payments`, `design-and-frontend-ux`, `global-regulatory-and-ai-compliance`, `cloud-finops-and-infra-pricing`) via `iwish radar apply-pack <pack_id>`. When `regional-compliance-matrix.yaml` or `unit-economics-and-finops.yaml` introduces new regions or cloud providers not yet covered by `applied_watchpacks`, flag `RADAR_UPGRADE_NEEDED` and recommend the matching pack/topic delta via `Unified Inline Ask`.
2. **Parallel 0-Auth Collector Architecture (`ThreadPoolExecutor`, `max_workers=8`, intra-scan URL dedup, `radar-last-scan-catalog.json`):**
   - **Security Trio (`D4`):** Lockfile-first `extract_dependency_records()` -> OSV.dev batch (`ecosystem` + exact `version` up to 50 deps) + 0-auth GitHub REST `/advisories` + 0-auth CISA KEV catalog.
   - **GitHub Intelligence (Push + Pull Discovery):** Releases/Tags Atom + raw `CHANGELOG.md` + `/orgs/{org}/repos?sort=created` + `/users/{user}/repos?sort=created` + ISO-date GitHub Search Trending + Local Star-Velocity Snapshots + **Non-Trending Pull Discovery** (`github_niche_queries`: `pushed:>30d`, `stars:min..max`, `archived:false`, best-match relevance sort for `20-800★` hidden gems; `github_rfcs`: upstream RFC/breaking-change issue watch on core dependencies; `upcoming_roadmap_epics` auto-extracted from `specs/ROADMAP.md` for Pre-Epic Capability Hunts).
   - **AI/SLM & Research (`0-auth`):** HuggingFace Hub (`api/models` org/trending + `api/daily_papers`) + **ArXiv Atom API** (`export.arxiv.org/api/query`).
   - **Early VoC, Commercial Launches & Registries (`0-auth`):** **Hacker News Algolia API** (`hn.algolia.com/api/v1/search_by_date`), **npm & PyPI Package Registries** (`registry.npmjs.org`, `pypi.org/pypi/.../json`), **Product Hunt Atom**, and stack-matched **Vendor Engineering RSS** (`blog.cloudflare.com/rss/`, `supabase.com/rss.xml`, `lobste.rs/rss`).

---

## 11. Full CLI & Legacy MCP Surface Reference
- Primary seed & pack management: `iwish radar seed`, `iwish radar list-packs`, `iwish radar apply-pack <pack_id>`, `iwish radar init --include-project-suggestions`, `iwish radar upsert-topic`, `iwish radar set-cadence`, `iwish radar pause-topic`.
- Collection, evaluation & catalog curation: `iwish radar collect --due-only`, `iwish radar mark-scanned`, `iwish radar ingest`, `iwish radar annotate-catalog`, `iwish radar promote`, `iwish radar digest`, `iwish radar resolve`, `iwish radar dispatch`, `iwish radar check`, `iwish radar shortlist`, `iwish radar proposals`.
- Watchlocks & maintenance: `iwish radar register-upstream`, `iwish radar audit-watchlocks`, `iwish radar scan`, `iwish radar compact` (legacy MCP parity via `iwish_memory_evolve(action='radar_*')`).

