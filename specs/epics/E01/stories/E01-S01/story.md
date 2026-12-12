---
id: E01-S01
epic: E01
title: "Workspace Bootstrap, pg-core Repo Discovery, Path Jail & Redactor"
status: completed
fr_refs: ["FR-01"]
wcs: 4
target_files:
  - Cargo.toml
  - crates/pg-core/Cargo.toml
  - crates/pg-core/src/lib.rs
  - crates/pg-core/src/repo.rs
  - crates/pg-core/src/jail.rs
  - crates/pg-core/src/walker.rs
  - crates/pg-core/src/redact.rs
  - crates/pg-core/src/config.rs
---
# `E01-S01` — Workspace Bootstrap, `pg-core` Repo Discovery, Path Jail & Redactor

## Acceptance Criteria (`Given / When / Then`)
1. **Given** two linked git worktrees of the same repository, **When** `resolve_repo_identity` inspects each worktree, **Then** both yield the exact same `repo_id` (`sha256(abs_git_common_dir)[:12]`) and distinct `worktree_id`s.
2. **Given** two unrelated non-git directories sharing the same folder basename, **When** `resolve_repo_identity` runs, **Then** their `repo_id` hashes differ (`0` collisions).
3. **Given** a symlink or `..` traversal escaping `project_root`, **When** `WorkspaceJail::resolve` validates the path, **Then** it fails closed with `CoreError::PathEscape`.
4. **Given** a `.gitignore`-aware repository containing `.env`, `*.pem`, or a passive JSON catalog `> 128 KiB`, **When** `walk_workspace` scans files, **Then** secrets and catalogs are excluded and recorded with explicit `CoverageKind::SkippedCatalog` / `SkippedSensitive` reasons without touching `$HOME`.
5. **Given** raw source text containing bearer tokens, API keys, PEM headers, or local user home paths, **When** `redact_secrets_and_paths` runs, **Then** all secrets and workstation paths are scrubbed deterministically.
