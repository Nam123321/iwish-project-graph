---
name: radar
version: "4.1.0"
binds_flow: radar
default_hitl_profile: interactive
aliases:
  - horizon-radar
category: capability-governance
description: "Monitors 5-dimension horizon signals (3-ring competitors, modular watchpacks, GitHub/HF trending, lockfile CVE/GHSA/KEV, tooling) with anti-bias evaluation and differential DIGEST.md. Use when running `/radar`. For repos use absorb-repo."
use_when:
  - Synthesizing or refreshing project-specific horizon radar topics (`D1..D5` + disruption watch) in Plane A from active Hubs
  - Collecting deterministic Atom/RSS/OSV/git signals alongside bounded `search_web` & installed MCP scans with zero-novelty honesty
  - Evaluating new signals on the 2-Axis Anti-Bias matrix (`alignment` x `strategic_stance`) without confirmation bias
  - Generating `specs/library/radar/DIGEST.md` and resolving proposals (`approve`/`defer`/`reject`) with explicit downstream handoff plans
  - Auditing and auto-healing upstream watchlocks across absorbed repositories, CLIs, MCP servers, and skill-packs (`G-UPSTREAM-RADAR-REGISTERED`)
do_not_use_when:
  - Ingesting and topological mapping of a whole external repository codebase (use `absorb-repo`)
  - Convening an adversarial multi-agent debate council on internal implementation plans (use `party-mode`)
  - Scoring and admitting internal operational friction or post-mortem RCA lessons (use `reflect`)
  - Orchestrating automated 7-target capability refactoring or skill mutations (use `self-evolve`)
reads_hubs:
  - .iwish/radar/subscriptions.yaml
  - .iwish/radar/signals.jsonl
  - .iwish/radar/pending-proposals.jsonl
  - specs/index.yaml
  - specs/PRODUCT.md
  - specs/ARCHITECTURE.md
  - specs/AI_AND_AGENTS.md
  - specs/SECURITY_AND_OPS.md
  - specs/ROADMAP.md
