// Auto-generated CORS-Free Live Visual SSOT Bundle (I-Wish 2.0)
(function() {
  const bundle = {
  "project": "iwish-project-graph",
  "architecture_strategy": "",
  "phases": [],
  "decisions": [
    {
      "id": "ADR-001",
      "anchor": "[@adr:ADR-001]",
      "title": "Initial Architecture & Colocation Baseline",
      "file": "specs/architecture/adr/ADR-001-initial-stack.md",
      "status": "ACTIVE",
      "reversibility": "2-Way Door (Standard)",
      "context": "Establish modular boundaries and SSOT synchronization for `iwish-project-graph`.",
      "considered_options": [
        "1. Monolithic unindexed docs; 2. Sharded `specs/index.yaml` + colocation micro-routers."
      ],
      "pros": [
        "Zero sha256 noise in agent context; deterministic 2-axis SSOT verification."
      ],
      "cons": [],
      "trade_offs": "1. Monolithic unindexed docs; 2. Sharded `specs/index.yaml` + colocation micro-routers.",
      "decision_outcome": "Adopt sharded `specs/index.yaml` + `.iwish/state/sync-lock.json` and feature colocation.",
      "rollback_trigger": "Not explicitly specified in ADR (see tech-stack-phasing.yaml upgrade_trigger thresholds)"
    }
  ],
  "arch_options": [],
  "spec_context": {
    "provenance_role": "derived_visual_artifact",
    "project_overview": {
      "name": "iwish-project-graph",
      "slug": "iwish-project-graph",
      "mode": "greenfield",
      "mission": "Standalone-first headless Rust polyglot code graph, multi-worktree Base+Delta overlay, and federated cross-harness knowledge vault MCP/CLI plugin.",
      "portals": [
        {
          "id": "cli",
          "title": "Self-Contained CLI (`project-graph index|query|trace|impact|vault|compare|export|mcp`)",
          "shell_mode": "chromeless"
        },
        {
          "id": "mcp",
          "title": "2026 Headless MCP Server (`STDIO` Only Default)",
          "shell_mode": "chromeless"
        }
      ],
      "positioning": {
        "discovery_stage": "D1_ELICITATION_AND_BRAINSTORM",
        "consensus_status": "DRAFT_PENDING_ALIGNMENT",
        "pr_headline": "iwish-project-graph — Standalone-first headless Rust polyglot code graph, multi-worktree Base+Delta overlay, and federated cross-harness knowledge vault MCP/CLI plugin.",
        "value_proposition": "Unified 8-Hub SSOT, 2-Tier progressive disclosure, and living interactive HTML workbenches.",
        "target_customer": "Unified 8-Hub SSOT, 2-Tier progressive disclosure, and living interactive HTML workbenches.",
        "north_star_kpis": [
          {
            "metric_id": "`NSM-01`",
            "metric_name": "Spec-to-Code Gate Pass Rate",
            "baseline_target": "`100%`",
            "verification_signal": "`iwish gate`"
          }
        ],
        "differentiators": [
          "Modular domain boundaries backed by verifiable data, API, and UI contracts."
        ],
        "anti_goals": [
          "Never hardcode machine-specific paths, static ports, or unverified domain assumptions."
        ]
      },
      "problem_solution": {
        "problem": "Eliminate specification-to-code drift and multi-harness context loss across the software lifecycle.",
        "selected_approach": "**Core Stack:** Rust `1.82+`, `tree-sitter` (tiered static grammar crates, offline 0-`dlopen`), `rusqlite` (bundled SQLite `3.46+` with FTS5 + `dbstat`), `zstd`, `ignore` (`.gitignore` walker), `gix` / `git2` or strict argv `git`, `cap-std` path sandbox, `serde`/`serde_json` (`BYTE_IDENTICAL` canonical export).",
        "rejected_approaches": [],
        "divergent_options": [
          "**Option A ⭐ (Recommended):** Modular 8-Hub Dual-Axis SSOT with stage-gated interactive discovery (`D1 -> D2 -> D3`).",
          "**Option B (Alternative):** Minimal single-portal MVP scope with deferred secondary portals."
        ],
        "unit_economics": [
          {
            "tier_persona": "**Tier 1 (Baseline / Self-Serve)**",
            "est_unit_cogs_breakdown_compute_storage_inference": "`Calibrate unit compute + storage COGS per workload`",
            "retry_tail_risk_buffer": "`Bounded retry budget`",
            "target_gross_margin": "`>= 75%`",
            "packaging_envelope_guardrail": "`Usage-aligned quota envelope (calibrate during Stage D3)`"
          },
          {
            "tier_persona": "**Tier 2 (Team / Production)**",
            "est_unit_cogs_breakdown_compute_storage_inference": "`Calibrate sustained concurrency + inference COGS`",
            "retry_tail_risk_buffer": "`Burst circuit-breaker`",
            "target_gross_margin": "`>= 72%`",
            "packaging_envelope_guardrail": "`Tiered capacity commitment + overage guardrails`"
          },
          {
            "tier_persona": "**Tier 3 (Dedicated / Enterprise)**",
            "est_unit_cogs_breakdown_compute_storage_inference": "`Isolated storage + SLA compute allocation`",
            "retry_tail_risk_buffer": "`Dedicated rate-limit pool`",
            "target_gross_margin": "`>= 70%`",
            "packaging_envelope_guardrail": "`Committed volume contract + custom SLA`"
          }
        ],
        "strategic_risks": [
          {
            "risk_id": "`RISK-01`",
            "category": "Cross-Boundary Contract Drift",
            "failure_mode": "Unsynchronized schema or API changes across modules",
            "mitigation_strategy": "Automated contract parity checks and SSOT synchronization (`iwish gate`)",
            "linked_adr_fr": "`[@adr:ADR-001]`"
          }
        ],
        "epistemic_claims": [
          {
            "claim_id": "`EP-01`",
            "statement_decision": "Core project mission and `greenfield` mode baseline for `iwish-project-graph`",
            "epistemic_tier": "`[USER_CONFIRMED]`",
            "source_rationale": "`iwish.config.yaml` initialization",
            "clarification_question_validation_plan": "—"
          },
          {
            "claim_id": "`EP-02`",
            "statement_decision": "Initial target persona and MVP workflow latency budget",
            "epistemic_tier": "`[USER_AWARE_ASSUMPTION]`",
            "source_rationale": "Stage D1 baseline hypothesis",
            "clarification_question_validation_plan": "Validate during Stage D2 research & Stage D3 PR/FAQ"
          }
        ]
      }
    },
    "personas": [
      {
        "id": "primary-user",
        "anchor": "[@persona:primary-user]",
        "name": "Primary Operator & Developer",
        "role": "Product Builder & Workspace Operator",
        "portal_access": [
          "cli"
        ],
        "tech_proficiency": "High",
        "jtbd": "Deliver and operate verified features in iwish-project-graph with zero context drift.",
        "pain_points": [
          "Fragmented specifications and stale architecture diagrams across tools."
        ],
        "acceptance_expectations": [
          "Instant, deterministic synchronization between specs, code, and interactive workbenches."
        ]
      }
    ],
    "feature_groups": [
      {
        "group_id": "1-portal---module---feature---story-navigation-tree",
        "title": "1. Portal -> Module -> Feature -> Story Navigation Tree",
        "source": "specs/product/feature-hierarchy-dag.md",
        "items": [
          "**Portals:** `cli` (`AppShell`), `mcp` (`AppShell`)",
          "**Primary Route:** `/overview` (`[@fr:FR-01]`)"
        ],
        "anchors": [
          "[@spoke:feature-hierarchy-dag]",
          "[@fr:FR-01]"
        ]
      },
      {
        "group_id": "functional-requirements",
        "title": "Functional Requirements Capabilities",
        "source": "specs/product/prd-and-functional-reqs.md",
        "items": [
          "[@fr:FR-01] — cli (core)",
          "[@nfr:NFR-01] — Zero-Hardcode & Zero-Hardlink Purity (BLOCKER)",
          "[@fr:FR-02] — Tiered Offline Polyglot AST, Route & DB Extraction (`~15` Core Languages): Extract files, functions, classes, methods, tiered `Variable` bindings (keeping module/exported/handler/env bindings), HTTP routes/calls, SQL/Prisma tables, Markdown sections, and universal ADRs via single-binary `tree-sitter`. (P0)",
          "[@fr:FR-03] — Two-Pass Resolution & Edge Dedup (`local_name_gen`): Run deterministic `unresolved_refs -> resolved_refs` resolution for `CALLS`, `IMPORTS` (with `local_name_gen` dedup), `HTTP_CALLS`, `READS_TABLE`, `MENTIONS`, `TESTS`, and `SUPERSEDES` with edge `provenance` and `index_coverage` (`parse_partial`/`parse_unusable`/`skipped`). (P0)",
          "[@fr:FR-04] — Zstd `lsp_surface` Closure-Repair Cache & Data Catalog Pruning: Serialize deterministic exported symbol surfaces (`v:2` + `surface_sha` + explicit empty rows), compress `defs_blob` via Zstd (`4x-6x`), and skip passive JSON/data catalogs (`> 128 KiB`) and derived plugin mounts. (P0)",
          "[@fr:FR-05] — Single-Writer WAL -> `DELETE` Seal + Direct `< 15 ms` Immutable Reads: Serialize mutations in one writer using WAL, seal published snapshots cleanly to `DELETE` mode, and serve stateless CLI/read-only queries via direct `SQLITE_OPEN_READONLY | immutable` (`0` temp-daemon cold tax). (P0)",
          "[@fr:FR-06] — Multi-Worktree `Base + Git-Delta Overlay` & Fixed `compare`: Share 1 sealed `base.db` (`merge-base-<sha12>.db`) across all git worktrees, index only `git diff` + dirty files into `< 2 MiB` `wt-<id>.delta.db` + `tombstones`, use repo-relative `qualified_name`, and execute accurate cross-worktree graph diffs. (P0)",
          "[@fr:FR-07] — Dual-Layer Federated Cross-Harness Vault (`Layer 1 Files + Layer 2 FTS5`): Persist secret-redacted immutable session capsules & handoff cards in plain Markdown/JSONL under `PG_VAULT_DIR` (default `<git_common_dir>/project-graph-vault/`, SSOT fallback layer) and index them with BM25 + `vault_links` to Axis-2 symbols in `vault-index.sqlite`. (P0)",
          "[@fr:FR-08] — Config-Driven Annotations & External Link/Trace Ingestion: Extract custom tag patterns (e.g., Jira/RFC/host anchors) defined in `.project-graph.yaml` and support idempotent `ingest` for runtime `observed_calls`, SARIF diagnostics, and external link batches keyed by repo-relative `qualified_name`. (P0)",
          "[@fr:FR-09] — Headless IR & Diagram Export (`JSON IR` / `Mermaid` / `DOT`): Export deterministic byte-identical Canonical Graph JSON IR v1 (including `base_sha`, delta flags, layer hints, `index_coverage`), filtered Mermaid, and Graphviz DOT slices for host visual renderers or agent-native diagrams. (P0)",
          "[@fr:FR-10] — 2026 `10`-Tool STDIO MCP Server + `--read-only` PEP + Parent Watchdog: Expose `10` intent-aggregated MCP tools with accurate `readOnlyHint`/`destructiveHint` annotations, IDPI output wrapping, secret redaction, `5,000`-char response caps, `--read-only` write lock, and parent-exit watchdog cleanup. (P0)",
          "[@fr:FR-11] — External CLI Swarm Projection Helper (`doctor` / `env`): Output isolated read-only env descriptors (`PG_CACHE_DIR`, `PG_BASE_DB`, `PG_DELTA_DB`, `PG_VAULT_DIR`) and pre-sliced 3-Zone context JSON for external headless coding CLIs (`0` redundant indexing). (P1)",
          "[@fr:FR-12] — Lazy `mmap` Semantic Vector Pack (`RotSQ` 4-Bit): Optional external pretrained token embedding pack (`0` bytes in core binary, `0` RAM when disabled) enabling multi-signal semantic similarity discovery (`SEMANTICALLY_RELATED`). (P1)"
        ],
        "anchors": [
          "[@fr:FR-01]",
          "[@nfr:NFR-01]",
          "[@fr:FR-02]",
          "[@fr:FR-03]",
          "[@fr:FR-04]",
          "[@fr:FR-05]",
          "[@fr:FR-06]",
          "[@fr:FR-07]",
          "[@fr:FR-08]",
          "[@fr:FR-09]",
          "[@fr:FR-10]",
          "[@fr:FR-11]",
          "[@fr:FR-12]"
        ]
      }
    ],
    "functional_requirements": [
      {
        "anchor": "[@fr:FR-01]",
        "title": "cli",
        "priority": "core",
        "status_or_portal": "Core System Capability",
        "details": [
          "P0_MVP",
          "[@epic:EPIC-01]"
        ]
      },
      {
        "anchor": "[@nfr:NFR-01]",
        "title": "Zero-Hardcode & Zero-Hardlink Purity",
        "priority": "BLOCKER",
        "status_or_portal": "0 violations",
        "details": []
      },
      {
        "anchor": "[@fr:FR-02]",
        "title": "Tiered Offline Polyglot AST, Route & DB Extraction (`~15` Core Languages): Extract files, functions, classes, methods, tiered `Variable` bindings (keeping module/exported/handler/env bindings), HTTP routes/calls, SQL/Prisma tables, Markdown sections, and universal ADRs via single-binary `tree-sitter`.",
        "priority": "P0",
        "status_or_portal": "ACTIVE",
        "details": [
          "pg-extract"
        ]
      },
      {
        "anchor": "[@fr:FR-03]",
        "title": "Two-Pass Resolution & Edge Dedup (`local_name_gen`): Run deterministic `unresolved_refs -> resolved_refs` resolution for `CALLS`, `IMPORTS` (with `local_name_gen` dedup), `HTTP_CALLS`, `READS_TABLE`, `MENTIONS`, `TESTS`, and `SUPERSEDES` with edge `provenance` and `index_coverage` (`parse_partial`/`parse_unusable`/`skipped`).",
        "priority": "P0",
        "status_or_portal": "ACTIVE",
        "details": [
          "pg-extract` + `pg-store"
        ]
      },
      {
        "anchor": "[@fr:FR-04]",
        "title": "Zstd `lsp_surface` Closure-Repair Cache & Data Catalog Pruning: Serialize deterministic exported symbol surfaces (`v:2` + `surface_sha` + explicit empty rows), compress `defs_blob` via Zstd (`4x-6x`), and skip passive JSON/data catalogs (`> 128 KiB`) and derived plugin mounts.",
        "priority": "P0",
        "status_or_portal": "ACTIVE",
        "details": [
          "pg-store"
        ]
      },
      {
        "anchor": "[@fr:FR-05]",
        "title": "Single-Writer WAL -> `DELETE` Seal + Direct `< 15 ms` Immutable Reads: Serialize mutations in one writer using WAL, seal published snapshots cleanly to `DELETE` mode, and serve stateless CLI/read-only queries via direct `SQLITE_OPEN_READONLY | immutable` (`0` temp-daemon cold tax).",
        "priority": "P0",
        "status_or_portal": "ACTIVE",
        "details": [
          "pg-store` + `pg-cli"
        ]
      },
      {
        "anchor": "[@fr:FR-06]",
        "title": "Multi-Worktree `Base + Git-Delta Overlay` & Fixed `compare`: Share 1 sealed `base.db` (`merge-base-<sha12>.db`) across all git worktrees, index only `git diff` + dirty files into `< 2 MiB` `wt-<id>.delta.db` + `tombstones`, use repo-relative `qualified_name`, and execute accurate cross-worktree graph diffs.",
        "priority": "P0",
        "status_or_portal": "ACTIVE",
        "details": [
          "pg-worktree"
        ]
      },
      {
        "anchor": "[@fr:FR-07]",
        "title": "Dual-Layer Federated Cross-Harness Vault (`Layer 1 Files + Layer 2 FTS5`): Persist secret-redacted immutable session capsules & handoff cards in plain Markdown/JSONL under `PG_VAULT_DIR` (default `<git_common_dir>/project-graph-vault/`, SSOT fallback layer) and index them with BM25 + `vault_links` to Axis-2 symbols in `vault-index.sqlite`.",
        "priority": "P0",
        "status_or_portal": "ACTIVE",
        "details": [
          "pg-vault"
        ]
      },
      {
        "anchor": "[@fr:FR-08]",
        "title": "Config-Driven Annotations & External Link/Trace Ingestion: Extract custom tag patterns (e.g., Jira/RFC/host anchors) defined in `.project-graph.yaml` and support idempotent `ingest` for runtime `observed_calls`, SARIF diagnostics, and external link batches keyed by repo-relative `qualified_name`.",
        "priority": "P0",
        "status_or_portal": "ACTIVE",
        "details": [
          "pg-extract` + `pg-store"
        ]
      },
      {
        "anchor": "[@fr:FR-09]",
        "title": "Headless IR & Diagram Export (`JSON IR` / `Mermaid` / `DOT`): Export deterministic byte-identical Canonical Graph JSON IR v1 (including `base_sha`, delta flags, layer hints, `index_coverage`), filtered Mermaid, and Graphviz DOT slices for host visual renderers or agent-native diagrams.",
        "priority": "P0",
        "status_or_portal": "ACTIVE",
        "details": [
          "pg-cli` + `pg-mcp"
        ]
      },
      {
        "anchor": "[@fr:FR-10]",
        "title": "2026 `10`-Tool STDIO MCP Server + `--read-only` PEP + Parent Watchdog: Expose `10` intent-aggregated MCP tools with accurate `readOnlyHint`/`destructiveHint` annotations, IDPI output wrapping, secret redaction, `5,000`-char response caps, `--read-only` write lock, and parent-exit watchdog cleanup.",
        "priority": "P0",
        "status_or_portal": "ACTIVE",
        "details": [
          "pg-mcp"
        ]
      },
      {
        "anchor": "[@fr:FR-11]",
        "title": "External CLI Swarm Projection Helper (`doctor` / `env`): Output isolated read-only env descriptors (`PG_CACHE_DIR`, `PG_BASE_DB`, `PG_DELTA_DB`, `PG_VAULT_DIR`) and pre-sliced 3-Zone context JSON for external headless coding CLIs (`0` redundant indexing).",
        "priority": "P1",
        "status_or_portal": "ACTIVE",
        "details": [
          "pg-cli` + `pg-worktree"
        ]
      },
      {
        "anchor": "[@fr:FR-12]",
        "title": "Lazy `mmap` Semantic Vector Pack (`RotSQ` 4-Bit): Optional external pretrained token embedding pack (`0` bytes in core binary, `0` RAM when disabled) enabling multi-signal semantic similarity discovery (`SEMANTICALLY_RELATED`).",
        "priority": "P1",
        "status_or_portal": "ACTIVE",
        "details": [
          "pg-extract` + `pg-store"
        ]
      }
    ],
    "non_functional_requirements": [
      {
        "anchor": "NFR-01",
        "category": "319.28 MiB",
        "slo_target": "`18–30 MiB` (`-90%`)",
        "verification": "Core `~15` language grammars + zero WebUI (`-29 MiB`) + external lazy vector pack (`-30 MiB`)."
      },
      {
        "anchor": "NFR-02",
        "category": "303 MiB` / `439 MiB",
        "slo_target": "`<= 45 MiB` / `<= 75 MiB`",
        "verification": "Zstd `lsp_surface` BLOB + data-JSON pruning (`-157 MiB` on medium cataloged repos), partial `url_path` index, tiered `Variable`."
      },
      {
        "anchor": "NFR-03",
        "category": "~3.5 GiB` (`8 x 439 MiB`)",
        "slo_target": "`1 Base + 8 x (<2 MiB) <= 91 MiB`",
        "verification": "Shared immutable `base.db` at `git_common_dir` + per-worktree `git diff` delta overlay."
      },
      {
        "anchor": "NFR-04",
        "category": "698–1,955 ms` (temp daemon)",
        "slo_target": "`< 15 ms` (`p95`)",
        "verification": "Direct `SQLITE_OPEN_READONLY | immutable` without daemon spawn."
      },
      {
        "anchor": "NFR-05",
        "category": "18.7–31.4 ms",
        "slo_target": "`< 25 ms` (`p95`)",
        "verification": "In-process prepared SQLite statements over mmap cache."
      },
      {
        "anchor": "NFR-06",
        "category": "1,956–2,463 ms",
        "slo_target": "`< 250 ms` (`p95`)",
        "verification": "surface_sha` closure repair + modified-file-only delta transaction."
      },
      {
        "anchor": "NFR-07",
        "category": "Serialized or daemon-queued",
        "slo_target": "`16/16` lock-free (`0` `SQLITE_BUSY`)",
        "verification": "Immutable sealed `DELETE` base snapshots + read-only delta attach."
      }
    ],
    "user_journeys": [
      {
        "title": "1. Core Multi-Portal Journey Map (`[@journey:*]`)",
        "steps": [
          "1. **Initialize & Discover:** Run `iwish init` and `iwish sync` to index all 8 hubs.",
          "2. **Plan & Verify:** Draft story slice specs, run `simulate-user` and `/party-mode`, and verify with `iwish gate`."
        ],
        "anchors": []
      },
      {
        "title": "2. Failure & Edge-Case Recovery Flows (Mandatory Per Journey)",
        "steps": [
          "- On validation or gate failure, inspect `.iwish/receipts/` and run targeted remediation before retry."
        ],
        "anchors": []
      }
    ],
    "research_evidence": [
      {
        "id": "spoke:competitor-analysis",
        "title": "⚔️ Competitor Analysis & Feature Matrix (`[@spoke:competitor-analysis]`)",
        "file": "specs/research/competitor-analysis.md",
        "summary": "Competitor Landscape, Feature Parity Matrix, UX Benchmarks & Strategic Wedges",
        "key_findings": [
          "> **Floor Mandate:** Analyze at least 3 distinct competitive tiers (`Tier 1 Incumbent Leaders`, `Tier 2 Funded Challengers`, `Tier 3 Scrappy OSS / DIY Substitutes`) alongside their GTM/distribution channels, CAC traps, and structural blind spots.",
          "Static docs decay rapidly without deterministic gate enforcement (`G-INDEX-FRESH`, `G-LINK-INTEGRITY`)."
        ],
        "tables": [
          {
            "section": "1. Competitor Tear-Down Matrix",
            "headers": [
              "Competitor",
              "Core Strength",
              "Key Weakness / Blind Spot",
              "Our Differentiation Wedge"
            ],
            "rows": [
              [
                "Legacy Static Docs",
                "Manual markdown",
                "High drift",
                "Replaced by Dual-Axis Bidirectional SSOT"
              ]
            ]
          },
          {
            "section": "1. Competitor Tear-Down Matrix",
            "headers": [
              "Tier Archetype",
              "Representative Players",
              "Primary Distribution / GTM Channel",
              "Structural / Technical Blind Spot",
              "Our Asymmetric Counter-Wedge"
            ],
            "rows": [
              [
                "Tier 1: Incumbent Leaders",
                "Enterprise Suite Vendors",
                "Top-down enterprise sales & lock-in bundles",
                "Slow release cycles, per-seat tax, rigid legacy schemas",
                "Fast time-to-value, zero-seat-tax or usage-aligned pricing"
              ],
              [
                "Tier 2: Funded Challengers",
                "Point AI SaaS Startups",
                "PLG content marketing & paid search (high CAC)",
                "Prompt-wrapper fragility, high token COGS burn, no deep SSOT",
                "Deterministic verification gates + hybrid local/cloud economics"
              ],
              [
                "Tier 3: Scrappy OSS / DIY",
                "Open-source scripts & local CLI tools",
                "GitHub stars, developer communities, HN/Reddit",
                "High setup friction, zero multi-portal governance or audit trail",
                "1-command onboarding (`iwish init`) with enterprise-grade SSOT"
              ]
            ]
          },
          {
            "section": "1.1. 3-Tier Competitor & Distribution Blind-Spot Matrix (`[@research:COMP-3TIER-GTM]`)",
            "headers": [
              "Tier Archetype",
              "Representative Players",
              "Primary Distribution / GTM Channel",
              "Structural / Technical Blind Spot",
              "Our Asymmetric Counter-Wedge"
            ],
            "rows": [
              [
                "Tier 1: Incumbent Leaders",
                "Enterprise Suite Vendors",
                "Top-down enterprise sales & lock-in bundles",
                "Slow release cycles, per-seat tax, rigid legacy schemas",
                "Fast time-to-value, zero-seat-tax or usage-aligned pricing"
              ],
              [
                "Tier 2: Funded Challengers",
                "Point AI SaaS Startups",
                "PLG content marketing & paid search (high CAC)",
                "Prompt-wrapper fragility, high token COGS burn, no deep SSOT",
                "Deterministic verification gates + hybrid local/cloud economics"
              ],
              [
                "Tier 3: Scrappy OSS / DIY",
                "Open-source scripts & local CLI tools",
                "GitHub stars, developer communities, HN/Reddit",
                "High setup friction, zero multi-portal governance or audit trail",
                "1-command onboarding (`iwish init`) with enterprise-grade SSOT"
              ]
            ]
          }
        ],
        "anchors": [
          "[@spoke:competitor-analysis]",
          "[@research:COMP-3TIER-GTM]"
        ]
      },
      {
        "id": "spoke:domain-research",
        "title": "📚 Domain Research & Regulatory Landscape (`[@spoke:domain-research]`)",
        "file": "specs/research/domain-research.md",
        "summary": "Domain Rules, Regulatory/Compliance Standards, Ubiquitous Language & Edge Cases",
        "key_findings": [
          "Every specification anchor (`[@type:id]`) has a single canonical defining file.",
          "Application-boundary PII scrubbing, secret redaction, license policy compliance, and auditable receipts."
        ],
        "tables": [],
        "anchors": [
          "[@spoke:domain-research]",
          "[@type:id]"
        ]
      },
      {
        "id": "spoke:market-research",
        "title": "📈 Market Research & Sizing (`[@spoke:market-research]`)",
        "file": "specs/research/market-research.md",
        "summary": "Market Sizing (TAM/SAM/SOM), Industry Trends, Customer Segments & Pricing Benchmarks",
        "key_findings": [
          "Target market and ecosystem landscape for `iwish-project-graph`."
        ],
        "tables": [
          {
            "section": "2. Segment Analysis & Willingness to Pay",
            "headers": [
              "Customer Segment",
              "Current Workaround Spend",
              "Bottom-Up COGS Floor (`/user/mo`)",
              "Validated WTP Range",
              "Packaging & Monetization Wedge"
            ],
            "rows": [
              [
                "Core ICP Segment",
                "$150 - $500 / mo` across fragmented tools",
                "$3.20 - $6.50 / mo",
                "$49 - $199 / mo",
                "Predictable outcome-bounded pricing"
              ],
              [
                "High-Volume Enterprise",
                "$2,000+ / mo` custom ops",
                "$18.00 - $45.00 / mo",
                "$799+ / mo",
                "Dedicated isolation + zero-markup BYOK"
              ]
            ]
          },
          {
            "section": "2.1. Reverse Cost-Pricing vs. Market Willingness-to-Pay (`[@research:REVERSE-COST-PRICING]`)",
            "headers": [
              "Customer Segment",
              "Current Workaround Spend",
              "Bottom-Up COGS Floor (`/user/mo`)",
              "Validated WTP Range",
              "Packaging & Monetization Wedge"
            ],
            "rows": [
              [
                "Core ICP Segment",
                "$150 - $500 / mo` across fragmented tools",
                "$3.20 - $6.50 / mo",
                "$49 - $199 / mo",
                "Predictable outcome-bounded pricing"
              ],
              [
                "High-Volume Enterprise",
                "$2,000+ / mo` custom ops",
                "$18.00 - $45.00 / mo",
                "$799+ / mo",
                "Dedicated isolation + zero-markup BYOK"
              ]
            ]
          }
        ],
        "anchors": [
          "[@spoke:market-research]",
          "[@research:REVERSE-COST-PRICING]"
        ]
      },
      {
        "id": "re-and-prior-art-baseline",
        "title": "Clean-Room RE & Architectural Baseline (`[@research:RE-BASELINE-01]`)",
        "file": "specs/research/re-and-prior-art-baseline.md",
        "summary": "",
        "key_findings": [
          "---",
          "Retain deterministic per-file exported surface serialization + `surface_sha` hash (including explicit empty-surface rows so \"no exports\" stays distinct from \"unindexed\").",
          "Store `defs_blob` compressed via **Zstd** (`4x–6x` smaller) and exclude non-code passive JSON data catalogs (`> 128 KiB`), `.gitignore`d outputs, and scratch directories (`prevents > 60% DB bloat` without breaking incremental closure repair).",
          "Keep an explicit non-null discriminator column on `edges` (e.g., `local_name_gen = COALESCE(local_name, '')`) inside the `UNIQUE(source_id, target_id, type, local_name_gen)` constraint so multiple named imports between the same two modules never collide or fail deduplication.",
          "Replace dense full-table `url_path` indexes with partial indexes (`WHERE url_path IS NOT NULL`) and avoid duplicating single-project prefixes across redundant edge indexes.",
          "Key the cache directory/DB identity by `sha256(abs_git_common_dir)[:12]` (falling back to `sha256(canonical_root)[:12]` for non-git paths) to guarantee zero collisions across identically named folders.",
          "Store all `file_path`, `qualified_name`, and `observed_calls` keys strictly **repo-relative** (zero machine/worktree path prefixes). This preserves trace joins across reindexes and fixes cross-worktree `compare_graphs`.",
          "Perform indexing/mutations inside a single serialized writer using `PRAGMA journal_mode = WAL`, then checkpoint and seal published base snapshots back to `PRAGMA journal_mode = DELETE` (`merge-base-<sha12>.db` atomic pointer swap).",
          "Serve stateless CLI read queries (`query`, `trace`, `impact`, `vault_search`) via direct **`SQLITE_OPEN_READONLY | immutable`** (< 15 ms, zero temp-daemon spawn, zero orphaned WAL read-locks).",
          "Retain module-level constants, exported bindings, config/env bindings (`EnvVar`/`CONFIGURES`), and top-level function-valued `const` declarations; skip only local temporary variables scoped inside function bodies unless `--include-locals` is requested.",
          "Keep optional pretrained token embedding tables (for cosine / RotSQ / multi-signal semantic similarity edges) as an external lazy-`mmap` pack rather than baking 30 MiB static arrays into the core binary.",
          "Avoid fragile runtime `.so`/`.dylib` plugin downloads (breaks air-gapped CI & macOS hardened runtime). Keep core polyglot grammars (`~15` primary languages) statically compiled in the default profile (`~18–30 MiB`), with optional full-pack compile feature or in-binary Zstd parse-table decompression.",
          "**Headless Engine Rule:** Emit deterministic `Canonical Graph JSON` (with explicit `schema_version`, `base_sha`, `worktree_delta`, `degraded_inputs`), `Mermaid`, and `Graphviz DOT` only. Visual rendering belongs to the calling environment (host IDE/UI skills or agent-generated views).",
          "**Generic Annotation & Link Ingestion:** Support `.project-graph.yaml` regex/tag rules and an `ingest_links` command so any host system (Jira, RFCs, SARIF security scanners, or SDLC spec anchors) can attach semantic links without polluting core binary schemas.",
          "**Federated Vault Quarantine (`MCP-WRAPPER-GOV-v1` Compatible):** Store session capsules at `PG_VAULT_DIR` (default `<git_common_dir>/project-graph-vault/`) with secret/path redaction before persistence, strict `project_root` path-jail enforcement, and explicit provenance metadata on every returned record so consuming agents can fence foreign-session notes safely."
        ],
        "tables": [
          {
            "section": "1. Comparative Baseline (`DeusData/codebase-memory-mcp` v0.12.1 & `sunerpy/codegraph-rust` v0.57.0)",
            "headers": [
              "Dimension",
              "Adopted Strength from `codegraph-rust` (`v0.57.0`)",
              "Adopted Strength from `codebase-memory-mcp` (`v0.12.1`)",
              "Target Architecture in `iwish-project-graph`"
            ],
            "rows": [
              [
                "Core Stack & Binary",
                "Rust workspace, feature-gated `tree-sitter` crates, `cap-std` sandboxed path jail, byte-identical deterministic JSON export (`BYTE_IDENTICAL`), fast stateless CLI (`76–221 ms`) & warm incremental sync (`112–644 ms`).",
                "Single-file SQLite persistence, offline zero-API-cost extraction (`HTTP_CALLS`, `Route`, `Table`, `EnvVar`, Markdown `Section`, universal `ADR`), `index_coverage` honesty (`parse_partial`, `parse_unusable`, `skipped`), `observed_calls` runtime trace linking.",
                "Rust workspace (`~18–30 MiB` tiered core binary), zero embedded WebUI (`graph-ui` omitted; emits Canonical Graph JSON + Mermaid/DOT)."
              ],
              [
                "Axis Scope Boundary",
                "Pure Axis-2 polyglot AST + call/import resolution + FTS5 symbol search (`4` core low-token MCP tools by default).",
                "Universal Markdown section/code-span resolution + ADR conventions (`adr/` directories, `Status` + `Decision`), separate from any proprietary framework semantics.",
                "Pure Axis-2 + Universal Markdown/ADR + Config-Driven Annotations (`.project-graph.yaml` regex/tag patterns + generic `ingest_links` API). Host frameworks supply presets externally."
              ],
              [
                "Storage & Multi-Worktree",
                "Smaller DB footprint (`122–147 MiB`) via concise schema; `worktreeMismatch` detection.",
                "Strict `$HOME` isolation via cache-dir env override (`CBM_CACHE_DIR`-style), preventing repo working-tree dirtiness.",
                "Base Snapshot + Git-Delta Overlay anchored at `git --git-common-dir` (`~30–65 MiB` Base + `< 2 MiB`/worktree delta; lock-free `SQLITE_OPEN_READONLY`)."
              ],
              [
                "Vault & Cross-Harness",
                "stdio` MCP (`HOME`-isolated when redirected).",
                "Persistent per-project ADR summaries; native multi-harness awareness.",
                "First-class Federated Vault (`vault-index.sqlite` + immutable per-session capsules) cross-linked to repo-relative graph symbols & paths."
              ]
            ]
          }
        ],
        "anchors": [
          "[@research:RE-BASELINE-01]",
          "[@adr:ADR-PG-INVARIANTS]",
          "[@adr:ADR-PG-BASE-DELTA-WORKTREE]",
          "[@adr:ADR-PG-HEADLESS-AXIS2]",
          "[@adr:ADR-PG-FEDERATED-VAULT]"
        ]
      },
      {
        "id": "spoke:technical-research",
        "title": "🔬 Technical Research & Feasibility Spikes (`[@spoke:technical-research]`)",
        "file": "specs/research/technical-research.md",
        "summary": "Architecture Trade-Off Studies, Protocol Benchmarks & Feasibility Spike Findings",
        "key_findings": [
          "Verified `<50ms` deterministic 2-Tier byte-slice inspection and atomic file synchronization.",
          "Promoted to `[@adr:ADR-001]` in [ADR-001-initial-stack.md](../architecture/adr/ADR-001-initial-stack.md)."
        ],
        "tables": [
          {
            "section": "2. Candidate Comparison Matrix",
            "headers": [
              "Option",
              "Latency / Throughput",
              "Operational Complexity",
              "License / Lock-in",
              "Verdict"
            ],
            "rows": [
              [
                "Rust 1.82+, SQLite WAL + FTS5, Tree-sitter, MCP 2026 (STDIO)",
                "Primary implementation stack",
                "Selected (`[@adr:ADR-001]`)"
              ]
            ]
          }
        ],
        "anchors": [
          "[@spoke:technical-research]",
          "[@adr:ADR-001]",
          "[@adr:ADR-001]"
        ]
      }
    ],
    "domain_entities_and_apis": {
      "governance_notes": [],
      "bounded_contexts": [],
      "ubiquitous_language": [],
      "entities": [
        {
          "anchor": "[@entity:CoreRecord]",
          "bounded_context": "core",
          "classification": "INTERNAL",
          "owns": "[@epic:EPIC-01]",
          "mutates": "[@epic:EPIC-01]",
          "rls_policy": "Row-level owner/tenant scope"
        }
      ],
      "apis": [
        {
          "anchor": "[@api:health-check]",
          "method_path": "GET /api/health",
          "auth_scope": "Public",
          "sdk_binding": "api.system.healthCheck()",
          "idempotent": "true",
          "owner": "[@epic:EPIC-01]"
        }
      ],
      "events_and_queues": [
        {
          "topic": "[@event:spec.synced]",
          "producer": "Emitted when `iwish sync` updates index shards",
          "consumer": "sync_engine",
          "delivery": "",
          "dlq_policy": ""
        }
      ]
    },
    "architecture_layers": {
      "summary": "7-Crate Headless Rust Workspace Architecture, Capacity Contracts & 7 MADR ADRs (`Base+Delta`, Dual-Layer Vault, 7 Load-Bearing Invariants)",
      "languages": [
        "Rust 1.82+",
        "SQLite WAL + FTS5",
        "Tree-sitter",
        "MCP 2026 (STDIO)"
      ],
      "package_manager": "cargo",
      "layers": [
        {
          "title": "1. Tech Stack & 7-Crate Workspace Colocation (`iwish.config.yaml`)",
          "bullets": [
            "**Core Stack:** Rust `1.82+`, `tree-sitter` (tiered static grammar crates, offline 0-`dlopen`), `rusqlite` (bundled SQLite `3.46+` with FTS5 + `dbstat`), `zstd`, `ignore` (`.gitignore` walker), `gix` / `git2` or strict argv `git`, `cap-std` path sandbox, `serde`/`serde_json` (`BYTE_IDENTICAL` canonical export).",
            "**Crate Boundaries (`crates/`):**",
            "`crates/pg-core` — Git common-dir resolution, repo ID hashing (`sha256(git_common_dir)[:12]`), `PG_CACHE_DIR` `$HOME` isolation, `.pgignore`/`.gitignore` traversal, secret & home-path redactor, config loader (`.project-graph.yaml`).",
            "`crates/pg-extract` — Tiered polyglot `tree-sitter` extraction, two-pass symbol/call/route/SQL/Markdown/ADR/annotation resolvers, tiered `Variable` filter, `lsp_surface` canonical serializer, optional `mmap` semantic vector scorer (`P1`).",
            "`crates/pg-store` — Single-writer SQLite WAL pipeline, `Zstd` `lsp_surface` BLOB store, `local_name_gen` edge dedup, partial `url_path` indexing, WAL -> `DELETE` snapshot sealing, lock-free `SQLITE_OPEN_READONLY | immutable` reader, FTS5 search.",
            "`crates/pg-worktree` — `Base Snapshot + Git-Delta Overlay` coordinator (`merge-base-<sha12>.db` + `wt-<id>.delta.db` + `tombstones`), UNION query merger, repo-relative cross-worktree `compare`.",
            "`crates/pg-vault` — Dual-Layer Federated Vault (`<git_common_dir>/project-graph-vault/` or `PG_VAULT_DIR` canonical files + `vault-index.sqlite` FTS5 + `vault_links` to graph symbols, secret redaction, IDPI provenance tagging).",
            "`crates/pg-mcp` — 2026 STDIO MCP JSON-RPC 2.0 server (`10` tools with `readOnlyHint`/`destructiveHint`, `--read-only` PEP enforcement, `<= 5,000`-char response caps, parent watchdog).",
            "`crates/pg-cli` — Chromeless CLI binary `project-graph` (`index`, `query`, `callers`, `trace`, `impact`, `compare`, `export`, `vault`, `ingest`, `doctor`, `mcp`)."
          ],
          "notes": [
            "---"
          ]
        },
        {
          "title": "2. Topology & Layer Isolation Diagram",
          "bullets": [],
          "notes": [
            "```text",
            "+------------------------------------------------------------------------------+",
            "+--------------------------------------+---------------------------------------+",
            "v",
            "+------------------------------------------------------------------------------+",
            "+------------------------------------------------------------------------------+",
            "```",
            "---"
          ]
        },
        {
          "title": "3. Capacity, Latency & Footprint Budgets (`Little's Law` & Hardware Targets)",
          "bullets": [],
          "notes": [
            "---"
          ]
        },
        {
          "title": "4. Architectural Decision Records (`[@adr:*]`)",
          "bullets": [
            "`[@adr:ADR-01]` **Headless Data Engine Rule:** Strictly omit embedded web servers and UI bundles. Emit deterministic Canonical Graph JSON IR v1, Mermaid, and DOT so host visual skills or coding agents own presentation.",
            "`[@adr:ADR-02]` **7 Load-Bearing Invariants Lock:** Preserve `lsp_surface` closure-repair (`v:2`, explicit empty rows, Zstd-compressed), `local_name_gen` edge dedup key, `surface_sha` incremental check, partial `url_path` index, single-writer publication with WAL -> `DELETE` sealing, parent-death watchdog, and non-local `Variable` retention (`[@adr:ADR-PG-INVARIANTS]`).",
            "`[@adr:ADR-03]` **Content-Addressed Common-Dir Storage & Repo-Relative QNs:** Isolate DB storage via `sha256(abs_git_common_dir)[:12]` inside `PG_CACHE_DIR` (or `<git_common_dir>/project-graph/`) while keeping all stored `file_path`, `qualified_name`, and `observed_calls` keys strictly repo-relative to fix cross-worktree `compare` and `Base+Delta` merges.",
            "`[@adr:ADR-04]` **Base Snapshot + Git-Delta Overlay:** Never re-index full repositories per git worktree; materialize only changed/dirty files and `tombstones` into `wt-<id>.delta.db` and merge at query time over the read-only sealed `base.db`.",
            "`[@adr:ADR-05]` **Dual-Layer Federated Vault & Host Fallback Contract:** Store canonical session capsules, leases, and handoff queues as secret-redacted plain files (`Markdown` + `JSON`/`JSONL`) under `PG_VAULT_DIR` (default `<git_common_dir>/project-graph-vault/`). Any host orchestrator without `project-graph` installed reads/writes Layer 1 directly via its own lightweight fallback; when `project-graph` is enabled, Layer 2 (`vault-index.sqlite`) provides `< 10 ms` FTS5 search and Axis-2 symbol cross-links (`[@adr:ADR-PG-FEDERATED-VAULT]`).",
            "`[@adr:ADR-06]` **Config-Driven Annotations & Neutral Extensions:** Support user/host tag regexes in `.project-graph.yaml` and external `ingest` payloads (`annotations`, `observed_calls`, `diagnostics`) with zero hardcoded references to external SDLC frameworks.",
            "`[@adr:ADR-07]` **Tiered Offline Single-Binary Grammars (Zero Runtime `dlopen`):** Bundle `~15` core languages (`Python`, `TS/TSX`, `JS`, `Rust`, `Go`, `Java`, `C/C++`, `SQL`, `Prisma`, `Markdown`, `YAML`, `JSON`, `TOML`, `Shell`) statically in the default binary and optionally enable full language packs via Cargo feature flags or Zstd parse-table compression."
          ],
          "notes": []
        }
      ],
      "phases_overview": []
    },
    "colocation": {
      "directories": {
        "frontend_features_dir": "src/features",
        "backend_dir": "crates",
        "prisma_schema_dir": "prisma/schema",
        "client_sdk_dir": "src/api"
      },
      "boundary_rules": [
        {
          "id": "R-COLOC-01",
          "rule": "Feature modules must communicate via public index exports or typed Client SDK contracts."
        },
        {
          "id": "R-COLOC-02",
          "rule": "Database queries must reside within repository/service layers, never inside UI components."
        }
      ]
    },
    "decisions": [
      {
        "id": "ADR-001",
        "anchor": "[@adr:ADR-001]",
        "title": "Initial Architecture & Colocation Baseline",
        "file": "specs/architecture/adr/ADR-001-initial-stack.md",
        "status": "ACTIVE",
        "reversibility": "2-Way Door (Standard)",
        "context": "Establish modular boundaries and SSOT synchronization for `iwish-project-graph`.",
        "considered_options": [
          "1. Monolithic unindexed docs; 2. Sharded `specs/index.yaml` + colocation micro-routers."
        ],
        "pros": [
          "Zero sha256 noise in agent context; deterministic 2-axis SSOT verification."
        ],
        "cons": [],
        "trade_offs": "1. Monolithic unindexed docs; 2. Sharded `specs/index.yaml` + colocation micro-routers.",
        "decision_outcome": "Adopt sharded `specs/index.yaml` + `.iwish/state/sync-lock.json` and feature colocation.",
        "rollback_trigger": "Not explicitly specified in ADR (see tech-stack-phasing.yaml upgrade_trigger thresholds)"
      }
    ],
    "roadmap_milestones": {
      "value_streams": [],
      "epics": [
        {
          "id": "E01",
          "title": "Core Foundation, Store & Zstd lsp_surface Engine",
          "depends_on": [],
          "owns_entities": [
            "RepoIdentity",
            "IndexConfig",
            "GraphNode",
            "GraphEdge",
            "LspSurface",
            "FileHash",
            "IndexCoverage",
            "Annotation",
            "ObservedCall",
            "Diagnostic"
          ],
          "fr_refs": [
            "FR-01",
            "FR-04",
            "FR-05"
          ],
          "wcs": 8,
          "stories_count": 3,
          "status": "completed",
          "stories": [
            {
              "id": "E01-S01",
              "title": "Workspace Bootstrap, pg-core Repo Discovery, Path Jail & Redactor",
              "status": "completed",
              "cs": 4,
              "wcs": 4,
              "risk_tier": null,
              "fr_refs": [
                "FR-01"
              ],
              "role_summary": "",
              "has_p0_debt": false
            },
            {
              "id": "E01-S02",
              "title": "pg-store SQLite DDL, local_name_gen Dedup & WAL -> DELETE Seal",
              "status": "completed",
              "cs": 4,
              "wcs": 4,
              "risk_tier": null,
              "fr_refs": [
                "FR-04",
                "FR-05"
              ],
              "role_summary": "",
              "has_p0_debt": false
            },
            {
              "id": "E01-S03",
              "title": "Zstd lsp_surface v2 Codec & <15ms Immutable Read-Only Reader",
              "status": "completed",
              "cs": 4,
              "wcs": 4,
              "risk_tier": null,
              "fr_refs": [
                "FR-04",
                "FR-05"
              ],
              "role_summary": "",
              "has_p0_debt": false
            }
          ],
          "stories_total": 3,
          "stories_completed": 3,
          "stories_in_progress": 0,
          "stories_draft": 0
        },
        {
          "id": "E02",
          "title": "Polyglot Tiered AST Extractors & Two-Pass Graph Resolver",
          "depends_on": [
            "E01"
          ],
          "owns_entities": [],
          "mutates_entities": [
            "GraphNode",
            "GraphEdge",
            "LspSurface",
            "IndexCoverage",
            "Annotation"
          ],
          "fr_refs": [
            "FR-02",
            "FR-03"
          ],
          "wcs": 7,
          "stories_count": 4,
          "status": "completed",
          "stories": [
            {
              "id": "E02-S01",
              "title": "Core Extractor Registry & index_coverage Fault Tracker",
              "status": "completed",
              "cs": 4,
              "wcs": 4,
              "risk_tier": null,
              "fr_refs": [
                "FR-02"
              ],
              "role_summary": "",
              "has_p0_debt": false
            },
            {
              "id": "E02-S02",
              "title": "Code Def, Tiered Variable, SQL/Prisma Table & Route/EnvVar Extractors",
              "status": "completed",
              "cs": 5,
              "wcs": 5,
              "risk_tier": null,
              "fr_refs": [
                "FR-02"
              ],
              "role_summary": "",
              "has_p0_debt": false
            },
            {
              "id": "E02-S03",
              "title": "Universal Markdown Section/MENTIONS, ADR/SUPERSEDES & Config Annotations",
              "status": "completed",
              "cs": 4,
              "wcs": 4,
              "risk_tier": null,
              "fr_refs": [
                "FR-02",
                "FR-08"
              ],
              "role_summary": "",
              "has_p0_debt": false
            },
            {
              "id": "E02-S04",
              "title": "Two-Pass Cross-File Resolver & Incremental lsp_surface Repair Planner",
              "status": "completed",
              "cs": 5,
              "wcs": 5,
              "risk_tier": null,
              "fr_refs": [
                "FR-03",
                "FR-04"
              ],
              "role_summary": "",
              "has_p0_debt": false
            }
          ],
          "stories_total": 4,
          "stories_completed": 4,
          "stories_in_progress": 0,
          "stories_draft": 0
        },
        {
          "id": "E03",
          "title": "Multi-Worktree Base + Git-Delta Overlay & Diff Engine",
          "depends_on": [
            "E01"
          ],
          "owns_entities": [
            "WorktreeManifest",
            "DeltaTombstone"
          ],
          "fr_refs": [
            "FR-06",
            "FR-11"
          ],
          "wcs": 7,
          "stories_count": 3,
          "status": "completed",
          "stories": [
            {
              "id": "E03-S01",
              "title": "Base Commit Resolution, Sealed Base Manifest & Worktree Delta Materializer",
              "status": "completed",
              "cs": 3,
              "wcs": 3,
              "risk_tier": null,
              "fr_refs": [
                "FR-06"
              ],
              "role_summary": "",
              "has_p0_debt": false
            },
            {
              "id": "E03-S02",
              "title": "Lock-Free Base + Delta + Tombstones UNION Query Engine",
              "status": "completed",
              "cs": 2,
              "wcs": 2,
              "risk_tier": null,
              "fr_refs": [
                "FR-06"
              ],
              "role_summary": "",
              "has_p0_debt": false
            },
            {
              "id": "E03-S03",
              "title": "Repo-Relative Cross-Worktree Compare & External CLI Swarm Env Descriptors",
              "status": "completed",
              "cs": 2,
              "wcs": 2,
              "risk_tier": null,
              "fr_refs": [
                "FR-06",
                "FR-11"
              ],
              "role_summary": "",
              "has_p0_debt": false
            }
          ],
          "stories_total": 3,
          "stories_completed": 3,
          "stories_in_progress": 0,
          "stories_draft": 0
        },
        {
          "id": "E04",
          "title": "Dual-Layer Federated Vault (Files + FTS5 + VaultLinks)",
          "depends_on": [
            "E01"
          ],
          "owns_entities": [
            "VaultDocument",
            "VaultLink"
          ],
          "fr_refs": [
            "FR-07"
          ],
          "wcs": 6,
          "stories_count": 3,
          "status": "completed",
          "stories": [
            {
              "id": "E04-S01",
              "title": "Layer 1 Canonical Session Capsule, Path Lease & Handoff Codec",
              "status": "completed",
              "cs": 3,
              "wcs": 3,
              "risk_tier": null,
              "fr_refs": [
                "FR-07"
              ],
              "role_summary": "",
              "has_p0_debt": false
            },
            {
              "id": "E04-S02",
              "title": "Layer 2 vault-index.sqlite FTS5 Indexer & Layer 1 Fallback",
              "status": "completed",
              "cs": 3,
              "wcs": 3,
              "risk_tier": null,
              "fr_refs": [
                "FR-07"
              ],
              "role_summary": "",
              "has_p0_debt": false
            },
            {
              "id": "E04-S03",
              "title": "Graph-to-Vault Cross-Linker (vault_links) & IDPI Provenance Envelope",
              "status": "completed",
              "cs": 3,
              "wcs": 3,
              "risk_tier": null,
              "fr_refs": [
                "FR-07"
              ],
              "role_summary": "",
              "has_p0_debt": false
            }
          ],
          "stories_total": 3,
          "stories_completed": 3,
          "stories_in_progress": 0,
          "stories_draft": 0
        },
        {
          "id": "E05",
          "title": "2026 Headless STDIO MCP Server, PEP, CLI & IR Export",
          "depends_on": [
            "E02",
            "E03",
            "E04"
          ],
          "owns_entities": [
            "CanonicalGraphIR",
            "McpToolSurface"
          ],
          "fr_refs": [
            "FR-08",
            "FR-09",
            "FR-10"
          ],
          "wcs": 8,
          "stories_count": 3,
          "status": "completed",
          "stories": [
            {
              "id": "E05-S01",
              "title": "pg-cli Chromeless Command Router & Canonical Graph IR / Mermaid / DOT Exporters",
              "status": "completed",
              "cs": 3,
              "wcs": 3,
              "risk_tier": null,
              "fr_refs": [
                "FR-05",
                "FR-08",
                "FR-09",
                "FR-11"
              ],
              "role_summary": "",
              "has_p0_debt": false
            },
            {
              "id": "E05-S02",
              "title": "pg-mcp 10-Tool 2026 STDIO Server, --read-only PEP & Parent-Exit Watchdog",
              "status": "completed",
              "cs": 5,
              "wcs": 5,
              "risk_tier": null,
              "fr_refs": [
                "FR-09",
                "FR-10"
              ],
              "role_summary": "",
              "has_p0_debt": false
            },
            {
              "id": "E05-S03",
              "title": "Idempotent pg_ingest (observed_calls, SARIF, annotations) & Standalone Registry Manifests",
              "status": "completed",
              "cs": 3,
              "wcs": 3,
              "risk_tier": null,
              "fr_refs": [
                "FR-08",
                "FR-10"
              ],
              "role_summary": "",
              "has_p0_debt": false
            }
          ],
          "stories_total": 3,
          "stories_completed": 3,
          "stories_in_progress": 0,
          "stories_draft": 0
        },
        {
          "id": "E06",
          "title": "Optional Lazy Semantic Vectors, Benchmarks & Release",
          "depends_on": [
            "E05"
          ],
          "owns_entities": [],
          "fr_refs": [
            "FR-12"
          ],
          "wcs": 5,
          "stories_count": 2,
          "status": "completed",
          "stories": [
            {
              "id": "E06-S01",
              "title": "P1 Optional Lazy Semantic Vectors (PGVEC1, MinHash, Random Indexing, RotSQ 4-Bit)",
              "status": "completed",
              "cs": 3,
              "wcs": 3,
              "risk_tier": null,
              "fr_refs": [
                "FR-12"
              ],
              "role_summary": "",
              "has_p0_debt": false
            },
            {
              "id": "E06-S02",
              "title": "Dual-Corpus Benchmarks, 16-Agent Stress & Release CI",
              "status": "completed",
              "cs": 3,
              "wcs": 3,
              "risk_tier": null,
              "fr_refs": [
                "FR-12"
              ],
              "role_summary": "",
              "has_p0_debt": false
            }
          ],
          "stories_total": 2,
          "stories_completed": 2,
          "stories_in_progress": 0,
          "stories_draft": 0
        }
      ],
      "dag_rows": [
        {
          "id": "Epic ID",
          "title": "Title & Scope",
          "status": "FR Coverage",
          "source": "Crates Touched"
        },
        {
          "id": "[@epic:E01]",
          "title": "Core Foundation, Store & Zstd `lsp_surface` Engine",
          "status": "FR-01`, `FR-04`, `FR-05",
          "source": "pg-core`, `pg-store"
        },
        {
          "id": "[@epic:E02]",
          "title": "Polyglot Tiered AST Extractors & Two-Pass Graph Resolver",
          "status": "FR-02`, `FR-03",
          "source": "pg-extract"
        },
        {
          "id": "[@epic:E03]",
          "title": "Multi-Worktree `Base + Git-Delta Overlay` & Accurate Diff Engine",
          "status": "FR-06`, `FR-11",
          "source": "pg-worktree"
        },
        {
          "id": "[@epic:E04]",
          "title": "Dual-Layer Federated Vault (`Files + FTS5 + VaultLinks`)",
          "status": "FR-07",
          "source": "pg-vault"
        },
        {
          "id": "[@epic:E05]",
          "title": "2026 Headless STDIO MCP Server, PEP, CLI & IR Export",
          "status": "FR-08`, `FR-09`, `FR-10",
          "source": "pg-mcp`, `pg-cli"
        },
        {
          "id": "[@epic:E06]",
          "title": "Optional Lazy `mmap` Semantic Vectors (`P1`), Dual-Corpus Benchmarks & Release",
          "status": "FR-12",
          "source": "pg-extract`, `pg-cli`, `.github/`, `dist/"
        }
      ],
      "totals": {
        "epics": 6,
        "stories": 18,
        "completed": 18,
        "in_progress": 0,
        "draft": 0
      }
    },
    "degraded_inputs": [
      "specs/architecture/tech-stack-phasing.yaml#phases (empty)",
      "specs/architecture/tech-stack-phasing.yaml#arch_options (not declared; using ADR considered_options)"
    ]
  },
  "floorplan": {
    "schema_version": "2.15.0",
    "project": "iwish-project-graph",
    "layers": [
      "ui",
      "api",
      "service",
      "db"
    ],
    "nodes": [
      {
        "id": "db:corerecord",
        "layer": "db",
        "label": "CoreRecord",
        "table_name": "CoreRecord",
        "columns": [
          "created_at",
          "id",
          "status",
          "updated_at"
        ],
        "source_kind": "spec_only",
        "status": "PLANNED_TO_BE",
        "domain": "db",
        "file": "specs/data/entities-and-ddr.md",
        "line": 1,
        "spec_anchor": "[@entity:CoreRecord]",
        "summary": "Planned To-Be entity `[@entity:CoreRecord]` (4 spec cols, not yet in DB schema)",
        "alerts": [],
        "recent_git_changed": false,
        "in_degree": 0,
        "out_degree": 0,
        "plain_summary": "Planned To-Be entity `[@entity:CoreRecord]` (4 spec cols, not yet in DB schema)"
      }
    ],
    "edges": [],
    "domain_edges": [],
    "tour_steps": [
      {
        "step": 1,
        "title": "Core Data Model: CoreRecord",
        "node_id": "db:corerecord",
        "domain": "db",
        "layer": "db",
        "why": "Key persistence entity. Planned To-Be entity `[@entity:CoreRecord]` (4 spec cols, not yet in DB schema)"
      }
    ],
    "alerts": [],
    "domains": [
      {
        "domain": "db",
        "node_count": 1
      }
    ],
    "stats": {
      "total_nodes": 1,
      "total_edges": 0,
      "layer_counts": {
        "ui": 0,
        "api": 0,
        "service": 0,
        "db": 1
      },
      "status_counts": {
        "AS_IS": 0,
        "PLANNED_TO_BE": 1,
        "DRIFTED": 0
      },
      "alerts_total": 0,
      "alerts_by_layer": {
        "ui": 0,
        "api": 0,
        "service": 0,
        "db": 0
      },
      "recent_git_changed_count": 0,
      "incremental_reused_count": 0
    },
    "what_was_checked": {
      "code_files_scanned": 0,
      "schema_files_scanned": 0,
      "spec_entities_checked": 1,
      "physical_db_tables_checked": 0,
      "api_contracts_checked": 0,
      "backend_routes_checked": 0,
      "service_modules_checked": 0,
      "ui_screens_checked": 0,
      "skipped_reasons": [
        "No `.prisma`, `.sql`, Drizzle, SQLAlchemy, or embedded SQLite DDL tables found.",
        "No `[@api:*]` contracts declared in `specs/DATA_AND_API.md`."
      ]
    }
  },
  "system_atlas": {
    "model": {
      "initial_view": "fp_overview",
      "surface_tabs": [
        {
          "label": "Codebase Floorplan",
          "view_id": "fp_overview"
        }
      ],
      "meta": {
        "page_title": "iwish-project-graph — Living System Atlas",
        "brand": "iwish-project-graph · System Atlas",
        "title": "iwish-project-graph",
        "degraded_inputs": [],
        "project_graph_bridge": {
          "available": false,
          "source": "iwish_native",
          "nodes_count": 0,
          "edges_count": 0
        }
      },
      "containers_meta": {
        "zone_client": {
          "title": "CLIENT EDGE",
          "subtitle": "UI & Portals",
          "tone": "zone_client"
        },
        "zone_a": {
          "title": "CORE SUBSYSTEMS",
          "subtitle": "Services, Workflows & Data",
          "tone": "zone_a"
        },
        "zone_ext": {
          "title": "EXTERNAL STORES",
          "subtitle": "Databases & Outside Tools",
          "tone": "zone_ext"
        },
        "zone_sec": {
          "title": "QUARANTINE",
          "subtitle": "Isolated Legacy",
          "tone": "zone_b"
        }
      },
      "views": {
        "fp_overview": {
          "id": "fp_overview",
          "title": "iwish-project-graph — Floorplan",
          "subtitle": "Grounded 4-Layer Codebase Topology",
          "parent": null,
          "rooms": [
            {
              "id": "fp_db",
              "tier_hint": 0,
              "order_hint": 0,
              "zone": "zone_a"
            }
          ],
          "edges": []
        },
        "fp_db": {
          "id": "fp_db",
          "title": "db",
          "subtitle": "4-Layer slice",
          "parent": "fp_overview",
          "rooms": [
            {
              "id": "fpn_db_corerecord",
              "tier_hint": 2,
              "order_hint": 0,
              "zone": "zone_a"
            }
          ],
          "edges": []
        }
      },
      "nodes_meta": {
        "fp_db": {
          "id": "fp_db",
          "title": "db",
          "plain_title": "db",
          "subtitle": "1 nodes across UI/API/Service/DB",
          "plain_subtitle": "1 code components",
          "kind": "feature",
          "plain_kind": "Domain",
          "diff": "as-is",
          "lifecycle": "ACTIVE",
          "port": "1 nodes",
          "slo": "1 nodes",
          "child_view_id": "fp_db",
          "child_count": 1,
          "child_unit": "items"
        },
        "fpn_db_corerecord": {
          "id": "fpn_db_corerecord",
          "title": "CoreRecord",
          "plain_title": "Planned To-Be entity `[@entity:CoreRecord]` (4 spec cols, not yet in DB schema)",
          "subtitle": "Planned To-Be entity `[@entity:CoreRecord]` (4 spec cols, not yet in DB schema)",
          "plain_subtitle": "Planned To-Be entity `[@entity:CoreRecord]` (4 spec cols, not yet in DB schema)",
          "kind": "db",
          "plain_kind": "Data Store",
          "diff": "to-be",
          "lifecycle": "ACTIVE",
          "port": "db",
          "slo": "DB"
        }
      },
      "screens": [],
      "flows": [],
      "tour": [
        {
          "node": "fp_overview",
          "ov_id": "fp_db",
          "title": "Core Data Model: CoreRecord",
          "note": ""
        }
      ],
      "health": {
        "summary": {
          "high": 0,
          "medium": 0,
          "low": 0
        },
        "issues": []
      },
      "hub_facets": [],
      "decisions": [],
      "legacy_milestones": [],
      "phasing": null
    },
    "layouts": {
      "fp_overview": {
        "engine": "pure-python-corridor",
        "width": 364.0,
        "height": 288.0,
        "containers": [
          {
            "id": "zone_a",
            "x": 40.0,
            "y": 52.0,
            "width": 284.0,
            "height": 196.0,
            "depth": 1,
            "isContainer": true
          }
        ],
        "rooms": [
          {
            "id": "fp_db",
            "x": 56.0,
            "y": 88.0,
            "width": 252.0,
            "height": 144.0,
            "tier": 0,
            "row": 0,
            "zone": "zone_a"
          }
        ],
        "edges": []
      },
      "fp_db": {
        "engine": "pure-python-corridor",
        "width": 364.0,
        "height": 288.0,
        "containers": [],
        "rooms": [
          {
            "id": "fpn_db_corerecord",
            "x": 56.0,
            "y": 88.0,
            "width": 252.0,
            "height": 144.0,
            "tier": 0,
            "row": 0,
            "zone": "zone_a"
          }
        ],
        "edges": []
      }
    },
    "gates": {
      "fp_overview": {
        "engine": "pure-python-corridor",
        "rooms": 1,
        "edges": 0,
        "card_card_overlaps": 0,
        "foreign_corridor_hits": 0,
        "passed": true
      },
      "fp_db": {
        "engine": "pure-python-corridor",
        "rooms": 1,
        "edges": 0,
        "card_card_overlaps": 0,
        "foreign_corridor_hits": 0,
        "passed": true
      }
    }
  },
  "degraded_inputs": [
    "specs/architecture/tech-stack-phasing.yaml#phases (empty)",
    "specs/architecture/tech-stack-phasing.yaml#arch_options (not declared; using ADR considered_options)"
  ],
  "provenance_role": "derived_visual_artifact",
  "source_merkle_sha256": "58fe5267ec07079ae7d1e0d0810c2884e5e5fc15019969f874415d671e467d6d",
  "src_merkle_sha256": "29151fea08a3d9982aa12eb271c5667854a53f9fbccce0fc9be94bee70ebda3f",
  "workbench_status": "NOT_GENERATED"
};
  if (typeof window !== 'undefined') {
    window.__IWISH_SSOT__ = Object.freeze(bundle);
    if (bundle && Array.isArray(bundle.portals)) {
      window.__IWISH_FE_WORKBENCH__ = window.__IWISH_SSOT__;
    }
    try {
      window.dispatchEvent(new CustomEvent('iwish:ssot-ready', { detail: { bundle: window.__IWISH_SSOT__ } }));
    } catch (e) {}
  }
  if (typeof module !== 'undefined' && module.exports) {
    module.exports = bundle;
  }
})();
