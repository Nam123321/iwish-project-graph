# Multi-Worktree E2E Lifecycle & Upstream Synchronization Architecture (`multi-worktree-e2e-lifecycle-and-upstream-sync.md`)

## 1. Overview & Operational Problem Space
In modern AI-assisted engineering environments, developers and autonomous agents frequently operate across multiple Git worktrees concurrently (e.g. running parallel tasks across multiple IDE windows, feature branches, or evaluation tournaments).
Operating multiple worktrees without a centralized synchronization coordinator causes 4 critical failure modes:
1. **Dependency Poisoning (`GAP-WT-01`):** Blindly symlinking shared `node_modules` or `.venv` across worktrees with divergent lockfiles or schema files (e.g., `prisma/schema.prisma`) overwrites client code generators (`.prisma/client`), corrupting sibling sessions.
2. **Port Collisions & Ghost Listeners (`GAP-WT-02`):** Concurrently running dev servers or end-to-end tests without dynamic port assignment leads to `EADDRINUSE` failures or binding prohibited ports (`6379`, `54321`, etc.).
3. **Semantic Split-Brain Drift (`GAP-WT-03`):** Unaware that upstream `main` merged changes touching core SSOT contracts (`specs/DATA_AND_API.md`, `specs/ARCHITECTURE.md`, active story anchors), developers write features against outdated contracts.
4. **Data Loss During Teardown (`GAP-WT-04`):** Removing worktrees with uncommitted changes or active daemons leaves orphaned ports in global registries and causes permanent code loss.

---

## 2. Multi-Worktree Operational Lifecycle Protocol

```mermaid
flowchart TD
    subgraph Pillar1["Pillar 1: Initialization (/worktree init)"]
        A1["Detect Context: Main vs Linked Worktree"] --> A2{"Lockfile Parity Guard<br/>(SHA-256 Comparison)"}
        A2 -- "Parity Matched" --> A3["Symlink Heavy Dirs (node_modules, .venv)"]
        A2 -- "Hash Divergent" --> A4["Isolate Dependencies (ISOLATED_DEPS_REQUIRED)"]
        A3 --> A5["Copy .worktreeinclude Files"]
        A4 --> A5
        A5 --> A6["Mount Skills & Run check_upstream_drift"]
    end

    subgraph Pillar2["Pillar 2: Port Bundle Allocation (/worktree port)"]
        B1["Prune Stale Allocations (Dead PIDs, Missing CWDs)"] --> B2["Allocate Collision-Free Ports [14000, 48999]"]
        B2 --> B3["Write .iwish/state/worktree.env (Sanitized ~ Paths)"]
    end

    subgraph Pillar3["Pillar 3: 4-Tier Semantic Drift Analysis (/worktree check-upstream)"]
        C1["git cherry & rev-list"] --> C2["In-Memory git merge-tree --write-tree"]
        C2 --> C3{"4-Tier Impact Classifier"}
        C3 -- "clean && 0 SSOT/lockfile shift" --> T0["T0: SAFE_DISJOINT (Defer or Fast Rebase)"]
        C3 -- "lockfile / migration changed" --> T1["T1: INFRA_MIGRATION (Sync & Rehydrate)"]
        C3 -- "specs/ or active_anchors changed" --> T2["T2: SSOT_CONTRACT_SHIFT (Sync & Reconcile)"]
        C3 -- "clean_merge == False" --> T3["T3: DIRECT_CODE_CONFLICT (Backup & Guided Rebase)"]
    end

    subgraph Pillar4["Pillar 4: Safe Upstream Sync (/worktree sync-upstream)"]
        D1{"Working Tree Clean?"} -- "No (Dirty)" --> D2["BLOCKED_DIRTY_WORKTREE"]
        D1 -- "Yes" --> D3["Create Backup Ref refs/iwish-backups/<branch>-<ts>"]
        D3 --> D4["Run git rebase <upstream_ref>"]
        D4 -- "Conflict" --> D5["git rebase --abort (Auto-Rollback)"]
        D4 -- "Success" --> D6["SYNCED_CLEAN"]
    end

    subgraph Pillar5["Pillar 5: Zero-Data-Loss Teardown (/worktree release)"]
        E1{"Uncommitted Changes?"} -- "Yes && !force && !backup" --> E2["BLOCKED_DIRTY_WORKTREE"]
        E1 -- "Yes && backup_dirty" --> E3["Export Patch to ~/.iwish/worktree-backups/"]
        E1 -- "Clean or Handled" --> E4["Release All Ports in Local & Global Registry"]
        E4 --> E5["Delete .iwish/state/worktree.env"]
        E5 --> E6["Clean Sessions & git worktree remove"]
    end

    Pillar1 --> Pillar2 --> Pillar3 --> Pillar4 --> Pillar5
```

