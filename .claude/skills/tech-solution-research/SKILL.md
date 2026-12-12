---
name: tech-solution-research
version: "2.9.0"
category: product-discovery
description: "Evaluates software libraries, build-vs-buy options, and technical stacks via source inspection and probes into `tech-solution-research.md` artifacts. Use when selecting stack dependencies. For broad research use deep-research."
do_not_use_when:
  - Sizing market demand, buyer WTP, or regulatory landscape before technical options -> use `market-domain-research`
  - Dissecting one approved repository into full `repo-dna.md` or probing a binary/ASAR/APK/HAR -> use `absorb-repo` or `rea`
provides_contracts:
  - file:specs/research/tech-solution-research.md
  - anchor:[@spoke:tech-solution-research]
outputs:
  - specs/research/tech-solution-research.md
---

# `tech-solution-research` — 5-Stage `Solution-Sources` Funnel & Empirical Stack Selection

## 1. Primary Goal & Standalone-First Parity
Select the safest, highest-leverage technical architecture and build-vs-buy strategy across **`>= 4` candidate options** into `specs/research/tech-solution-research.md` (staging raw `query-log` and `rejection-reasons` in `.iwish/state/scratch/research/tech-solution-*`).
- **Standalone-First Parity:** Works `100%` standalone on any library comparison or architectural spike; when Wave 1/Wave 2 spokes are absent, emit `degraded_inputs: ["missing_wave1_or_wave2_context"]` and anchor against `specs/ARCHITECTURE.md` or user constraints (`[@pattern:HIGH-BAR-EXEMPLARS]`).

## 2. 5-Stage `Solution-Sources` Funnel & Empirical Micro-Probe Rule
Execute **`discover -> enrich -> trust-check -> deep-dive -> recommend`** without shortcuts:
1. **`discover` (`curate-references` / `sdd-cache` + `GoodAIList` Dual-Slice + `OFFICIAL_API_PREFERRED`):** Check `curate-references` (`sdd-cache` + project reference slices via `iwish_reference_slice` or `specs/_index/library.yaml` when present) and `awesome-re` first; emit `OFFICIAL_API_PREFERRED` when an official public API/SDK suffices. For AI/MCP/Coding tooling discovery, ingest user-filtered GoodAIList URLs via `iwish radar shortlist --from-url "<url>"` (or query `artifact_type=product_candidate|model|benchmark|mcp_server` filtered by `.iwish/stack-profile.yaml` language using Dual-Slice Momentum + Breakout Hidden Gems to avoid legacy star bias). Record `query-log` and `rejection-reasons`. **Anti-Lazy Early-Stop Guard:** Never stop external search simply because internal code appears to cover `50–70%` preliminarily.
2. **`enrich` & `trust-check` (`GPL/AGPL` Gate):** Screen release recency, dependency weight, runtime fit, COGS envelope, maintainer bus-factor, CVEs, and SPDX licenses (flagging copyleft `GPL/AGPL` contamination).
3. **`deep-dive` (`3-Layer GitHub Deep-Dive` + Runnable Probe):** Inspect Layer 1 docs -> Layer 2 `packages/<target>` topology -> Layer 3 implementation/test files (**Zero `README`-Only Verdict Rule**: never adopt from `README.md` or star counts alone!). **Empirical Sharpening Rule:** Whenever two libraries or mechanisms can be compared by a ~20-line runnable probe in `.iwish/state/scratch/`, execute the empirical check rather than guessing from blog posts!
4. **`recommend` (6 Verdicts & `Weak-Candidate-Pool Checkpoint`):** Assign `ENHANCE_INTERNAL | ADOPT_OR_ABSORB_REPO | COMPOSE_MULTIPLE | REFERENCE_ONLY | WRAP_OR_ADAPTER | BUILD_CUSTOM` alongside migration, CI/CD, and DR plans; escalate `GPL/AGPL` exceptions, **Weak-Candidate-Pool Checkpoint**, or final architecture trade-offs with benchmark-backed options.

## 3. References
- [solution-sources-funnel-and-verdicts.md](references/solution-sources-funnel-and-verdicts.md)
