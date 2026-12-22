---
id: E10-S01
epic: E10
title: "Read-Equivalent Verbatim Line-Numbered Source Provider & Adaptive Inline Budget"
status: completed
fr_refs: ["FR-16"]
wcs: 4
target_files:
  - crates/pg-core/src/jail.rs
  - crates/pg-worktree/src/overlay.rs
  - crates/pg-mcp/src/catalog.rs
  - crates/pg-mcp/src/tools.rs
  - crates/pg-cli/src/context_pack.rs
  - crates/pg-cli/src/router.rs
  - crates/pg-mcp/tests/mcp_invariants.rs
  - crates/pg-cli/tests/cli_invariants.rs
---
# `E10-S01` — Read-Equivalent Verbatim Line-Numbered Source Provider & Adaptive Inline Budget

## 1. Context & Contract Delta
Implements `[@entity:SourceSlice]` and `[@adr:ADR-09]` so `pg_context` (`include_source: true`) and `context-pack --include-source` return `end_line` plus redacted, verbatim line-numbered slices (`<n>\t<code>`) safe for direct editing without a redundant `read_file` turn.

## 2. Acceptance Criteria (`Given / When / Then`)
1. **Given** an indexed repo whose files match `file_hashes.sha256`, **When** `pg_context` is called with `include_source: true` (or `context-pack --include-source`), **Then** every `graph_hits` entry includes `start_line` and `end_line`, and `source_slices` contains merged verbatim line-numbered code (`<line>\t<code>`, gap threshold `7/8/12/15` by repo size tier) with `freshness: "fresh"`, `ranges_trustworthy: true`, and `redacted: true`.
2. **Given** a file modified on disk after indexing so its disk SHA-256 differs from `file_hashes.sha256`, **When** `include_source: true` resolves that file, **Then** it emits `freshness: "drifted"`, `ranges_trustworthy: false`, suppresses indexed line-range slicing for that file, and includes an explicit drift notice instructing the caller to read only that flagged file directly.
3. **Given** a path escaping `WorkspaceJail` or a symlink/hardlink target or a file containing API tokens / workstation home paths, **When** building `source_slices`, **Then** escaping/symlink/hardlink paths are rejected cleanly without panic, and all emitted source text passes `redact_secrets_and_paths`.
4. **Given** `include_source: false` (default), **When** `pg_context` executes, **Then** response shape and default `max_chars = 4,000` (`500..5,000`) remain 100% backward compatible.
5. **Given** `include_source: true` across small (`< 150` files), medium (`< 500` files), and large (`>= 500` files) repos, **When** formatting the response, **Then** total output adheres monotonically to the adaptive inline ceiling (`13,000` / `18,000` / `24,000` chars) so host harnesses do not externalize the payload to disk.
