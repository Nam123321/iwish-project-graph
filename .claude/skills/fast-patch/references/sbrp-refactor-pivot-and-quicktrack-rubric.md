# `/fast-patch` Domain Rubric: `CS <= 2` Quick-Track & Escalation Bridges (`fix-bug`, `refactor-code`, `pivot`)

> **Purpose:** Detailed analytical rubrics, decision matrices, and anti-pattern invariants for bounded `CS <= 2` quick-dev execution (`/fast-patch`, aliases: `quick-dev`, `quick-spec`, `prototype`, `spike`) and its explicit escalation contracts to dedicated sibling skills (`/fix-bug` for root-cause defects, `/refactor-code` for 3-tier story refactors/cleanup, and `/epic-sync` / `/sync-prd-roadmap` for Severity 2–4 pivots).

---

## 1. Mode A (`/fix-bug`) — SBRP, Causal Chain Gate & 3-Hop Sibling Pattern-Class Sweep

### 1.1. FMEA Risk Priority Number (`RPN = S * O * D`) & SBRP Tier Matrix

Score every reported defect before touching production code:
- **Severity (`S`, 1..10):** Security/tenant leak or data loss = `9..10`; core workflow breakage = `6..8`; localized UI/edge glitch = `1..5`.
- **Occurrence (`O`, 1..10):** Always reproducible / hot path = `8..10`; intermittent / conditional = `4..7`; rare corner case = `1..3`.
- **Detection (`D`, 1..10):** Silent corruption / zero test coverage = `8..10`; caught in staging/logs = `4..7`; caught immediately by unit assertion = `1..3`.

| SBRP Tier | `RPN` Threshold | Required Investigation & Verification Depth (`>=` Minimum Floor) |
| :--- | :---: | :--- |
| **`Lite`** | `RPN < 15` | Minimal causal trace (`A -> B -> Bug`), `>= 1` `RED -> GREEN` regression test, `iwish verify static --changed`. |
| **`Standard`** | `15 <= RPN <= 59` | Full causal chain (`A -> B -> C -> Bug`), `1..3` hop blast-radius scan via `iwish impact` / `slice-cgc`, sibling pattern-class sweep, `RED -> GREEN` regression + `iwish sync --from-code --dry-run`. |
| **`Full`** | `RPN >= 60` | Full causal chain + `.iwish/state/unknowns-ledger.yaml` FMEA update, 3-hop caller/callee & sibling sweep, Convergent/Divergent contract audit, `Unified Inline Ask` if contracts or multi-tenant boundaries shift, and `reflect` heuristic graduation check (`PROMOTE_TO_GATE`). |

### 1.2. Causal Chain Gate & Convergent vs. Divergent Classification
1. **Causal Chain Gate (`A -> B -> C -> Bug`):** Before proposing or applying any patch, document the verified chain from trigger input (`A`) -> intermediate state/control transfer (`B`) -> root fault site (`C`) -> observed failure (`Bug`) grounded in actual file paths and line numbers. Shotgun edits without a verified causal chain are prohibited.
2. **Convergent vs. Divergent Bug Triage:**
   - **Convergent Bug:** Actual code violates existing `story.md` ACs, `specs/DATA_AND_API.md`, or `specs/DESIGN.md` contracts. Fix the implementation and add `>= 1` regression test without altering SSOT contracts.
   - **Divergent Bug:** Existing specs/contracts themselves are contradictory, incomplete, or must change to resolve the defect. **STOP** autonomous contract mutation and consult the user via **`Unified Inline Ask`** (`ask_question`) with `(Recommended)` first, explicit trade-offs, and pause-to-read option before updating `story.md` or Macro Hubs.
3. **3-Hop Blast-Radius & Sibling Pattern-Class Sweep:**
   - Traverse `1..3` hops of callers/callees via `iwish impact <anchor_or_id>` and CGC import closure (`slice-cgc`).
   - Search the codebase (`rg`) for sibling modules sharing the exact anti-pattern class (e.g., missing `tenantId` filter, unguarded `JSON.parse`, missing `AbortSignal.timeout`, unawaited async handler) and patch or log all siblings in the same sweep.

---

## 2. Mode B (`/refactor-story`) — 3-Tier Amendment, `Safeguard E4`, Feathers Test & Zero-Clone Decommission

