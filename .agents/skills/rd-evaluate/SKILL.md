---
name: rd-evaluate
version: "2.10.0"
category: discovery
aliases:
  - rd
  - ra-evaluate
  - rd-evaluate-express
description: "Runs 6-round sandbox R&D evaluation on external repos, libraries, models, or MCPs into benchmark verdict reports. Use when vetting build-vs-buy candidates. For full code absorption use absorb-repo; for binaries use rea."
use_when:
  - "Evaluating external open-source repos, libraries, AI models, or MCP servers through isolated sandbox benchmarks and 5-lens build-vs-buy verdicts"
  - "Triaging a GoodAIList filtered shortlist URL or candidate repo list against project stack, license policy, and live runtime constraints"
do_not_use_when:
  - "Extracting full architectural DNA from an already-approved repository into `repo-dna.md` (use `absorb-repo`)"
  - "Inspecting a standalone compiled binary, APK, ASAR, WASM, or HAR/PCAP with no source repository (use `rea`)"
provides_contracts:
  - file:specs/library/rd-benchmarks/<slug>.md
  - anchor:[@lib:rd-<slug>]
outputs:
  - specs/library/rd-benchmarks/<slug>.md
consumes_contracts:
  - file:specs/index.yaml
default_tools:
  - "Dual-Surface Plane B tools: `iwish_discover`, `iwish_context_index(action=\"radar_shortlist\"|\"index\")`, `iwish_memory_admit(action=\"radar_register\")` (V10 MCP) or `iwish radar shortlist`, `iwish radar register-upstream`, `iwish discover` (Headless CLI)"
  - "Read-only codebase inspection (`rg`, `read_file`), isolated scratch sandbox (`.iwish/state/scratch/rd-<slug>/`), and web search"
references:
  - references/6-round-rd-sandbox-and-5lens-rubric.md
---

# `rd-evaluate` — 6-Round Sandbox R&D Evaluator & Build-vs-Buy Verdict Engine

## 1. Primary Goal & Standalone-First Parity
Deliver an evidence-backed, reproducible R&D verdict (`ADOPT_INTERNAL | PACKAGE_AS_PLUGIN | ABSORB_PATTERNS | WATCH_HORIZON | REJECT`) in `specs/library/rd-benchmarks/<slug>.md` (`[@lib:rd-<slug>]`) without contaminating the main workspace or trusting README claims blindly.
- **Standalone-First Parity:** Works `100%` standalone from a GitHub URL, package name, GoodAIList shortlist URL (`iwish radar shortlist --from-url "<url>"`), or local archive; when `specs/ARCHITECTURE.md` is missing, record `degraded_inputs: ["missing_architecture_baseline"]` and ground trade-offs against `.iwish/stack-profile.yaml` and user constraints.

## 2. 6-Round Safe Evaluation Pipeline (`Round 0 -> Round 5`)
Execute all 6 rounds in order (or `--express` fast-lane strictly when `CS <= 2` and zero binary/license risk):
1. **Round 0 — Prior-Art & GoodAIList Shortlist Intake:** Check `specs/_index/library.yaml`, `specs/library/radar/DIGEST.md`, and `awesome-re` first so prior evaluations are reused. When evaluating a GoodAIList URL or shortlist, run `iwish radar shortlist --from-url "<url>"` (or `iwish_context_index(action="radar_shortlist")`) and apply Dual-Slice filtering (`Momentum Leaders` `star_7d` + `Breakout Hidden Gems` `is_new` or `20..3000` stars with `star_7d_pct >= 15%`) while screening `archived == false` and flagging `SINGLE_MAINTAINER_RISK` (`contributors == 1`).
2. **Round 1 — L1..L4 Quarantine & Hybrid `/rea` Container Probe:** Stage clones strictly under `.iwish/state/scratch/rd-<slug>/` (`--ignore-scripts`, zero symlink escapes, L2 instruction-vs-data firewall, L4 `$HOME` exfiltration check). For compiled sub-artifacts (`.asar`, `.apk`, `.wasm`, native binaries), invoke `/rea` inside an isolated `--network=none` container boundary.
3. **Round 2 — 5-Field Community Truth & Layer-3 Source Read:** Verify (1) SPDX license compatibility against `specs/ops/dependency-and-license-policy.yaml`, (2) release cadence & bus factor, (3) open CVE/GHSA advisories, (4) dependency footprint, and (5) real Layer-3 implementation/test files (**Zero README-Only Verdict**).
4. **Round 3 — Isolated Sandbox Benchmark (`/benchmark-check`):** Run a bounded, repeatable micro-benchmark or behavioral probe inside `.iwish/state/scratch/rd-<slug>/` measuring latency, memory, failure modes, and integration friction against the current codebase.
5. **Round 4 — 5-Lens Evaluation, `/unknowns` & Conditional `/party-mode`:** Score across Functional Fit, Security/License, Maintainability/Bus-Factor, Performance/Cost, and Lock-In/Exit Cost; run `/unknowns` (`P1..P8` blindspot audit) and convene `/party-mode` whenever `CS >= 5` or architecture/security boundaries shift.
6. **Round 5 — Verdict Artifact, Opt-In `/radar` Watch & Optional Companions:**
   - Write `specs/library/rd-benchmarks/<slug>.md` with `[@lib:rd-<slug>]`, reproducible benchmark commands, and one explicit verdict: `ADOPT_INTERNAL | PACKAGE_AS_PLUGIN | ABSORB_PATTERNS | WATCH_HORIZON | REJECT`.
   - **Strict Opt-In `/radar` Registration Rule:** Register an upstream watchlock via `iwish radar register-upstream` **ONLY** for `WATCH_HORIZON` candidates or vendored/non-lockfile assets (do NOT spam `/radar` with standard lockfile packages already covered by OSV/GHSA or `REJECT` candidates).
   - **Optional Suggested Companions (Hint Only):** Offer `/absorb-repo` when verdict is `ABSORB_PATTERNS`, `/mcp-architect` when `PACKAGE_AS_PLUGIN`, or `/teach` + `/system-atlas` when the user wants a cited walkthrough or visual comparison diagram.

## 3. References (Progressive Disclosure)
- [6-Round R&D Sandbox, GoodAIList Anti-Hype & 5-Lens Verdict Rubric](references/6-round-rd-sandbox-and-5lens-rubric.md)
