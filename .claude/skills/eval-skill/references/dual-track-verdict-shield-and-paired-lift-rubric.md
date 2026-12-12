# Reference: Dual-Track `VerdictShield`, Blinded Transcript Compliance & Paired Lift (`eval-skill`)

## 1. Strict Role Separation (`Author != Judge`)
- **`eval-skill`** runs strictly as `INDEPENDENT_VERIFIER` (`target_write_allowed: false`, `allow_weaker_fallback: false`, `min_effort: high`).
- It NEVER edits `skills/**` or `src/**` directly; it writes evaluation evidence to `.iwish/state/skill-eval-report.json` and `.iwish/state/skill-telemetry-ledger.json` and returns a pass/veto verdict to `/self-evolve` or the user.

## 2. Dual-Track `SkillEvaluatorBridge` Thresholds
| Track / Check | Engine Method | Hard Acceptance Floor |
| :--- | :--- | :--- |
| **Track A Structural + Unslop** | `SkillEvaluatorBridge.evaluate_skill_fast()` | `valid == True`, `unslop.clean == True`, `0` operational frontmatter leaks |
| **4-Bucket VI/EN Router** | `SkillEvaluatorBridge.run_bilingual_router_benchmark()` | `recall_at_3 >= 0.85`, `0` `must_not_top1` violations |
| **Track B `VerdictShield`** | `SkillEvaluatorBridge.evaluate_skill_deep()` + `apply_verdict_shield()` | `goal_accuracy == 1.0`, `security == 1.0`, `weighted_score >= 0.80` (fail-closed `REJECTED_HARD_FACT_VETO`) |
| **Transcript `Read` Compliance** | `SkillEvaluatorBridge.score_transcript_skill_compliance()` | Actual `SKILL.md` read detected in JSONL; flags `NEEDS_EVOLUTION_REVIEW` if win/read rate `< 0.5` over `>= 3` runs |
| **Paired Counterfactual Lift** | `compute_paired_counterfactual_lift()` | Non-regressed Hesterberg paired bootstrap 95% CI & exact McNemar p-value |
| **Lineage Preservation (`SLPR`)** | `iwish skill compare-lineage <id>` | `SLPR >= 0.95` before any `UPDATE_SKILL` or `CREATE_SKILL` graduation |

## 3. Blinded Workspace Protocol (`pstack/playbooks/eval.md`)
When running `With-Skill` vs `Without-Skill` A/B trials:
- Evaluate both arms in isolated blinded directories with identical task prompts (`0` observer hints).
- Score compliance from objective JSONL transcript `Read` tool calls and final artifact tests — never from self-reported agent summaries.

## 5. Upstream Delta Notes (`NVIDIA/SkillEvaluator` `5333d8bd24c8`, `2026-11-30`)
- **Tier-3 Prepared Runtime Package & Hook-Run Recording (`#924`/`#925`):** Stage immutable skill runtime packages prior to trial execution and record lifecycle hook invocations deterministically inside evaluation artifacts so harness side effects remain auditable.
- **Tier-2 Registry Overlap Pilot (`#876`):** Pair `iwish skill audit-routing` confusion scores against full registry overlap checks whenever adding new skills or aliases so semantic trigger boundaries stay non-overlapping across `75+` skills.
