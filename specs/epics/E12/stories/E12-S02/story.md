---
id: E12-S02
epic: E12
title: "Monotonic Typed Graph Event Feed (events.jsonl) & Loop-Breaker Handoff Hardening"
status: completed
fr_refs: ["FR-23"]
wcs: 3
target_files:
  - crates/pg-vault/src/events.rs
  - crates/pg-vault/src/layer1.rs
  - crates/pg-vault/src/lib.rs
  - crates/pg-vault/tests/coordination_invariants.rs
---
# `E12-S02` — Monotonic Typed Graph Event Feed (`events.jsonl`) & Loop-Breaker Handoff Hardening

## 1. Context & Contract Delta
Adds `crates/pg-vault/src/events.rs` implementing `[@entity:GraphCoordinationEvent]` persisted in `0600` atomic `O_NOFOLLOW` `events.jsonl` with monotonic `seq`, `idempotency_key` deduplication, bounded ring compaction (`<= 5,000` entries), pure-Rust RFC3339 timestamps, secret redaction, `untrusted_data: true`, and `MAX_COORDINATION_HOPS = 2` loop-breaker. Extends `HandoffRecord` backward-compatibly with `to_session`, `correlation_id`, `hop_count`, `idempotency_key`, and `result_capsule_id`.

## 2. Acceptance Criteria (`Given / When / Then`)
1. **Given** a new event or handoff with `hop_count > 2`, **When** appended via `append_coordination_event` or `enqueue_handoff`, **Then** it fails closed with `VaultError::LoopBreakerExceeded`.
2. **Given** two appends sharing the same non-empty `idempotency_key`, **When** written under `.vault.lock`, **Then** the second call returns the existing event unchanged with zero duplicate row.
3. **Given** an event log containing secrets/home paths or exceeding `5,000` entries, **When** compacted and read via `read_events_since`, **Then** secrets are redacted, `untrusted_data` is `true`, permissions are `0600`, symlinks/hardlinks are rejected, and `seq` remains strictly monotonic.
4. **Given** a handoff transitions `open -> accepted -> completed` (optionally with `result_capsule_id`), **When** `transition_handoff_with_result` executes, **Then** matching typed events (`handoff_accepted`, `handoff_completed`) are appended atomically without recursive locking.
