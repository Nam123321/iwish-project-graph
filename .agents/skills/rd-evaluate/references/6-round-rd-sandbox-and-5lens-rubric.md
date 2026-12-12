# Reference: 6-Round R&D Sandbox, GoodAIList Anti-Hype & 5-Lens Verdict Rubric (`rd-evaluate`)

## 1. Express Mode vs Full 6-Round Eligibility
| Mode | Trigger Condition | Required Rounds | Minimum Evidence Floor |
| :--- | :--- | :--- | :--- |
| **`--express`** (`rd-evaluate-express`) | `CS <= 2`, pure source library, permissive SPDX (`MIT`/`Apache-2.0`/`BSD`), zero binary/postinstall risk | Rounds `0, 1, 2, 5` + lightweight 20-line probe | `>= 1` Layer-3 source file read + SPDX check + runnable smoke probe |
| **Full 6-Round** (default) | `CS >= 3`, AI/MCP runtime, native/binary sub-artifact, copyleft risk, or shortlisted multi-candidate showdown | Rounds `0 -> 5` + `/unknowns` (`+ /party-mode` when `CS >= 5`) | `>= 2` candidates compared, isolated benchmark metrics, 5-lens scorecard, `P1..P8` unknowns |

## 2. GoodAIList Anti-Hype 3-Gate Screen (Velocity != Production Quality)
Before promoting any candidate discovered via `https://goodailist.com/repos` or `iwish radar shortlist --from-url "<url>"` to `ADOPT_INTERNAL` or `PACKAGE_AS_PLUGIN`:
1. **Health & Bus-Factor Gate:** Reject `archived == true`; flag `SINGLE_MAINTAINER_RISK` when `contributors == 1`; verify recent non-bot commits within 90 days.
2. **SPDX & Quarantine Gate (`L1..L4`):** Check `LICENSE` file directly in repo (never trust API metadata alone); flag `GPL`/`AGPL`/missing license; quarantine all clones under `.iwish/state/scratch/rd-<slug>/` with `--ignore-scripts` and zero symlink escapes.
3. **Layer-3 Source Verification:** Inspect core entrypoints and tests (`>= 2` source files) to confirm the repo is not a thin wrapper, prompt-only hype repo, or star-botted shell.

## 3. Five-Lens Scorecard & Verdict Routing
Score each candidate (`1..5`) across 5 lenses with explicit `file:line` or benchmark citations:
1. **Functional & Contract Fit** vs current `specs/ARCHITECTURE.md` / `specs/PRODUCT.md`.
2. **Security, Supply-Chain & License Posture** (CVEs, OAuth/IDPI hygiene, SPDX).
3. **Maintainability & Community Truth** (bus factor, issue triage velocity, test suite health).
4. **Runtime Performance & FinOps Envelope** (cold start, p95 latency, RAM, token/API cost).
5. **Reversibility & Exit Cost** (adapter seam isolation vs deep vendor lock-in).

| Verdict | When Assigned | Required Next Action & `/radar` Opt-In Rule |
| :--- | :--- | :--- |
| **`ADOPT_INTERNAL`** | High fit, clean SPDX, passes benchmark | Hand off to `/tech-solution-research` or `/fast-patch` / `/build-story`; skip `/radar` if tracked in lockfile (`package.json`/`pyproject.toml`), opt-in `iwish radar register-upstream` ONLY if vendored/non-lockfile. |
| **`PACKAGE_AS_PLUGIN`** | High value as isolated MCP/plugin boundary | Hand off to `/mcp-architect` for dual packaging & PEP security audit; opt-in `iwish radar register-upstream` if external upstream plugin. |
| **`ABSORB_PATTERNS`** | Core patterns shine but runtime/deps bloated | Hand off to `/absorb-repo` to extract clean-room `repo-dna.md`; opt-in `iwish radar register-upstream` for absorbed DNA watchlock. |
| **`WATCH_HORIZON`** | Promising breakout gem (`is_new`/high `star_7d_pct`) but immature API/bus-factor | **Register Opt-In `/radar` watchlock** (`iwish radar register-upstream --asset-id <slug> --kind absorbed_repo --upstream-uri <url> --cadence monthly`) to re-evaluate on next major release. |
| **`REJECT`** | License violation, security risk, hype-only, or inferior to existing code | Record rejection rationale in `specs/library/rd-benchmarks/<slug>.md`; **DO NOT** register in `/radar`. |