### 2.1. Backlog Guard & 3-Tier Story Refactor Protocol
- **Backlog Guard:** `/refactor-story` is reserved for stories in `completed`, `in_review`, or `qa_rejected` states. If a target story is still `draft` or `ready` (unimplemented backlog), refuse `/refactor-story` and route directly to `/epic-sync --story <id>` to edit the draft spec cleanly.
- **Tier 1 — Macro Hub Living Baseline Pull (`Safeguard E4`):**
  1. Read the latest schemas, API endpoints, and UX patterns from Macro Hubs (`specs/DATA_AND_API.md`, `specs/DESIGN.md`, `specs/ARCHITECTURE.md`) instead of relying solely on historical `story.md` snapshots that may have drifted.
  2. Merge the living Hub baseline with the story's preserved business Acceptance Criteria (`AC-1..N`).
  3. Transition `story.md` status from `completed` to `refactored` (never `done` or `ACTIVE`).
- **Tier 2 — `FACT -> HYPOTHESIS` Demotion & Surgical Hunk Edit:**
  - Demote stale technical assumptions in `story.md` (`verified_fact` -> `hypothesis_pending_reverify`) until re-validated against current code and Macro Hubs.
  - Apply surgical hunk edits (`edit_file`) only — **NEVER** full-overwrite `story.md`, preserving git blame, AC IDs, and existing business requirements.
- **Tier 3 — Feathers Characterization Test & Zero-Clone Decommission:**
  - **Feathers Characterization Test:** Before modifying internal structure, author `>= 1` characterization test capturing current externally observable behavior so structural refactors remain behavior-preserving (`GREEN -> REFACTOR -> GREEN`).
  - **Zero-Clone Decommission:** Never leave parallel `v1`/`v2` directories, `*_v2.*` modules, or `*-legacy/` clones side-by-side in `src/`. Complete cutover and delete superseded legacy implementations in the same patch.

---

## 3. Mode C (`/pivot` & `/reconcile-change`) — Pivot Severity `1..4` & 4-Pillar `PER`

### 3.1. Pivot Severity `1..4` Classification Matrix

| Severity | Scope Level | Signal / Trigger | Canonical Escalation & Sync Action |
| :---: | :--- | :--- | :--- |
| **`1`** | `Local` | Implementation detail or library swap inside a single module; zero AC/contract change | Execute directly inside `fast-patch` (`optimize-loop` + regression test + `iwish sync --from-code`). |
| **`2`** | `Story` | Single Story AC amendment, edge-case addition, or minor DTO field delta | Surgical amendment via `epic-sync` (`story.md` `status: refactored`) + `fast-patch` patch & test. |
| **`3`** | `Epic` | Cross-story dependency change, new FR split, or Epic `provides/consumes` shift | Consult via `Unified Inline Ask` -> reconcile via `sync-prd-roadmap` / `epic-sync --evaluate` + `iwish roadmap plan-epic`. |
| **`4`** | `Plan / Product` | Target persona, core value wedge, monetization, or architecture topology pivot | Halt tactical patching -> consult via `Unified Inline Ask` -> route to `discover-and-research` + `architect` + `sync-prd-roadmap`. |

### 3.2. 4-Pillar Project Expansion Review (`PER`)
Whenever an incoming feature change or expansion request arrives mid-execution, evaluate all 4 pillars:
1. **Product & FR Impact:** Does it mutate existing `[@fr:FR-*]` invariants or introduce new portals/personas?
2. **Architecture & Capacity Impact:** Does it alter runtime topology, async queues, or capacity thresholds (`[@adr:*]`)?
3. **Data, API & Security Blast Radius:** Does it alter `OWNS/MUTATES/READS` DDR ownership, Prisma migrations, or Multi-Tenant RLS?
4. **Roadmap & Dependency DAG Impact:** Does it create cross-epic cycles or invalidate active Sprint lanes (`roadmap-lock.json`)?
- **Expansion Routing Thresholds:** `Low` (1 pillar, localized) -> `epic-sync` story amendment; `Medium` (2 pillars or cross-story) -> `sync-prd-roadmap`; `High` (3+ pillars or core topology/security shift) -> `discover-and-research` + `architect` via `Unified Inline Ask`.

---

## 4. Mode D (`/quick-dev`, `/quick-spec`, `/prototype`) — `CS <= 2` Fast-Lane & `proto/*` Spike Rules

- **Eligibility Gate (`CS <= 2`):** Mode D is permitted ONLY for isolated micro-tasks (`CS <= 2`, `<= 2` files touched, zero DB schema migrations, zero auth/RBAC/billing mutations) OR throwaway spikes isolated under `proto/*`.
- **Spike Bounding:** Throwaway spikes under `proto/*` are bounded (`<= 2` rapid attempts) to prove feasibility and MUST either be promoted into a formal Story (`build-story`) or deleted before PR closeout — never merged directly into `src/` without regression tests and `iwish verify static --changed`.
- **Immediate Escalation Guard:** If complexity expands beyond `CS > 2`, touches `>= 3` files, or alters API/DB contracts, halt Mode D immediately and escalate to `build-story` or `fast-patch` Mode B/C.
