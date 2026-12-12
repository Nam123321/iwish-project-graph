# Minimum Floor, Never Maximum Ceiling Rubric (`minimum-floor-anti-ceiling-rubric.md`)

## 1. Constitutional Core Principle (`V10` / `v2.10`)
Every I-Wish 2.0 Skill, Reference, Template, Schema, and Prompt MUST specify a **Minimum Structural Floor (`>= N`)**, NEVER a **Restrictive Maximum Ceiling (`strictly N`, `maximum N`, `<= N lines`, `chỉ được phép N`)**.

Skills exist to guarantee completeness, anti-bias discipline, and baseline domain rigor—never to truncate reasoning, suppress counter-evidence, or artificially cap output depth.

---

## 2. Anti-Ceiling Traps & Minimum-Floor Rewrites

| Trap ID | Trap Name | Anti-Pattern Example | Minimum-Floor Rewrite Pattern |
| :--- | :--- | :--- | :--- |
| `TRAP-LEX-1` | **Exact Count / Line Cap** | "Exactly 3 options", "Maximum of 5 files", "SKILL.md <= 140 lines" | "At least `>= 3` options (expand if domain complexity warrants)" + Progressive Disclosure into `references/` |
| `TRAP-LEX-2` | **Rigid Closed Enumeration** | "Strictly limited to the following: [A, B, C]" | "Cover at minimum `[A, B, C]` and extend when target domain signals demand it" |
| `TRAP-LEX-3` | **Prohibition on Reasoning** | "Do not infer or assume", "Strictly follow template only" | "Satisfy baseline template structure while applying evidence-grounded synthesis (`[AGENT_INFERRED]` tagged clearly)" |
| `TRAP-STRUCT-1` | **Closed Object Schema** | `additionalProperties: false` on dynamic discovery/audit payloads | `additionalProperties: true` or dedicated extensible slots |

*(Note: Hard technical/security bounds such as Tier-0 mount metadata `<= 3,600` chars, `description` `<= 250` chars, SLA latency `ms`, memory bytes, and loop breaker bounds in Plane B are operational safety limits, not domain quality ceilings.)*

---

## 3. Structural Clarity Rules (`No Line Cap` Discipline & H2/H3 Reference Slicing)
1. **Keep `SKILL.md` Scannable via Progressive Disclosure:** Place primary goal, default V10 tools, sequential domain floor steps, and exit criteria in `SKILL.md`; offload exhaustive rubrics, matrices, examples, and optional tool instructions to linked `references/*.md` files structured with clean **H2/H3 section headings** so `UnifiedJITIndex` (`iwish_reference_slice`) retrieves exact UTF-8 byte ranges on demand.
2. **Every Reference File Must Be Linked (`G-SKILL-REFERENCE-LINKED`):** Any file inside `skills/<id>/references/*.md` MUST appear explicitly in `SKILL.md`. Broken links or orphan reference files fail deterministic gates.
3. **Default Tools vs. Reference Tools Separation:** Keep core required tools directly inside `SKILL.md` so the agent does not guess; isolate optional/conditional MCPs or heavy fallback scripts in `references/` so they do not bias routine execution.
4. **Sequential Numbering Integrity (`G-SEQ-NUMBERING`):** Headings and numbered execution steps inside `SKILL.md` and `references/` must increment continuously (`1, 2, 3...`) with zero duplicate or skipped numbers.
5. **Domain Skill vs. Plane A / Plane B Boundary:** Domain Minimum Floors, intrinsic scratch staging, output contracts, and soft domain guardrails live in Pure Domain Skills (`skills/*/SKILL.md` + `references/`); Plane A routing/orchestration and Plane B runtime evaluation gates, FlowSpecs, Sparse Defaults, and out-of-band Sentinel policies live in `.iwish/flows/*.yaml`, `.iwish/bindings.yaml`, `.iwish/runtime-governance.yaml`, and `src/iwish/`.
