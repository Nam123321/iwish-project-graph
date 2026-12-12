# Reference: Progressive Diagram & Multi-Source Citation Rubric (`teach`)

## 1. Citation Format & Evidence Integrity
Every non-trivial technical statement MUST carry an explicit verifiable tag:
- **Code / Spec:** `[src: src/iwish/path.py:L10-L42]`, `[adr: @adr:ADR-002]`, `[hub: specs/DATA_AND_API.md]`
- **Git History:** `[commit: <7-char-sha>]`
- **Horizon Radar:** `[radar: <signal_id> — specs/library/radar/DIGEST.md]` (or verified source URL)
- **Knowledge Pack / Library:** `[pack: systems-architecture#section]`, `[lib: specs/library/playbooks/...]`
- **Lessons / Memory:** `[lesson: HEUR-... / L-...]`
- Always separate `[FACT]` (directly verified from one of the 5 sources) from `[INFERENCE]` (pedagogical analogy or synthesis). When a source (e.g., Radar `DIGEST.md` or a specific pack) does not exist yet in the repo, list it under `degraded_inputs` rather than omitting or inventing evidence.

## 2. Progressive Diagram Build-Up Pattern (`pstack/teach`)
1. **Step 1 — Mental Model Skeleton (`3–4` nodes):** Show only the primary actors and main arrow (`A -> B`).
2. **Step 2 — Mechanism Expansion (`5–8` nodes):** Add the real intermediate planes, stores, or queues (`A -> B -> C`).
3. **Step 3 — Guards, Invariants & Failure Paths:** Overlay locks, fallbacks, timeouts, and past lessons (`[lesson: ...]`) explaining why each safeguard exists.

## 3. Optional Companion Decision Hint (Never Mandatory)
- Default: inline Mermaid/ASCII progressive diagrams (`0` disk writes).
- Offer `/arch-diagram` as an optional follow-up whenever the topic involves `>= 6` interacting components, sequence lifelines, or state machines where pan/zoom + animated trace adds genuine clarity.
- Offer `/how` when the learner wants a focused raw code-path trace, or `/why` when they want a standalone git-archaeology/ADR rationale lookup.
- Offer `/viz-spec` only for whole-project capacity/phasing questions, and `/generative_ui` only when `surface_mode == "chat_inline_embed"` on Antigravity.
