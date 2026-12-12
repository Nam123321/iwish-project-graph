# Causal RCA, 5-Layer Taxonomy & Epistemic Transparency Rubric (`causal-rca-and-epistemic-rubric.md`)

## 1. Mandatory User Disclosure Templates
Emit these exact structured sections whenever triggered by `.iwish/state/forensics/evidence-pack.json`:

### Missing or Corrupt Transcript Disclosure (`evidence_mode == "degraded_fallback"`)
> **[GRACEFUL DEGRADATION NOTICE]** Native harness transcript telemetry could not be fully read (`missing_sources: <list>`). This `/trace-rca` report fell back deterministically to: `<fallback_sources_used>`. Any gap not covered by fallback logs is explicitly marked `[HYPOTHESIS]`.

### Hidden Reasoning Disclosure (`reasoning_visibility != "visible"`)
> **[CoT Blind Spot]** `reasoning_visibility = <hidden_or_absent | partial>`. Internal chain-of-thought/thinking blocks are absent from the captured transcript; only external observable events (tool calls, exit codes, hook signals, git/artifact deltas) were audited. All explanations inferred across missing reasoning steps carry `[HYPOTHESIS]`.

## 2. Five-Layer Root-Cause Classification & 5-Rung Escalation Map
Classify every root cause precisely before suggesting edits:

| Layer | Diagnostic Signature in Evidence Pack | Escalate Remediation Along 5-Rung Ladder |
| :--- | :--- | :--- |
| **1. Tool / CLI Bug** | `cli_syntax_errs`, non-zero exits on valid args, broken compiler/script output proved via `interrogate` (`M4`) | Fix deterministic Plane B tool/schema/compiler (`src/iwish/**`) + regression test (`Rung 3–4`) |
| **2. Hook / Sentinel False-Positive** | `hook_denies > 0` on benign read-only commands or valid checks (`why` verifies guard intent first) | Narrow `fast_hook.py` regex / sentinel rule AST guard (`Rung 2–3`) |
| **3. Missing Deterministic Gate** | Agent skipped verification, left dead UI, or drifted from `reads_hubs` / schema without gate catch | Add deterministic `GateRunner` check or flow gate (`Rung 2–3`), NOT prose warning |
| **4. Skill / Flow Ambiguity** | Agent ran contradictory skills, missed sibling routing, or hit vague step ordering (`why` + transcript) | Tighten `SKILL.md` negative routing, contracts, or FlowSpec wave ordering (`Rung 4–5`) |
| **5. Context / Model Drift** | Late-turn truncation, lost-in-the-middle omission after >3 tool retries (`subagent_failures`, large traces) | Split into Wave-Stepped `iwish brief --wave next` shards or isolate subagent scope (`Rung 1 / 5`) |

## 3. Epistemic Evidence Rules (`[FACT]` vs `[HYPOTHESIS]`)
- **`[FACT]`:** Supported by exact `file:line`, transcript event index/snippet, `hook-signals.jsonl` timestamp, `sentinel-stream.jsonl` HMAC event, `git diff`, receipt JSON, or failing `M4` repro exit code.
- **`[HYPOTHESIS]`:** Any causal link inferred where reasoning tokens are hidden (`reasoning_visibility != "visible"`), transcripts are degraded (`degraded_fallback`), or reproduction has not yet been executed (`interrogate` skipped or inconclusive). Never upgrade a `[HYPOTHESIS]` to `[FACT]` without empirical verification.

## 4. `latest-rca-report.json` Output Contract
Record structured JSON containing:
- `schema_version`: `"2.10"`
- `evidence_mode`, `reasoning_visibility`, `user_disclosure_banners`
- `goal_vs_artifact_delta` (list of missing/drifted items)
- `causal_chains` (each with `epistemic_tag: "FACT" | "HYPOTHESIS"`, `five_whys`, `root_cause_layer`, `recommended_rung`, `evidence_refs`)
- `recommended_actions` (scoped to Rung 1–5; consumed optionally by `/self-evolve`)
