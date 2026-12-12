---
id: "HUB-QUALITY_AND_RELEASE"
type: "core-hub"
status: "ACTIVE"
summary: "TDD Invariant Suite, Multi-Worktree Canary, 16-Agent Read Stress & Dual-Corpus Benchmarks"
applies_when: "Writing tests, CI gates, invariance regression suites, benchmarks, or release bundles"
tags: ["quality", "testing", "tdd", "benchmarks", "invariants", "release", "ci"]
---
# QUALITY_AND_RELEASE.md — Quality Gates, Invariant Tests & Release Playbook

> **Index Shard:** `specs/_index/quality.yaml` | **Updated:** `2026-12-08`

---

## 1. Mandatory Quality Gates & Regression Suite

1. **7-Invariant Regression Tests (`cargo test --workspace`):**
   - `lsp_surface` closure-repair parity test: body edit keeps `surface_sha` identical and skips downstream file re-parse; empty-export files retain `lsp_surface` rows distinct from unindexed files; Zstd round-trip byte identity.
   - Multiple named imports dedup test (`from mod import a, b` preserves 2 distinct `IMPORTS` edges via `local_name_gen`).
   - Storage key isolation test: two non-git folders with identical folder names resolve distinct cache keys; two git worktrees resolve the same `git_common_dir` cache base + separate overlays.
   - `SQLITE_OPEN_READONLY | immutable` read latency test (`< 15 ms` without daemon) and parent-watchdog exit cleanup test.
   - Tiered `Variable` preservation test: keeps module-level/exported/handler/env variables while dropping local loop temporaries.
2. **Multi-Worktree Canary & Concurrency Stress:**
   - Canary test: add symbol in linked worktree `feat/wtb` -> confirm `main` query returns empty, `wtb` delta query finds symbol (`< 2 MiB` overlay), and cross-worktree `pg compare` reports exactly `+1` added node (zero false `N`-node churn!).
   - Concurrency test: `16` parallel `pg query` / `pg mcp --read-only` readers against `base.db` + active delta -> `16/16` PASS, `0` `SQLITE_BUSY`.
3. **Dual-Corpus Real-World Acceptance Gate:**
   - Benchmark against medium Python+Markdown repos (`~1.5K` files: `<= 45 MiB` DB, `< 3s` cold) and large TS/TSX/Prisma/Python monorepos (`~10.9K` files: `<= 75 MiB` DB, `< 8s` cold, `< 250 ms` warm sync).
4. **Release Artifacts:** Cross-compiled macOS `arm64`/`x64` & Linux `x64`/`arm64` binaries (`<= 30 MiB` stripped core) + `SHA256SUMS` + `server.json` + `.claude-plugin/plugin.json`.
