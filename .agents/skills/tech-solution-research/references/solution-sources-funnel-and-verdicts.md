# Reference: 5-Stage `Solution-Sources` Funnel, 3-Layer GitHub Deep-Dive & 6 Verdicts

## 1. The 5-Stage `Solution-Sources` Evaluation Pipeline

| Stage | Objective | Required Evidence & Checks | Integration Hook |
| :--- | :--- | :--- | :--- |
| **1. `discover`** | Broad internal + external candidate discovery | Consult `curate-references` (`sdd-cache` + `iwish_reference_slice` / project `specs/_index/library.yaml` when present), run external queries, log `query-log` & `rejection-reasons` | Emit `OFFICIAL_API_PREFERRED` when an official API/SDK/OSS candidate suffices so downstream RE skips binary probing; invoke `awesome-re` first for closed protocols |
| **2. `enrich`** | Operational & runtime fit screening | Release recency (`last push`), breaking version churn, dependency graph weight, language/runtime match | Cross-check against `specs/ARCHITECTURE.md` phasing thresholds |
| **3. `trust-check`** | Security, license & bus-factor gate | SPDX license compatibility (`MIT/Apache/BSD` vs `GPL/AGPL` copyleft risk), OpenSSF Scorecard/CVEs, maintainer activity | Flag unmaintained (`> 18 mo` stale) or escalate `GPL/AGPL` copyleft exceptions via `Unified Inline Ask` |
| **4. `deep-dive`** | Source-verified engineering audit | **3-Layer GitHub Deep-Dive** inspecting real source files, error handling, tests, and monorepo sub-packages | Invoke `absorb-repo` for AST dissection (`rea` only for authorized binaries/HAR/WASM when `OFFICIAL_API_PREFERRED` is false) |
| **5. `recommend`** | Honest build-vs-buy verdict | Compare `>= 4` options; assign one of **6 Canonical Verdicts**; document migration (gradual vs. big-bang), CI/CD, observability/DR, and skill readiness | Confirm verdict or escalate **Weak-Candidate-Pool Checkpoint** via `Unified Inline Ask`; hand off `ADOPT_OR_ABSORB_REPO` to `absorb-repo` |

---

## 2. 3-Layer GitHub Deep-Dive & The 3 Anti-Patterns

### 3-Layer GitHub Deep-Dive Protocol
1. **Layer 1 (`Context & Intent`):** Read `README.md`, `ARCHITECTURE.md`, `CHANGELOG.md`, and `docs/` to understand claimed capabilities and recent breaking changes.
2. **Layer 2 (`Directory & Sub-Package Scoping`):** Inspect repository topology (`package.json`, `pyproject.toml`, `Cargo.toml`, `src/`, `.github/workflows/`, `tests/`). For monorepos, isolate the exact `packages/<target>` sub-directory rather than scanning unrelated packages.
3. **Layer 3 (`Raw Source Extract`):** Read core implementation modules, schema definitions, concurrency/retry logic, and test suites directly. **Skip compiled `dist/`, `build/`, `.min.js`, and lockfiles.**

### 3 Anti-Patterns (Strictly Forbidden)
1. **Anti-Pattern 1 — `README`-Only / Star-Count Halo Bias:** Issuing `ADOPT_OR_ABSORB_REPO`, `COMPOSE_MULTIPLE`, or `WRAP_OR_ADAPTER` from `README.md`, marketing benchmarks, or GitHub star counts without auditing Layer 3 source code (**Zero `README`-Only Verdict Rule**).
2. **Anti-Pattern 2 — Lazy Early-Stop (`50–70%` Internal Illusion):** Aborting external solution/OSS search prematurely just because existing internal code appears to cover `50–70%` preliminarily (**Anti-Lazy Early-Stop Guard**).
3. **Anti-Pattern 3 — Blind Monorepo / Bundle Scan or Forced Weak Pick:** Reading minified `dist/`/`.min.js` bundles or force-picking a dead/vulnerable repo instead of triggering the **Weak-Candidate-Pool Checkpoint**.

---

## 3. The 6 Canonical Build-vs-Buy Verdicts & Weak-Pool Checkpoint

| Verdict | Meaning & When to Use | Downstream Action |
| :--- | :--- | :--- |
| **`ENHANCE_INTERNAL`** | Existing codebase already provides strong, well-tested foundation; extending internal module beats external dependency risk | Extend existing `src/` module (`specs/ARCHITECTURE.md`) |
| **`ADOPT_OR_ABSORB_REPO`** | External OSS candidate passes Trust-Check & Layer-3 audit with clean SPDX license and strong maintenance | Install package or absorb patterns via `absorb-repo` |
| **`COMPOSE_MULTIPLE`** | No single library covers the requirement, but 2–3 clean primitives compose cleanly with thin glue | Define adapter boundary & contract tests |
| **`REFERENCE_ONLY`** | Candidate exhibits valuable architectural design, protocol insight, or test suite, but its runtime, license, or maintenance fails adoption | Borrow architectural pattern/design only—zero runtime dependency or code copy |
| **`WRAP_OR_ADAPTER`** | External SDK/service/protocol is necessary despite quirks or lock-in; isolate behind a strict anti-corruption adapter | Define adapter seam & fallback contract |
| **`BUILD_CUSTOM`** | Weak candidate pool or core differentiating moat (`Biz-Stack`) requires bespoke implementation | Trigger Weak-Candidate-Pool Checkpoint if triggered by poor OSS options; design custom ADR |

- **Weak-Candidate-Pool Checkpoint:** Whenever candidates fail maintenance, security, license, or architectural fit thresholds, **STOP and report honestly** to the user with rejection reasons and `REFERENCE_ONLY` / `BUILD_CUSTOM` trade-offs rather than recommending a weak repository.

---

## 4. `Unified Inline Ask` Checkpoints
Present interactive clarifications via `InlineDecisionPresenter.present_epistemic_ask` (`(Recommended)` first, `"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt"` / `"Pause so I can read the detailed file first"` pointing to `specs/research/tech-solution-research.md`, and native free-text `Manual Input`):
1. **`OFFICIAL_API_PREFERRED` Signal (Stage 1):** When `curate-references` (`sdd-cache`) or official vendor docs confirm a supported public API/SDK/OSS path, confirm emitting `OFFICIAL_API_PREFERRED` so peer/downstream RE (`rea`) skips redundant binary probing.
2. **Copyleft `GPL/AGPL` License Exception (Stage 3):** Whenever a top candidate is `GPL/AGPL`-licensed, escalate the legal contamination trade-off (`REFERENCE_ONLY` design borrowing vs. isolated service vs. explicit license exception).
3. **Weak-Candidate-Pool Checkpoint & 6 Canonical Verdicts Confirmation (Stage 5):** Escalate weak pools honestly before locking `BUILD_CUSTOM` / `REFERENCE_ONLY`, and confirm the final verdict across `ENHANCE_INTERNAL | ADOPT_OR_ABSORB_REPO | COMPOSE_MULTIPLE | REFERENCE_ONLY | WRAP_OR_ADAPTER | BUILD_CUSTOM`.
