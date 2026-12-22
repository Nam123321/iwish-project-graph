---
name: worktree
aliases:
  - worktree-init
  - worktree-port
  - worktree-release
  - worktree-sync
version: "2.9.0"
category: capability-governance
description: "Manages isolated git worktrees, dynamic ports, and build caches into worktree.env artifacts. Use when running parallel branches. For shared-tree guards use sentinel."
use_when:
  - Initializing or hydrating isolated Git worktrees with dependency lockfile parity guards
  - Allocating collision-free dynamic port bundles for multi-service local development and tests
  - Checking upstream branch drift against 4 semantic impact tiers (T0 Safe Disjoint, T1 Infra/Migration, T2 SSOT Contract Shift, T3 Direct Code Conflict)
  - Safely tearing down worktree workspaces with zero-data-loss patch backups and port cleanup
do_not_use_when:
  - Arbitrating in-flight code collisions across workers within the same shared worktree without dedicated worktree branches (use sentinel)
  - Materializing, validating, and reconciling all 8 macro SSOT project hubs and living HTML workbenches (use sync-hub)
provides_contracts:
  - file:.iwish/state/worktree.env
  - file:.iwish/state/ports.json
consumes_contracts:
  - file:iwish.config.yaml
  - file:specs/index.yaml
default_tools:
  - Native workspace git, filesystem, and shell execution tools
  - "Dual-Surface Plane B tools: WorktreeCoordinator and PortManager API or iwish worktree and iwish port CLI subcommands"
outputs:
  - .iwish/state/worktree.env
  - .iwish/state/ports.json
---

# 🌲 Canonical Skill: `worktree`

## 1. Architectural Mission & Capabilities
`worktree` governs end-to-end multi-worktree lifecycles for developers and autonomous agents. It eliminates workspace corruption, port collisions, and contract split-brain issues across parallel branches and isolated IDE sessions.

Detailed architectural references, flow diagrams, and error-handling mechanics are documented in:
- [multi-worktree-e2e-lifecycle-and-upstream-sync.md](references/multi-worktree-e2e-lifecycle-and-upstream-sync.md)

---

## 2. Multi-Worktree Operational Pillars

### Pillar 1: Worktree Initialization & Zero-Copy Config (`/worktree init`)
1. **Context Discovery & Zero-Copy Config:** Identifies primary repository checkout versus linked worktrees and resolves shared YAML configs, memory ledgers, receipts, and portable v3 `bin/iwish` pointers directly from `<git-common-dir>/iwish/` (`resolve_project_config_file` — zero manual mirroring, zero `<git-common-dir>/info/exclude` poisoning).
2. **Lockfile & Schema Parity Guard (`GAP-WT-01`):** Compares SHA-256 hashes of critical dependency lockfiles (`pnpm-lock.yaml`, `package-lock.json`, `yarn.lock`, `pyproject.toml`, `requirements.txt`, `prisma/schema.prisma`). If hashes diverge, avoids symlinking shared `node_modules` or `.venv` (`ISOLATED_DEPS_REQUIRED`) to protect sibling client builds.
3. **Mounting & Sandbox:** Syncs skills via `SkillRegistryManager`, initializes environment manifests (Web/API/WS/Test/DB/Redis/Valkey ports when `services` is auto-discovered), and supports OS kernel isolation via `iwish sandbox status` / `iwish sandbox exec -- <cmd>`.

### Pillar 2: Dynamic Port Bundle Allocation (`/worktree port`)
1. **Stale Port Pruning (`GAP-WT-02`):** Purges dead PIDs and missing workspace directories under atomic `flock`.
2. **Bundle Assignment:** Allocates collision-free ports for `app`, `api`, `ws`, and `test` from the dynamic window `[14000, 48999]`.
3. **Worktree Environment:** Writes `.iwish/state/worktree.env` with sanitized home paths:
   ```bash
   IWISH_WORKTREE_ROOT="~/my-feature-wt"
   IWISH_APP_PORT=14001
   IWISH_APP_URL=http://127.0.0.1:14001
   IWISH_API_PORT=14002
   IWISH_API_URL=http://127.0.0.1:14002
   ```

