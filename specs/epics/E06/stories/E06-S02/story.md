---
id: E06-S02
epic: E06
title: "Dual-Corpus Benchmarks, 16-Agent Stress & Release CI"
status: completed
fr_refs: ["FR-12"]
wcs: 3
target_files:
  - crates/pg-cli/tests/benchmark_invariants.rs
  - .github/workflows/release.yml
  - specs/epics/E06/stories/E06-S02/story.md
---
# `E06-S02` — Dual-Corpus Benchmarks, 16-Agent Stress & Release CI

## Acceptance Criteria (`Given / When / Then`)
1. **Given** a deterministic synthetic polyglot project (`>= 1,500` nodes across `~250` Rust, TypeScript, and Python files), **When** `index_workspace`, `OverlayReader::open`, and `run_cli_args` IR export (`--limit 150`) execute offline, **Then** all `>= 1,500` nodes are indexed, cold read latency stays `< 50 ms` in debug mode, and the emitted `CanonicalGraphIr` conforms to `schema_version = "1.0"` with `<= 150` nodes.
2. **Given** a sealed `base.db` on the medium polyglot corpus and a `3`-file polyglot delta materialized via `pg_worktree::materialize_delta_overlay_with` + `pg_extract::index_files_with_reader` into `delta.db`, **When** queried via `OverlayReader`, **Then** `delta.db` stays `< 2 MiB` (`2,097,152` bytes), base-only reads stay isolated, and delta lookups surface all updated symbols with `in_delta = true` while suppressing tombstoned legacy symbols.
3. **Given** `16` concurrent OS threads reading `base.db` + `delta.db` simultaneously via `OverlayReader::open`, `search_nodes`, and outbound `get_neighbors`, **When** all `16` threads execute under barrier synchronization, **Then** `0` errors (`0` `SQLITE_BUSY`) occur and per-thread read latency `p95` stays `< 15 ms`.
4. **Given** `.github/workflows/release.yml`, **When** parsed and verified for supply-chain and standalone purity, **Then** all `uses:` actions are pinned to 40-char commit SHAs, `--offline`/`--locked` flags, `cargo test --workspace`, `cargo clippy -- -D warnings`, `<= 30 MiB` (`31,457,280` bytes) binary ceiling checks, multi-target builds (`x86_64-unknown-linux-gnu`, `aarch64-apple-darwin`, `x86_64-apple-darwin`), and `SHA256SUMS` generation are configured with zero forbidden external-framework or personal-path references.
