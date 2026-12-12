---
id: E09-S02
epic: E09
title: "skills/graph-vault-ui/SKILL.md, Release Build (< 30 MiB) & Self-Dogfooding"
status: completed
fr_refs: ["FR-15"]
wcs: 2
target_files:
  - skills/graph-vault-ui/SKILL.md
  - crates/pg-cli/tests/cli_invariants.rs
---
# `E09-S02` — `skills/graph-vault-ui/SKILL.md`, Release Build & Self-Dogfooding

## Acceptance Criteria (`Given / When / Then`)
1. **Given** `skills/graph-vault-ui/SKILL.md`, **When** validated by `iwish gate`, **Then** it has valid frontmatter, `<= 24,000B` body, zero slop, and covers cross-harness + non-Iwish usage + offline HTML interpretation + Layer-1 fallback.
2. **Given** `cargo build --release --offline`, **When** compiled, **Then** `target/release/project-graph` stays `< 30 MiB` (`31,457,280` bytes) and executes self-dogfooding (`index --base`, `status --json`, `export --format json --summary`, `communities`, `god-nodes`, `vault bridge`, `context`, `export --format html`, `export --format html --embed`) cleanly with zero working-tree pollution.