mutates_hubs:
  - .iwish/radar/subscriptions.yaml
  - .iwish/radar/signals.jsonl
  - .iwish/radar/pending-proposals.jsonl
  - specs/library/radar/*.md
required_anchors:
  - '[@pattern:HORIZON-RADAR-5DIM]'
references:
  - references/radar-5dim-lifecycle-and-4track-router.md
provides_contracts:
  - file:.iwish/radar/subscriptions.yaml
  - file:.iwish/radar/signals.jsonl
  - file:.iwish/radar/pending-proposals.jsonl
  - file:specs/library/radar/DIGEST.md
consumes_contracts: []
default_tools:
  - "Dual-Surface Plane B CLI & Compat MCP: `iwish radar seed|list-packs|apply-pack|init|collect|mark-scanned|upsert-topic|set-cadence|pause-topic|ingest|promote|annotate-catalog|scan|check|proposals|resolve|digest|dispatch|register-upstream|audit-watchlocks|compact` (plus `legacy_8` compat `iwish_memory_evolve(action='radar_*')`)"
  - "Native file inspection (`read_file`, `rg`), `search_web`, any installed project MCP web/knowledge tools, and SQLite FTS5 search"
outputs:
  - .iwish/radar/subscriptions.yaml
  - .iwish/radar/signals.jsonl
  - .iwish/radar/pending-proposals.jsonl
  - specs/library/radar/DIGEST.md
  - specs/library/radar/LAST_SCAN_CATALOG.md
  - specs/library/radar/history/*.md
  - specs/library/radar/*.md
---

# `radar` — Plane A Cognitive, Anti-Bias Horizon Radar & E2E Decision Engine (`[@pattern:HORIZON-RADAR-5DIM]`)

## 1. Plane A vs Plane B Constitutional Architecture (`.iwish/flows/radar.yaml`)
The `radar` skill enforces strict PA4+ separation between **Plane A cognitive synthesis/evaluation** and **Plane B deterministic kernel** (`src/iwish/sync_engine/horizon_radar.py`):
- **Wave-Stepped Dispatch (`Pattern 5.3`):** Run `iwish brief radar` to load the active radar wave into the Turn-Tail Recency Zone, require `<= 15`-line `mode:return-to-caller` subagent receipts when fanning out multi-dimension scans, and advance fail-closed via `iwish brief radar --wave next`.
- **Wave 1 — Plane A Topic, Modular Watchpack & Source Synthesis (`radar_seed` -> `Unified Inline Ask` -> `apply-pack` / `upsert-topic`):**
  1. Call `iwish radar seed` (`action="radar_seed"`) to inspect deterministic project facts (active Hubs, tech stack, lockfile ecosystems, watchlocks, `available_watchpacks`, `declared_jurisdictions`, `cost_benchmark_sources`, `hubs_fingerprint`, `initialization_mode`).
  2. Read active Hubs directly (`PRODUCT.md`, `competitor-teardown.md`, `ARCHITECTURE.md`, `AI_AND_AGENTS.md`, `SECURITY_AND_OPS.md`, `ROADMAP.md`) in Plane A and synthesize **project-specific** topics across `D1..D5`:
     - **Project-Selective Modular Watchpacks (NEVER forced global):** Inspect `available_watchpacks` (`ai-models-and-local-slm`, `agent-harness-and-sdlc`, `security-and-supply-chain`, `web-cloud-saas`, `vietnam-sme-saas-and-compliance`, `fintech-and-payments`, `design-and-frontend-ux`, `global-regulatory-and-ai-compliance`, `cloud-finops-and-infra-pricing`) and select ONLY the packs matching THIS project's actual domain, declared target jurisdictions (`declared_jurisdictions` from `specs/ops/regional-compliance-matrix.yaml`), and infrastructure/cost model (`cost_benchmark_sources` from `specs/architecture/unit-economics-and-finops.yaml`); whenever `declared_jurisdictions` or `cost_benchmark_sources` exist in `radar_seed` output without matching applied packs, proactively flag `"RADAR_UPGRADE_NEEDED"` and recommend applying `global-regulatory-and-ai-compliance` and/or `cloud-finops-and-infra-pricing`. Customize or add domain-specific GitHub orgs/authors/HuggingFace orgs/HN/ArXiv/npm/PyPI/Vendor RSS per project.
     - **3-Ring Competitor Taxonomy (`D1`):** MUST cover (1) `direct` competitors, (2) `feature_overlap` solutions sharing core workflows/UX/AI patterns, and (3) `same_icp_budget` substitutes competing for the same buyer budget or habit.
     - **Pre-Epic Capability Hunt (Non-Trending Pull Discovery):** Inspect `upcoming_roadmap_epics` returned by `iwish radar seed` (`specs/ROADMAP.md`) and synthesize `>= 1` problem-driven hunt topic targeting upcoming bottlenecks using `github_niche_queries` (`pushed:>30d`, `stars:10..3000`, relevance sort — catches hidden `20-800★` gems missed by Trending), `github_rfcs` on core dependencies (3-6mo early warning on breaking proposals), and low-threshold `hn_queries` (`min_points: 10`).
     - **Cascading Obsolescence / Disruption Watch (`>= 1` topic):** Explicitly attach `is_disruption_watch: true` and `invalidates_assumption: "<current architecture/product assumption>"` to watch paradigms or native harness features that could obsolete current code or Anti-Goals.
     - **Zero Empty-Source Topics (`H1`):** Attach concrete `sources` (`search_queries`, `github_repos`, `github_orgs`, `github_authors`, `github_niche_queries`, `github_rfcs`, `goodailist_queries`, `huggingface_orgs`, `trending`, `huggingface_trending`, `hn_queries`, `arxiv_queries`, `npm_packages`, `pypi_packages`, `rss_feeds`, `watch_urls`) to every active topic — never leave `D5` or any non-D4 topic sourceless.
     - **Dual-Scope Support (`--scope project|skills|all`) & GoodAIList 5-Tactic Integration:** Use `--scope skills` (stored in `.iwish/radar/skill-subscriptions.yaml`) to monitor `tech_volatility: high|medium` skills & packs and emit `SKILL_KNOWLEDGE_DRIFT` proposals routing to `/self-evolve` -> `/eval-skill`. Query `goodailist_queries` (`https://goodailist.com/api/repos`) with Dual-Slice Anti-Legacy-Bias (`star_7d` Momentum Leaders + `is_new`/`20..3000` stars `star_7d_pct >= 15%` Breakout Hidden Gems), exact `artifact_type` (`skill`, `mcp_server`, `product_candidate`, `model`, `benchmark`), `iwish radar shortlist --from-url "<url>"` human-curated shortlist intake, 3-Gate anti-hype checks (`archived==false`, `contributors>=2` bus-factor check, Layer-3 source read), and cross-publisher corroboration (`publisher_key: "goodailist.com"`).
  3. Present proposed Watchpacks + custom topics via **Unified Inline Ask** (include `"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt"`), persist confirmed packs via `iwish radar apply-pack <pack_id>` and topics via `iwish radar upsert-topic --init-mode user_confirmed`, and emit a **single-line optional `/schedule` suggestion** — NEVER auto-create a cron without user consent.
- **Wave 2 — Dual-Mode Collection & Zero-Novelty Honesty (`radar_collect` + `search_web` -> `mark-scanned`):**
  1. Run `iwish radar collect --due-only` (`action="radar_collect"`) first (`0` LLM tokens, parallel `ThreadPoolExecutor`, 0-auth baseline with optional `GITHUB_TOKEN` boost):
     - **Security (`D4`):** Lockfile-scoped OSV.dev (`ecosystem` + exact `version` up to 50 deps), 0-auth GitHub REST Global Security Advisories (`/advisories`), CISA KEV active exploits, and `git ls-remote` watchlocks.
     - **Multi-Ecosystem Intelligence:** GitHub `releases.atom`/`tags.atom`/raw `CHANGELOG.md`/Key Org repos/Key Author repos/dynamic ISO-date Trending + Star-Delta snapshots, 0-auth HuggingFace Hub (models & daily papers), Hacker News Algolia discussions, ArXiv Atom papers, npm/PyPI package registries, and vendor/Product Hunt RSS feeds. Persists full deduplicated catalog to `.iwish/state/radar-last-scan-catalog.json`.
     - Automatically flags `empty_source_topics`, prioritizes `disruption_briefs`, and allocates `plane_a_search_queue` across domains (`D4 -> D2 -> D3 -> D1 -> D5`) while `apply-pack global-regulatory-and-ai-compliance` synthesizes per-jurisdiction topics (`compliance-reg-<region>`) whenever `specs/ops/regional-compliance-matrix.yaml` exists.
  2. Execute Plane A `search_web` (and installed MCP web/knowledge tools) strictly from `last_checked_at` onward, respecting the dynamically scaled `max_queries_per_scan`. Filter GitHub/HF Trending items critically for genuine project relevance or contrarian disruption (NEVER auto-promote viral hype).
  3. **Zero-Novelty & Failure Honesty Mandate:**
     - If no genuinely new material event exists since `last_checked_at`, MUST report **`NO_NEW_SIGNALS_DETECTED`** (or **`CORROBORATION_ONLY`** when only additional publishers confirm a stored event) — NEVER fabricate signals or rehash old news.
     - If structured/web fetches fail 100%, record **`SCAN_FAILED`** (preserves `last_checked_at` for retry). If partial failures occur (`>= 50%` succeeded), record **`PARTIAL_FETCH_ERROR`**.
     - Always call `iwish radar mark-scanned --topic-id <id> --outcome <outcome>` for every scanned topic.
- **Wave 3 — 2-Axis Anti-Bias Evaluation, Anti-Fatigue Funnel, Differential `DIGEST.md` & Decision Gate (`ingest` -> `digest` -> `resolve` / `promote`):**
  1. **Anti-Bias 2-Axis Rule & Cross-Dimension Correlation (Plane A judgment; Plane B validates & stores):**
     - **Axis 1 (`alignment`):** `ALIGNED` | `CONTRARIAN` | `ADJACENT`.
     - **Axis 2 (`strategic_stance`):** `ACT_NOW` | `CHALLENGE_ASSUMPTIONS` | `TRIAL_OR_EVALUATE` | `WATCH_HORIZON` | `NOISE_FILTERED`.
     - **Forbidden Confirmation Bias:** NEVER classify a signal as `NOISE_FILTERED` merely because it contradicts current `ARCHITECTURE.md`, `PRODUCT.md`, tech stack, or legacy Anti-Goals — elevate to `CHALLENGE_ASSUMPTIONS` with explicit `cost_of_inaction`, `challenged_anchors`, `invalidates_assumption`, and `recommended_next_skill`.
     - Correlate across dimensions in Plane A (e.g., D3 model release + D1 competitor adoption -> compound signal; D4 CVE + D3 trial candidate -> immediate `ACT_NOW`).
  2. Call `iwish radar ingest`:
     - Deterministic version-guarded cross-source dedup (`canonical_event_key` -> canonical URL -> version-guarded char 3-gram / word 4-gram Jaccard `>= 0.65`) with **Publisher-Aware Source Diversity** (`SIGNAL -> ASSESS` promotion requires `>= 2` independent publishers via `canonical_publisher_key`, avoiding multi-tenant collapse on `github.com/{org}`).
     - **Anti-Fatigue Proposal Funnel & Full Transparency:** Only actionable stances (`ACT_NOW`, `CHALLENGE_ASSUMPTIONS`, `TRIAL_OR_EVALUATE`) or CVEs auto-emit `pending-proposals.jsonl`. Every `WATCH_HORIZON` / `NOISE_FILTERED` signal MUST include `--triage-rationale` explaining why it was not escalated; optionally annotate non-actioned crawled items via `iwish radar annotate-catalog --item-key <url> --rationale "..."`.
  3. Run `iwish radar digest` (`action="radar_digest"`) to write Differential `specs/library/radar/DIGEST.md` (30s Delta + `WATCH_HORIZON` with `Why Not Actioned` + Section `4B` Crawled Catalog Summary + Section `8` Chronological Scan History), `specs/library/radar/LAST_SCAN_CATALOG.md`, and collision-free timestamped snapshots `specs/library/radar/history/YYYY-MM-DD_HH-MM_rNN_{digest,catalog}.md`, then run `iwish radar compact`.
  4. Present concise executive delta + Horizon reference highlights + link to `specs/library/radar/DIGEST.md` via **Unified Inline Ask** (`Approve & Dispatch` / `Defer 30d` / `Reject + Rationale` / `Promote Horizon Signal` / `Pause to read DIGEST.md first`), calling `iwish radar resolve` or `iwish radar promote` — **Zero Silent SSOT Mutation**. On approval, follow the returned `handoff_plan` (`/fast-patch`, `/sync-hub` + `follow_up_skills` `[/architect, /epic-sync, /viz-spec]` for `TRACK_5_COMPLIANCE_REGULATORY` including `supersedes_control_id`, `/absorb-repo <url>`, `/tech-solution-research`, `/idea-challenger`, `/party-mode`, `/architect`, `/sync-prd-roadmap`, `/self-evolve`).

---

## 2. Parser Contracts & 1:1 CLI / MCP Surface

| Action Intent | CLI Command (`iwish radar ...`) | `legacy_8` MCP Compat (`iwish_memory_evolve`) | Produced Artifact & State Mutation |
| :--- | :--- | :--- | :--- |
| **Export Plane A Seed Facts** | `iwish radar seed` | `action="radar_seed"` | Returns active Hubs, lockfile ecosystems, watchlocks, `available_watchpacks`, `hubs_fingerprint` |
| **List / Apply Modular Watchpack** | `iwish radar list-packs` / `iwish radar apply-pack <pack_id>` | `action="radar_list_packs"` / `"radar_apply_pack"` | Merges domain-specific curated orgs, HF models, trending & feeds for THIS project only |
| **Initialize Seed Subscriptions** | `iwish radar init --include-project-suggestions` | `action="radar_init"` | Writes neutral seed `.iwish/radar/subscriptions.yaml` (`initialization_mode`) |
| **Upsert Topic / Set Cadence** | `iwish radar upsert-topic --topic-id <id> --sources-json '{...}' --invalidates-assumption "..." --init-mode user_confirmed` | `action="radar_upsert_topic"` / `"radar_set_cadence"` | Persists Plane A topics, 3-ring metadata, disruption assumptions, sources & cadences |
| **0-Token Structured Collect** | `iwish radar collect --due-only` | `action="radar_collect"` | Fetches Atom/Changelog/GitHub Orgs/Authors/Trending, HuggingFace Hub, RSS, OSV/REST GHSA/CISA KEV with ETag cache & mutex lock |
| **Mark Topic Scanned** | `iwish radar mark-scanned --topic-id <id> --outcome NO_NEW_SIGNALS_DETECTED` | `action="radar_mark_scanned"` | Advances `last_checked_at`/`next_due_at` (preserves timestamp on `SCAN_FAILED`) |
| **Ingest, Dedup & Route Signal** | `iwish radar ingest --topic-id <id> --title "..." --alignment CONTRARIAN --strategic-stance CHALLENGE_ASSUMPTIONS` | `action="radar_ingest"` | Scrubs secrets/IDPI, version-guarded dedup, publisher diversity, anti-fatigue funnel (auto-proposals for actionable stances only) |
| **Promote Horizon Signal** | `iwish radar promote --signal-id <id> --strategic-stance TRIAL_OR_EVALUATE` | `action="radar_promote"` | Promotes a `WATCH_HORIZON` reference signal into an actionable pending proposal on user demand |
| **Render Differential Digest** | `iwish radar digest` | `action="radar_digest"` | Renders Differential `specs/library/radar/DIGEST.md` (30s Delta + Reference Pulse + Empty-Source Guard) + dated snapshot |
| **Resolve / Dispatch Proposal** | `iwish radar resolve --proposal-id <id> --decision approve\|defer\|reject --rationale "..."` | `action="radar_resolve"` / `"radar_dispatch"` | Updates proposal state, stores rejection fingerprint (90d TTL), emits `handoff_plan` |
| **Pre-Epic / Pre-Plan Check** | `iwish radar check --anchors <anchors> [--live]` | `action="radar_check"` | `<50ms` check surfacing pending `ACT_NOW`/`CRITICAL` CVEs & `CHALLENGE_ASSUMPTIONS` |
| **Watchlocks & Compaction** | `iwish radar register-upstream` / `audit-watchlocks` / `compact` | `action="radar_register"` / `"radar_audit_watchlocks"` / `"radar_compact"` | Maintains `G-UPSTREAM-RADAR-REGISTERED` & enforces 5 Compaction Laws + 90d rejection TTL |

---

## 3. Point-of-Need Craft References
- [5-Dimension Horizon Radar Lifecycle, Anti-Bias Matrix, Dedup & 4-Track Impact Router](references/radar-5dim-lifecycle-and-4track-router.md)
