# Reference: Throwaway Spike Isolation & Variant Switcher Rubric (`prototype-spike`)

## 1. Strict `DO_NOT_MERGE_SPIKE` Sandbox Rules
- **Allowed Paths:** Write exclusively under `.iwish/state/scratch/proto-<slug>/` (gitignored) or an isolated throwaway branch prefixed `proto/*`.
- **Forbidden Actions:** Never mutate production database schemas, shared `specs/` Hubs, auth/RBAC rules, or `src/**` inside a spike.
- **Attempt Cap (`<= 2` Attempts):** Keep spikes time-boxed and focused. If a spike still cannot answer the question after 2 iterations, escalate to `/deep-research` or `/arena`.

## 2. Exhaust the Design Space (`2–3` Variant Switcher)
- **UI/UX Spikes:** Emit a single self-contained HTML/CSS/JS prototype (or isolated route) with a top switcher bar (`[Variant A] | [Variant B] | [Variant C]`) contrasting genuinely different interaction mental models, not minor color tweaks.
- **Backend/Algorithm Spikes:** Emit a small runnable script contrasting `2–3` approaches on the same synthetic input fixture, printing a compact side-by-side metrics table (latency, memory, failure behavior).

## 3. Clean Graduation vs. Disposal Checklist
- Record the winning choice and rejected reasons in `.iwish/state/scratch/proto-<slug>/README.md`.
- Graduate the validated requirement into `/spec-story` or `/build-story` (TDD-backed production code) and purge stale scratch files with `iwish ops clean-scratch --pattern "proto-*" --older-than-days 0`.
