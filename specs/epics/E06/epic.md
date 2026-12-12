---
id: E06
title: "Optional Lazy Semantic Vectors (P1), Dual-Corpus Benchmarks & Release"
status: completed
readme:
  status: USER_CONFIRMED
  role_summary: "Optional external mmap semantic vectors (RotSQ 4-bit), dual-corpus benchmarks, 16-agent stress & releases."
wave: 3
depends_on: ["E05"]
fr_refs: ["FR-12"]
wcs: 5
crates: ["pg-extract", "pg-cli"]
---
# `[@epic:E06]` — Optional Lazy Semantic Vectors (`P1`), Dual-Corpus Benchmarks & Release

## 0. Epic README
Adds opt-in lazy semantic vector scoring (`0` bytes in default core binary) and validates dual-corpus scale + 16-agent stress gates before shipping signed releases.

## 1. Scope & Disjoint Ownership
- Implement `P1` optional external `mmap` token vector loader + TF-IDF + Random Indexing + MinHash + RotSQ 4-bit scorer (`SEMANTICALLY_RELATED` edges, `0` bytes in default core binary).
- Execute automated dual-corpus benchmarks (`~1.5K`-file medium repo + `~10.9K`-file polyglot monorepo), multi-worktree canary, `16`-agent concurrency test, and cross-platform release CI (`SHA256SUMS`, `18–30 MiB` binary ceiling check).

## 2. Candidate Stories (`2`)
1. `E06-S01`: External lazy `mmap` vector pack + RotSQ 4-bit semantic scorer (`--enable-semantic`).
2. `E06-S02`: Dual-corpus benchmark suite (medium vs large `10.9K`-file monorepo), `16`-agent stress & GitHub Release pipeline.

<!-- BEGIN AUTO-UPSERT:EPIC-README-STORIES -->
### Synchronized Story Table (`iwish sync`)
| Story ID | Story Title | What This Story Solves for the Epic & Project | Status | Workbench Deep-Link |
| :--- | :--- | :--- | :--- | :--- |
| `E06-S01` | [P1 Optional Lazy Semantic Vectors (PGVEC1, MinHash, Random Indexing, RotSQ 4-Bit)](stories/E06-S01/story.md) | 1. **Given** `SemanticIndexConfig { enabled: false, .. }`, **When** `score_semantically_related` is called even with an external pack path or candidate documents, **Then** it acts as a zero-cost no-op | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E06-S01` |
| `E06-S02` | [Dual-Corpus Benchmarks, 16-Agent Stress & Release CI](stories/E06-S02/story.md) | 1. **Given** a deterministic synthetic polyglot project (`>= 1,500` nodes across `~250` Rust, TypeScript, and Python files), **When** `index_workspace`, `OverlayReader::open`, and `run_cli_args` IR ex | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E06-S02` |
<!-- END AUTO-UPSERT:EPIC-README-STORIES -->
