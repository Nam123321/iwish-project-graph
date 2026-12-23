---
id: E12
title: 'Graph-Grounded Coordination: Symbol TTL Leases, Typed Event Feed, SEP-3415
  events/poll & CLI vault events/watch'
status: completed
readme:
  status: USER_CONFIRMED
  role_summary: 'Phase 1 Passive Semantic Data Plane (ADR-11): Symbol-Scoped TTL Leases
    with 1-hop blast-radius overlap warnings, monotonic IDPI-fenced events.jsonl with
    loop-breaker (hop_count <= 2) and idempotency_key dedup, pull-only coordination
    in pg_context/pg_checkpoint (exact 11 MCP tools), read-only SEP-3415 events/list
    + events/poll, and CLI vault events/watch NDJSON consumer seam for an external
    Phase-2 bridge.'
wave: 8
depends_on:
- E11
fr_refs:
- FR-22
- FR-23
- FR-24
wcs: 12
crates:
- pg-vault
- pg-mcp
- pg-cli
task_status: completed
---
# `[@epic:E12]` — Graph-Grounded Coordination: Symbol TTL Leases, Typed Event Feed, `SEP-3415` `events/poll` & CLI `vault events`/`watch`

## 0. Epic README
Implements **Phase 1** of the `/party-mode`-approved two-phase design (`[@adr:ADR-11]`): keeping `iwish-project-graph` a **0-daemon, 0-port, `$HOME`-free, 11-tool STDIO MCP passive semantic data plane** that emits code-graph-grounded signals (`symbol_mutated`, `blast_radius_hit`, `handoff_*`, `lease_*`, `capsule_stale`) rather than building a generic agent mail broker or cross-harness PTY/UI wake injector.

**Explicit Non-Goals (Phase 2 External Bridge Boundary — `[@adr:ADR-11]`):**
- Zero persistent background daemons, zero TCP/HTTP/Unix-socket servers inside `pg-mcp`.
- Zero global `$HOME` cross-project registries or cross-repo auto-execution.
- Zero per-harness wake/PTY injection adapters inside `iwish-project-graph` (Phase 2 lives outside in `Iwish-2.0` / opt-in sidecar consuming `vault watch` NDJSON or `events/poll`, enforcing `inboundPolicy: accept|hold|refuse` + HITL cross-repo gate + official APIs `codex queue`, Claude `SEP-3415`, Antigravity `CreateConversation`).
- Zero new MCP tools (remains exact `11`: `8` RO + `3` RW).

## 1. Scope & Disjoint Ownership
- `pg-vault`: `events.rs` (`GraphEventKind`, `GraphCoordinationEvent`, `append_coordination_event`, `read_events_since`, `sep3415_event_catalog`, pure-Rust RFC3339 timestamps, ring compaction, `0600` `O_NOFOLLOW`), extended `PathClaim` (`symbols`, `ttl_secs`, `expires_at`, `owner_pid`, lazy ghost-lease pruning, `detect_lease_blast_radius_overlaps`), extended `HandoffRecord` (`to_session`, `correlation_id`, `hop_count <= 2`, `idempotency_key`, `result_capsule_id`), `VaultError::LoopBreakerExceeded`.
- `pg-mcp`: `initialize` extension `io.modelcontextprotocol/events` (`modes: ["poll"]`), read-only `events/list` & `events/poll`, additive `pg_context` (`include_coordination`, `since_seq`) & `pg_checkpoint` (`pattern: "handoff" | "lease"`), updated `instructions.rs` (`<= 1,500` chars), synced `toolCatalogSha256` across 3 manifests.
- `pg-cli` & `skills/graph-vault-ui/SKILL.md`: extended `vault claim` (`--symbol`, `--ttl`, `--pid`, 1-hop `blast_radius_warnings`), `vault handoff-enqueue` (`--to-session`, `--correlation-id`, `--hop-count`, `--idempotency-key`), `vault handoff-transition` (`--result-capsule`), new read-only `vault events` & bounded `vault watch` NDJSON stream.

## 2. Candidate Stories (`4`)
1. `E12-S01`: Symbol-Scoped TTL Leases & 1-Hop Blast-Radius Overlap Detection.
2. `E12-S02`: Monotonic Typed Graph Event Feed (`events.jsonl`) & Loop-Breaker Handoff Hardening.
3. `E12-S03`: Pull-Only Coordination in `pg_context`/`pg_checkpoint` & `SEP-3415` `events/list` + `events/poll`.
4. `E12-S04`: CLI `vault claim --symbol --ttl`, `vault events`, `vault watch` NDJSON & Phase-2 Bridge Contract.

<!-- BEGIN AUTO-UPSERT:EPIC-README-STORIES -->
### Synchronized Story Table (`iwish sync`)
| Story ID | Story Title | What This Story Solves for the Epic & Project | Status | Workbench Deep-Link |
| :--- | :--- | :--- | :--- | :--- |
| `E12-S01` | [Symbol-Scoped TTL Leases & 1-Hop Blast-Radius Overlap Detection](stories/E12-S01/story.md) | Upgrades `PathClaim` (`vault-sessions.json`) backward-compatibly into `[@entity:SymbolLease]` with `symbols`, `ttl_secs` (`60..=86400`, default `1800`), `expires_at`, and optional `owner_pid`. Adds la | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E12-S01` |
| `E12-S02` | [Monotonic Typed Graph Event Feed (events.jsonl) & Loop-Breaker Handoff Hardening](stories/E12-S02/story.md) | Adds `crates/pg-vault/src/events.rs` implementing `[@entity:GraphCoordinationEvent]` persisted in `0600` atomic `O_NOFOLLOW` `events.jsonl` with monotonic `seq`, `idempotency_key` deduplication, bound | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E12-S02` |
| `E12-S03` | [Pull-Only Coordination in pg_context/pg_checkpoint & SEP-3415 events/list + events/poll](stories/E12-S03/story.md) | Exposes Phase-1 graph-grounded coordination through the existing `11`-tool MCP surface (zero new tools, zero daemons, zero TCP/HTTP ports) plus read-only `SEP-3415` (`io.modelcontextprotocol/events`, | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E12-S03` |
| `E12-S04` | [CLI vault claim --symbol --ttl, vault events, vault watch NDJSON & Phase-2 Bridge Contract](stories/E12-S04/story.md) | Completes the standalone CLI & Phase-2 External Bridge Consumer Seam: extends `vault claim`, `vault handoff-enqueue`, and `vault handoff-transition`, adds read-only `vault events` and bounded `vault w | `completed` | `specs/design/visuals/design-system-and-portals.html#story=E12-S04` |
<!-- END AUTO-UPSERT:EPIC-README-STORIES -->
