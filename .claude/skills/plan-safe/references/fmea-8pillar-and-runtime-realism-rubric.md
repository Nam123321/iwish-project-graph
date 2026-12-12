# Reference: 8-Pillar Quantitative FMEA (`R-P1..R-P8` <-> `iw-auditor P1..P8`), 7-Dimension Runtime Realism & Two-Stage Plan Contract Rubric (`plan-safe`)

## 1. Quantitative 8-Pillar FMEA Risk Matrix (`Severity * Occurrence * Detection = RPN`)
Every Story plan (`impl-plan.md §4` or `story.md §4` inside `IWISH-PLAN-BLIND-STRIP`) MUST evaluate failure modes across all **8 Engineering FMEA Pillars** (`>= 5` concrete rows tailored to the Story's active `archetype_profile` and touched layers, never generic boilerplate), mapped `1:1` between `plan-safe` Rubric IDs (`R-P1..R-P8`) and `agents/iw-auditor.md` Pillars (`P1..P8`):

| Rubric ID | `iw-auditor` Pillar (`1:1` Cross-Map) | FMEA Pillar | Mandatory Failure Vectors to Probe | Deterministic Code / SQL / Lock / Guard Mitigation Floor |
| :---: | :---: | :--- | :--- | :--- |
| **`R-P1`** | **`P1` (`Security, PBAC & Isolation`)** | **Tenant, PBAC & Boundary Isolation** | `WEB_SAAS_RLS`: unset `app.current_tenant_id`, IDOR (`/:id`), PII leaks; `CLI_AND_COMPILER_LOCKING`:Zone A/B write-jail escape, path traversal (`..`), host-absolute home paths or secret leaks; `OFFLINE_WORKBENCH_FILE_PROTOCOL`: XSS DOM injection, unallowlisted CDN requests | `WEB_SAAS_RLS`: fail-closed PostgreSQL `FORCE ROW LEVEL SECURITY` + PBAC guard; `CLI`: `allowed_write_globs` jail + path normalization + `~/...` redaction; `WORKBENCH`: safe DOM escaping + `gstatic` offline allowlist |
| **`R-P2`** | **`P2` (`Concurrency, Race & Locking`)** | **Concurrency, Race, CAS & File Locking** | `WEB_SAAS_RLS`: double-submit, lost `PATCH` update, TOCTOU balance race; `CLI_AND_COMPILER_LOCKING`: multi-agent parallel file corruption, partial JSON/YAML writes; `OFFLINE_WORKBENCH`: rapid tab/filter race | `WEB_SAAS_RLS`: optimistic CAS (`version`) or `SELECT ... FOR UPDATE NOWAIT` + `Idempotency-Key`; `CLI`: POSIX `fcntl.flock(LOCK_EX)` + atomic temp-file `os.replace`; `WORKBENCH`: idempotent event handlers |
| **`R-P3`** | **`P3` (`Transaction & State Atomicity`)** | **Transaction, Outbox & State Atomicity** | DB commit vs broker publish split-brain, `--dry-run` mutating `.iwish/state/` or `.iwish/receipts/`, partial multi-file sync drift | Transactional Outbox + consumer `(tenant_id, event_id)` dedup; `--dry-run` pure in-memory evaluation (`0` state/receipt writes); atomic bundle/lock commits |
| **`R-P4`** | **`P4` (`Schema, Contract & Migration Compatibility`)** | **Schema Evolution, Migration & Contract Stage Parity** | Un-backfilled `NOT NULL` DDL, table lock, premature pre-code `must_exist` failure (`DF-02`), breaking CLI/JSON schema rename without alias | **4-Phase Expand-and-Contract** (`ops.destructive_migration` gate); two-stage `contract_stage` (`PLANNED_PRE_CODE` -> `IMPLEMENTATION_COMPLETE`) + `LEGACY_SKILL_ALIASES` compatibility |
| **`R-P5`** | **`P5` (`Boundary, Parser & AST Safety`)** | **Input Boundary, AST Parser & Injection Safety** | `0`/`1`/`100+` batch edges, malformed UTF-8/JSONL, regex-on-Markdown/HTML (`G-AST-VS-REGEX`), HTML5 void-tag depth drift, `Float` money rounding | `MarkdownASTParser` / HTML5 void-tag-aware parser (`MAX_PARSE_DEPTH`), `Decimal(12,2)` / minor units, bounded `limit <= 100` cursor pagination |
| **`R-P6`** | **`P6` (`Timeouts, Subprocess & Resource Bounds`)** | **External I/O Timeouts, Subprocess Groups & Bulkheads** | Hung HTTP/LLM/Playwright child process, retry storm on `429`/`503`, leaked pipes (`ResourceWarning`), connection pool exhaustion | Explicit connect/read/subprocess timeouts, `start_new_session=True` + `os.killpg(..., SIGKILL)` + `proc.wait()`, jittered backoff, bulkhead concurrency cap |
| **`R-P7`** | **`P7` (`Human UX Surface, 5-State & Responsive Parity`)** | **4-Surface UX, 5-State, `@container` & Stale Recovery** | Wiped form draft on error, missing `Empty`/`Loading`/`Permission-Denied` states, `file://` `fetch()` CORS crash, narrow pane overflow (`375px`), Franken-language mix | Draft-preserving recovery banner, `window.__IWISH_SSOT__` + `iwish:ssot-ready` (`0` `fetch()`), CSS `@container` + `[375, 768, 1280, 1920]` reflow, WCAG 2.1 AA (`>= 4.5:1`) |
| **`R-P8`** | **`P8` (`Observability, Anti-Swallow & Rollback`)** | **Observability, Anti-Swallow, Audit Trail & Rollback** | Silent `except Exception: pass` (`G-ANTI-SWALLOWED-BUG`), vacuous `True` gate checks (`DF-01`), write-tool spoofing of read floor (`DELTA-N4-08`), missing rollback path | Narrow typed exception handlers with structured logging + `correlation_id`, non-vacuous `AcceptanceVerifier` checks, read-only tool JSONL parser, clean rollback runbook |

### Quantitative RPN Gate Thresholds
- $\text{Pre-RPN} = S \times O \times D$ where $S, O, D \in [1, 10]$ ($D = 10$ means silent/undetected until production impact).
- Every row with **`Pre-RPN >= 120`** or **`S >= 9`** MUST bind to both an exact production file/SQL/lock guard AND a `1:1` `UT / IT / E2E` verification test reducing **`Post-RPN <= 100`**.
- Any unmitigated failure mode with **`Post-RPN >= 200`** is a **HARD BLOCKER (`verdict: BLOCKED`)**.

---

## 2. 7-Dimension Runtime Realism Audit (`Zero Fake In-Memory Infrastructure`)
Before unlocking `plan_approval_gate`, audit the planned implementation across all **7 Runtime Realism Dimensions** (adapted to `WEB_SAAS_RLS | CLI_AND_COMPILER_LOCKING | OFFLINE_WORKBENCH_FILE_PROTOCOL`):

1. **Zero In-Memory Fake Persistence (`Khóa C1`):** Zero tolerance for process-local `Map()`, `Set()`, module-level arrays, or ad-hoc mock dicts masquerading as database tables, lock ledgers, or queues in production code. Stateful mutations persist through the real ORM/DB/Outbox (`WEB_SAAS_RLS`) or `flock`-guarded atomic state files (`CLI_AND_COMPILER_LOCKING`).
2. **12-Factor Stateless Container & Ephemeral Disk Discipline:** Assume `2+` horizontal replicas or concurrent worktree agents — never store durable user assets or unguarded multi-agent locks in process memory or `/tmp`.
3. **Real Connection, Statement, Lock & Subprocess Timeouts:** Specify bounded DB `statement_timeout` / `lock_timeout` (`WEB_SAAS_RLS`) or process-group timeouts with `os.killpg` cleanup (`CLI_AND_COMPILER_LOCKING` / Playwright probes).
4. **Dynamic Port & Environment Binding (`Zero Prohibited Ports`):** Read ports from `.iwish/state/worktree.env` / environment config; never bind or reference prohibited infrastructure ports (`3689`, `5000`, `6333..6334`, `6379..6383`, `7000`, `11434`, `54321..54324`).
5. **Single-Prefix, CLI-MCP & Bundle Contract Parity:** Backend/SDK DTOs (`WEB_SAAS_RLS`), `cli_schema.py <-> plane_b_facade.py <-> mcp_server.py` (`G-MCP-CLI-PARITY`), and Dual SSOT `.json`/`.js` bundles (`OFFLINE_WORKBENCH_FILE_PROTOCOL`) stay synchronized `1:1`.
6. **Zero-Downtime Migration & Alias Compatibility:** N-1 running replicas survive Phase-A `Expand` migrations, and renamed skills/flows resolve seamlessly through `LEGACY_SKILL_ALIASES`.
7. **Hermetic Real-Origin & Real-Parser Testability:** `IT` exercises real DB + RLS or real temp-project CLI invocations (`--dry-run` zero-mutation verified), and `E2E` / Workbench probes exercise live origins or Headless Chromium `probe_runtime_dom.cjs` — never mocking internal logic under test.
8. **Project-Derived Config vs. Localized Stack/Path Hardcodes & Zero Silent List Truncation Slices:**
   - Derive `package_manager`, `unit_test_cmd`, `source_roots`, `colocation`, `portals`, `owned_ports`, tokens, and `1920px` responsive breakpoints dynamically from `StackProfileResolver`, `iwish.config.yaml`, and physical repository manifests (`package.json`, `Cargo.toml`, `go.mod`, `pyproject.toml`, `prisma/schema*`) rather than hardcoding single-stack assumptions (`pnpm`, `Next.js`, `1440px`, or self-referential CLI class names).
   - Never hide arbitrary silent list truncation slices (`[:25]`, `[:120]`, `[:300]`) inside source, anchor, or component scanners; prune `IGNORED_DIRS` (`node_modules`, `.git`, `.worktrees`, `dist`, `build`, `target`, `.venv`) and classify routable portal screens vs. leaf widgets explicitly.

---

## 3. Deterministic `AcceptanceVerifier` & Two-Stage `PlanContractCompiler` Invariants

### 3.1 `AcceptanceVerifier` Pre-Approval & Anti-Cheat Checks (`src/iwish/runtime/acceptance_verifier.py`)
1. **`base_git_head_sha` Staleness Verification:** Record `base_git_head_sha` (`git rev-parse HEAD`) when compiling/approving the plan; reject or re-verify if the underlying workspace `HEAD` diverged incompatibly.
2. **`>= 80%` Read-Only Tool-Call Target File Floor (`DELTA-N4-08`):** `verify_cited_target_file_reads(cited_target_files, min_ratio=0.80)` parses structured JSONL session transcripts discovered via harness `session_transcript_globs` (scoped to `self.project_root`), crediting **read-only inspection tool calls** (`read_file`, `Read`, `view_file`, `grep_search`, `rg`, `exec_command` read invocations) while ignoring `write_file`, `edit_file`, `apply_patch`, and user prompt text so uninspected edits cannot spoof read credit. Brand-new uncreated files are excluded from the denominator.
3. **Non-Vacuous Node Acceptance Checks (`DF-01`):** `evaluate_node_checks()` verifies physical artifact existence/non-emptiness for `ux_simulation_recorded` (`.iwish/state/scratch/simulate-user-report.md` or updated `ui-spec.md`), `shift_left_visual_preview_synced` (bundle/HTML freshness when UI/ADR scope is active), `loop_predicate_satisfied` (`.iwish/state/loops/*.json` or refined plan), `independent_verification_logged` (`.iwish/state/party-plan-challenge-report.json`), and `.iwish/state/static-verification-report.json` fallback for `verify_static_pass`.
4. **`--dry-run` Non-Mutating Isolation:** `verify_and_emit_receipt(..., dry_run=True)` and `FlowSpecEngine.checkpoint_node(..., dry_run=True)` return the full `AcceptanceReceipt v2` dictionary in memory with `0` file writes under `.iwish/receipts/` or `.iwish/state/flows/`.

### 3.2 Two-Stage Sharded `.impl-plan.json` & `.seam-lock.json` (`src/iwish/sync_engine/plan_contract_compiler.py`)
- Both standalone `<story_dir>/impl-plan.md` and Single-File `story.md §4` (`<!-- BEGIN IWISH-PLAN-BLIND-STRIP --> ... <!-- END IWISH-PLAN-BLIND-STRIP -->`) embed a machine-readable ```` ```iwish-contracts ```` YAML block:
  ```yaml
  version: "2.8"
  plan_id: "plan-STORY-01.1"
  story_id: "STORY-01.1"
  base_git_head_sha: "a1b2c3d4"
  contract_stage: "PLANNED_PRE_CODE"
  workstreams:
    - id: "WS-01"
      target_files:
        - "src/modules/billing/invoice.service.ts"
      must_exist:
        - "src/modules/billing/invoice.service.ts"
        - "tests/billing/invoice.service.spec.ts"
      must_contain:
        - file: "src/modules/billing/invoice.service.ts"
          pattern: "FORCE_RLS"
          reason: "Multi-tenant RLS guard required"
      must_not_contain:
        - file: "src/modules/billing/invoice.service.ts"
          pattern: "except Exception: pass"
          reason: "No silent exception swallowing"
      gates:
        - "G-STORY-STATUS-ENUM"
  ```
- **Stage 1 (`contract_stage: "PLANNED_PRE_CODE"` — Pre-Code `/plan-safe` Node 5):** Validates schema, `base_git_head_sha` format, zero-leak patterns, and pairwise-disjoint `target_files` across parallel workstreams without failing on not-yet-created `must_exist` / `min_python_ast_statements` / `must_contain` targets.
- **Stage 2 (`contract_stage: "IMPLEMENTATION_COMPLETE"` — Post-Code Build/Audit Gate):** Enforces all 7 physical parity checks (`must_exist`, `must_not_exist`, `must_contain`, `must_not_contain`, `min_lines`, `min_python_ast_statements`, and disjoint slice integrity).
- `PlanContractCompiler.compile_contracts()` shards outputs directly to `.iwish/state/plans/<story_id>.impl-plan.json`, `.iwish/state/plans/<story_id>.seam-lock.json`, `.iwish/state/plans/active.impl-plan.json`, `.iwish/state/plans/active.seam-lock.json`, and `.iwish/state/active-plan-contract.json` (skipped when `dry_run=True`).
- **Hard Placement Rule (`G-ARTIFACT-PLACEMENT`):** `specs/epics/**` MUST contain `0` `.json` files!
