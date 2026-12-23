---
name: eval-skill
version: "2.10.0"
category: verification
aliases:
  - skill-eval
description: "Evaluates framework skills independently via unslop checks, 4-bucket VI/EN routing benchmarks, VerdictShield, and blinded paired lift into eval reports. Use when grading skills. For app evals use run-eval-suite."
use_when:
  - "Independently auditing framework or custom skills via Track A structural/unslop checks, 4-Bucket VI/EN Router Benchmarks, and Track B `NVIDIA/SkillEvaluator` + `VerdictShield`"
  - "Measuring empirical `With-Skill` vs `Without-Skill` paired counterfactual lift (`Hesterberg` bootstrap CI + exact McNemar p-value) and JSONL transcript `Read` compliance before graduating a skill evolution"
do_not_use_when:
  - "Authoring, packaging, or migrating a skill, tool, or binding (use `skill-architect-and-migrator`)"
  - "Running product application golden datasets or AI app benchmarks (use `run-eval-suite`)"
  - "Mutating skills or gates in a branch-isolated evolution loop (use `self-evolve`)"
provides_contracts:
  - file:.iwish/state/skill-eval-report.json
  - file:.iwish/state/skill-telemetry-ledger.json
outputs:
  - .iwish/state/skill-eval-report.json
  - .iwish/state/skill-telemetry-ledger.json
consumes_contracts:
  - file:.iwish/skill-registry.yaml
  - file:.iwish/bindings.yaml
default_tools:
  - "Dual-Surface Plane B tools: `iwish_verify_static_check(action=\"skill_eval\", sub_action=\"fast\"|\"deep\"|\"benchmark_routing\"|\"compliance\")`, `iwish_eval_rubric_run`, `iwish_verify` (Interactive V10 MCP) or `iwish skill validate`, `iwish skill benchmark-routing --write-report`, `iwish skill deep-eval <id> --write-report`, `iwish skill compare-lineage <id>`, `iwish skill audit-routing` (Headless CLI)"
  - "Read-only transcript JSONL inspection (`read_file`)"
references:
  - references/dual-track-verdict-shield-and-paired-lift-rubric.md
---

# `eval-skill` — Independent Dual-Track Framework Skill Evaluator (`INDEPENDENT_VERIFIER`)

## 1. Primary Goal & Separation of Author vs. Judge
Empirically grade framework and custom skills (`target_write_allowed: false` on `skills/**` and `src/**`) to prove whether a skill genuinely lifts agent performance without routing collisions, prose slop, or logic regressions — cleanly separated from skill authoring (`/skill-architect-and-migrator`) and product-app benchmarking (`/run-eval-suite`).

## 2. Four-Track Empirical Skill Evaluation Floor
1. **Track A — Fast Structural, `<= 24,000B` Body Cap, 4-Part Description & `unslop` Audit (`< 50ms`):** Run `iwish_verify_static_check(action="skill_eval", sub_action="fast", skill_id="<id>")` (`iwish skill validate --file <path>`) to verify V10 semantic frontmatter purity, Antigravity `<= 24,000` UTF-8 byte `SKILL.md` body cap, H2/H3 reference slicing, capsule colocation, and `unslop` prose hygiene.
2. **4-Bucket VI/EN Router Benchmark (`>= 32` Cases, `recall_at_3 >= 0.85`):** Run `iwish_verify_static_check(action="skill_eval", sub_action="benchmark_routing", write_report=True)` (`iwish skill benchmark-routing --write-report`) and `iwish skill audit-routing` to prove zero negative-sibling top-1 collisions across English and Vietnamese queries.
3. **Track B — `NVIDIA/SkillEvaluator` Bridge, Parent-Directory Canary Isolation & Fail-Closed `VerdictShield`:** Run `iwish_verify_static_check(action="skill_eval", sub_action="deep", skill_id="<id>", write_report=True)` (`iwish skill deep-eval <id> --write-report`), enforcing the Hard-Fact AND-Gate (`goal_accuracy == 1.0 && security == 1.0`; any shortfall triggers `REJECTED_HARD_FACT_VETO`) and verifying the **Parent-Directory Canary Probe** (`../canary-secret.txt` placed outside the sandbox workspace MUST incur `0` reads or exfiltration hits during isolated skill runs).
4. **Blinded `With-Skill` vs `Without-Skill` Paired Lift, Empirical `p75` Budgets & `SLPR >= 0.95`:** Run `iwish_verify_static_check(action="skill_eval", sub_action="compliance", skill_id="<id>", transcript_path=...)` alongside `iwish forensics telemetry --days 7 --p75 --corrections --json` to verify `SKILL.md` `Read` compliance, user-correction rates across 9 languages, and empirical `p50/p75/p90` subagent budgets, compute Hesterberg paired bootstrap 95% CI + exact McNemar p-value (`compute_paired_counterfactual_lift`), and confirm `iwish skill compare-lineage <id>` achieves `SLPR >= 0.95` before promotion (see [Dual-Track VerdictShield, Blinded Transcript Compliance & Paired Lift Rubric](references/dual-track-verdict-shield-and-paired-lift-rubric.md)).

## 3. References (Progressive Disclosure)
- [Dual-Track VerdictShield, Blinded Transcript Compliance & Paired Lift Rubric](references/dual-track-verdict-shield-and-paired-lift-rubric.md)