---

## 3. Detailed Specification by Pillar

### Pillar 1: Context Detection & Lockfile Parity Guard
1. **Context Discovery:** Identifies `self.project_root` and targets `worktree_dir`. Verifies whether current workspace is the primary checkout or a linked worktree via `git rev-parse --git-common-dir`.
2. **Lockfile & Schema Parity Guard:** Evaluates SHA-256 hashes of critical dependency files:
   - `pnpm-lock.yaml`, `package-lock.json`, `yarn.lock`
   - `pyproject.toml`, `requirements.txt`
   - `prisma/schema.prisma`
   If any hash differs between `self.project_root` and `worktree_dir`, `hydration_strategy` is set to `ISOLATED_DEPS_REQUIRED`. Shared symlinks for `node_modules` or `.venv` are strictly omitted to prevent cross-tree client corruption.
3. **Skill Mount:** Automatically runs `SkillRegistryManager(wt_dir).sync_skills(mount_files=True)` if `iwish.config.yaml` is present.

### Pillar 2: Dynamic Port Bundle Management
1. **Sweeping Stale Allocations:** Acquires dual-level `fcntl.flock` on `.iwish/state/ports.json.lock` and `<user_home>/global-ports.json.lock`. Removes any record whose `cwd` is missing from disk or whose PID is dead and port is closed.
2. **Bundle Allocation:** Allocates dedicated ports for default services (`app`, `api`, `ws`, `test`), avoiding prohibited ports (`6379`, `54321`, etc.).
3. **Environment Manifest:** Generates `.iwish/state/worktree.env`:
   ```bash
   IWISH_WORKTREE_ROOT="~/my-project-wt"
   IWISH_APP_PORT=14001
   IWISH_APP_URL=http://127.0.0.1:14001
   IWISH_API_PORT=14002
   IWISH_API_URL=http://127.0.0.1:14002
   IWISH_WS_PORT=14003
   IWISH_WS_URL=http://127.0.0.1:14003
   IWISH_TEST_PORT=14004
   IWISH_TEST_URL=http://127.0.0.1:14004
   ```
   All absolute home directories are sanitized to `~` to ensure zero credential or path leakage.

### Pillar 3: 4-Tier Semantic Drift Protocol
When upstream branches advance, `check_upstream_drift` inspects changes non-destructively:
- **T0_SAFE_DISJOINT:** No files overlapping SSOT or infrastructure; clean 3-way in-memory merge.
  - *Recommendation:* `DEFER_OR_FAST_REBASE` (defer sync to keep developer focus uninterrupted).
- **T1_INFRA_LOCKFILE_OR_MIGRATION:** Changes touch lockfiles, Prisma schema, or migration directories.
  - *Recommendation:* `SYNC_AND_REHYDRATE_NOW` (rehydrate dependencies and execute database migrations).
- **T2_SSOT_CONTRACT_SHIFT:** Changes touch `specs/DATA_AND_API.md`, `specs/ARCHITECTURE.md`, `specs/PRODUCT.md`, `specs/data/*`, or active story anchors (`[@fr:*]`, `[@api:*]`, `[@entity:*]`).
  - *Recommendation:* `SYNC_AND_RECONCILE_SPEC_NOW` (reconcile story specifications to avoid contract divergence).
- **T3_DIRECT_CODE_CONFLICT:** Git reports direct line conflict during in-memory merge-tree evaluation.
  - *Recommendation:* `BACKUP_AND_GUIDED_REBASE` (create backup ref before executing guided rebase).

### Pillar 4: Safe Upstream Synchronization
1. Checks that `git status --porcelain` is empty. If dirty, execution aborts with `BLOCKED_DIRTY_WORKTREE`.
2. Creates safety ref: `refs/iwish-backups/<branch>-<timestamp>`.
3. Executes `git rebase <upstream_ref>`.
4. If conflicts occur, automatically runs `git rebase --abort` to restore pristine state and returns `CONFLICT_ABORTED_SAFELY`.

### Pillar 5: Zero-Data-Loss Teardown & Resource Release
1. Checks for uncommitted changes:
   - If dirty and `backup_dirty=False`: blocks removal and queries developer via `Unified Inline Ask`.
   - If dirty and `backup_dirty=True`: exports full diff and untracked file inventory to `<user_home>/worktree-backups/<name>-<timestamp>.patch`.
2. Releases local and global ports across registries.
3. Deletes `.iwish/state/worktree.env`.
4. Unlocks session locks and runs `git worktree remove` + `git worktree prune`.