### Pillar 3: 4-Tier Semantic Drift Analysis (`/worktree check-upstream`)
Performs in-memory non-destructive evaluation (`git merge-tree --write-tree`):
- **`T0_SAFE_DISJOINT`:** No contract or dependency changes. Recommendation: `DEFER_OR_FAST_REBASE`.
- **`T1_INFRA_LOCKFILE_OR_MIGRATION`:** Upstream touched dependencies or migrations. Recommendation: `SYNC_AND_REHYDRATE_NOW`.
- **`T2_SSOT_CONTRACT_SHIFT`:** Upstream touched `specs/DATA_AND_API.md`, `specs/ARCHITECTURE.md`, `specs/PRODUCT.md`, `specs/data/*`, or active story anchors. Recommendation: `SYNC_AND_RECONCILE_SPEC_NOW`.
- **`T3_DIRECT_CODE_CONFLICT`:** Direct line merge conflict detected. Recommendation: `BACKUP_AND_GUIDED_REBASE`.

### Pillar 4: Safe Upstream Rebase (`/worktree sync-upstream`)
1. Ensures pristine working tree (`BLOCKED_DIRTY_WORKTREE` if uncommitted).
2. Creates safety ref `refs/iwish-backups/<branch>-<ts>`.
3. Runs `git rebase <upstream_ref>`.
4. Automatically aborts on conflict (`git rebase --abort`) to prevent corrupted states.

### Pillar 5: Zero-Data-Loss Teardown & Squash-Merge Cleanup (`/worktree release`)
1. Guards uncommitted changes: blocks deletion unless `force` or `backup_dirty` is enabled.
2. Detects squash-merged PR branches cleanly (`detect_squash_merged_branch`) and enforces bounded backup pruning via `archive_patch_then_prune` (`<= 3` patch archives per branch under `<user_home>/worktree-backups/`).
3. Allocates Rust/shared build-cache env (`CARGO_TARGET_DIR` / `sccache` via `resolve_rust_worktree_cache_env`) so parallel Cargo worktrees share compilation caches without target-lock contention.
4. Releases allocated ports, removes `.iwish/state/worktree.env`, unlocks sessions, and executes `git worktree remove` + `git worktree prune` (`post_approve_retention_days` / `worktree_cleanup_policy`).

### Pillar 6: Guarded Sprint Branch Lifecycle & 6-Level `pr_github_gate` (`Phase 2B.1`)
1. **4-Point Parallel Readiness Pre-Check (`WorktreeCoordinator.check_parallel_story_readiness()`):**
   - Verifies (1) native harness or Plane B Git worktree isolation availability, (2) disjoint `target_files` and disjoint DB write-sets (`0` shared `OWNS`/`MUTATES` tables or concurrent migrations), (3) `4 * N` free non-prohibited ports in `[14000, 48999]`, and (4) provider quota / `429` cooldown health.
   - Falls back gracefully across `native_isolated_workspace -> plane_b_git_worktree -> sequential_in_place` by partitioning conflicting stories into sequential sub-waves.
2. **Safeguard `E2` (`defer_hub_promotion: true`):**
   - Parallel Sprint builders write story-local deltas only (`story_local_deltas_only`), deferring shared Macro Hub updates until in-memory merge (`git merge-tree --write-tree`) completes on the Epic branch under `.iwish/state/hub-sync.lock` (`run_post_merge_deferred_hub_promotion()`).
3. **6-Level `pr_github_gate` Integration (`ship-verify` & `build-epic`):**
   - Coordinates branch push, PR creation (`manual_only | per_story | per_epic_sprint | per_epic | per_roadmap_stream | per_roadmap_wave`, `draft_pr_by_default: true`, `require_hitl_confirm_before_pr: true`), and `worktree_cleanup_policy` (`archive_patch_then_prune | keep_until_pr_merged | manual_cleanup`).
