---
id: E12-S04
epic: E12
title: "CLI vault claim --symbol --ttl, vault events, vault watch NDJSON & Phase-2 Bridge Contract"
status: completed
fr_refs: ["FR-24"]
wcs: 3
target_files:
  - crates/pg-cli/src/router.rs
  - crates/pg-cli/tests/cli_invariants.rs
  - skills/graph-vault-ui/SKILL.md
---
# `E12-S04` — CLI `vault claim --symbol --ttl`, `vault events`, `vault watch` NDJSON & Phase-2 Bridge Contract

## 1. Context & Contract Delta
Completes the standalone CLI & Phase-2 External Bridge Consumer Seam: extends `vault claim`, `vault handoff-enqueue`, and `vault handoff-transition`, adds read-only `vault events` and bounded `vault watch` (NDJSON stdout stream, zero daemon/ports), and documents usage inside `skills/graph-vault-ui/SKILL.md`.

## 2. Acceptance Criteria (`Given / When / Then`)
1. **Given** an indexed repo, **When** running `project-graph vault claim --harness a --session s1 --symbol <qn> --ttl 300 --json`, **Then** the symbol lease is persisted with `expires_at` and any 1-hop neighbor collisions are returned in `blast_radius_warnings`.
2. **Given** `--read-only`, **When** running `project-graph vault events --since 0 --json`, **Then** it succeeds read-only and returns monotonic redacted events with `next_seq` and `has_more`.
3. **Given** queued events in `events.jsonl`, **When** running `project-graph vault watch --since 0 --max-events 2 --timeout-secs 2`, **Then** it emits compact redacted NDJSON lines (`untrusted_data: true`) and exits `0` deterministically without running a daemon or binding any port.
4. **Given** `skills/graph-vault-ui/SKILL.md`, **When** inspected, **Then** it concisely documents the Phase-1 CLI/`SEP-3415` polling seam and Phase-2 external bridge boundary (`inboundPolicy: accept|hold|refuse`).
