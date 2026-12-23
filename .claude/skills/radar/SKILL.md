---
name: radar
version: "4.1.0"
binds_flow: radar
control_mode: read_only_ephemeral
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
  - "Dual-Surface Plane B CLI & Compat MCP: `iwish radar seed|list-packs|apply-pack|collect|ingest|digest|resolve|check` (plus `legacy_8` compat `iwish_memory_evolve(action='radar_*')` — full 22-command surface in `references/radar-5dim-lifecycle-and-4track-router.md`)"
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
- **Wave-Stepped Dispatch (`Pattern 5.3`):** Run `iwish brief radar` to load the active radar wave into the Turn-Tail Recency Zone, require concise `mode:return-to-caller` subagent receipts (record 1-line `skip_rationale` if skipped) when fanning out multi-dimension scans, and advance fail-closed via `iwish brief radar --wave next`.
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
  1. Run `iwish radar collect --due-only` (`action="radar_collect"`) first (`0` LLM tokens, parallel `ThreadPoolExecutor`: OSV.dev/REST GHSA/CISA KEV, GitHub Atom/Orgs/Trending/Star-Delta, HuggingFace, HN, ArXiv, npm/PyPI, RSS) to persist `.iwish/state/radar-last-scan-catalog.json` and allocate `plane_a_search_queue` (`D4 -> D2 -> D3 -> D1 -> D5`).
  2. Execute Plane A `search_web` / installed MCP tools from `last_checked_at` onward within `max_queries_per_scan`, filtering viral hype critically.
  3. **Zero-Novelty & Failure Honesty:** If nothing new occurred, record `NO_NEW_SIGNALS_DETECTED` or `CORROBORATION_ONLY`; on 100% / partial fetch failure record `SCAN_FAILED` / `PARTIAL_FETCH_ERROR`. Always finish each topic with `iwish radar mark-scanned --topic-id <id> --outcome <outcome>`.
- **Wave 3 — 2-Axis Anti-Bias Evaluation, Anti-Fatigue Funnel, Differential `DIGEST.md` & Decision Gate (`ingest` -> `digest` -> `resolve` / `promote`):**
  1. **Anti-Bias 2-Axis Matrix:** Evaluate `alignment` (`ALIGNED | CONTRARIAN | ADJACENT`) x `strategic_stance` (`ACT_NOW | CHALLENGE_ASSUMPTIONS | TRIAL_OR_EVALUATE | WATCH_HORIZON | NOISE_FILTERED`). Never dismiss architecture-contradicting signals as noise — elevate to `CHALLENGE_ASSUMPTIONS` with `cost_of_inaction`, `challenged_anchors`, and `invalidates_assumption`.
  2. Call `iwish radar ingest` (version-guarded dedup, publisher diversity `>= 2` independent keys, auto-proposals only for actionable stances/CVEs, `--triage-rationale` for deferred items).
  3. Run `iwish radar digest` + `iwish radar compact` to update `specs/library/radar/DIGEST.md`, `LAST_SCAN_CATALOG.md`, and `history/` snapshots.
  4. Present concise executive delta via **Unified Inline Ask** (`Approve & Dispatch` / `Defer 30d` / `Reject + Rationale` / `Promote Horizon Signal` / `Pause to read DIGEST.md first`), calling `iwish radar resolve` or `iwish radar promote` (**Zero Silent SSOT Mutation**) and following the returned `handoff_plan`.

---

## 2. Core CLI / MCP Surface & Craft Reference

| Action Intent | Core Command (`iwish radar ...`) | `legacy_8` Compat |
| :--- | :--- | :--- |
| **Seed & Packs** | `iwish radar seed` / `list-packs` / `apply-pack <id>` | `radar_seed` / `radar_list_packs` / `radar_apply_pack` |
| **Init / Upsert** | `iwish radar init --include-project-suggestions` / `upsert-topic` | `radar_init` / `radar_upsert_topic` |
| **Collect & Mark** | `iwish radar collect --due-only` / `mark-scanned` | `radar_collect` / `radar_mark_scanned` |
| **Ingest & Digest** | `iwish radar ingest` / `digest` / `compact` | `radar_ingest` / `radar_digest` / `radar_compact` |
| **Resolve & Check** | `iwish radar resolve` / `promote` / `check --anchors ...` | `radar_resolve` / `radar_promote` |

- **Full 22-Command Contract, Watchlocks & 4-Track Router:** [5-Dimension Horizon Radar Lifecycle, Anti-Bias Matrix, Dedup & 4-Track Impact Router](references/radar-5dim-lifecycle-and-4track-router.md)
