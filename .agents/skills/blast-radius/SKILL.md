---
name: blast-radius
version: "2.9.0"
category: verification
aliases: []
description: "Tracks multi-hop caller, wire, and schema impacts outside a diff via five-rung probes into evidence artifacts. Use when assessing shared-module changes. For diff coverage use code-review; for repro attacks use interrogate."
do_not_use_when:
  - "Performing line-by-line 100% diff coverage review of changed files (use code-review)"
  - "Running adversarial repro scripts to falsify candidate bugs inside the diff (use interrogate)"
provides_contracts:
  - file:.iwish/state/scratch/blast-radius-report.md
outputs:
  - .iwish/state/scratch/blast-radius-report.md
references:
  - references/5-rung-certainty-ladder-rubric.md
---

# Outside-the-Diff Multi-Hop Impact Tracer (`blast-radius`)

## 1. Primary Goal & Standalone-First Parity
Find what a change can break **outside the diff** by tracing `2–3` hops across callers, consumers, wire/serialization boundaries (JSON/HTTP/IPC/FFI/queues), DB schemas, and component teardown order — and **run a real code/test probe** proving the single load-bearing fact that makes the change safe.
- **Standalone-First Parity:** Works on any standalone diff, refactor, or PR (`/blast-radius`), and triggers automatically in `audit-360` Wave 1 when a diff touches shared modules, schemas, APIs, or `risk_tier >= 2`, and during `plan-safe` Node 3.
- **Read-Only Discipline on Product Code:** Never edits production files; writes evidence exclusively to `.iwish/state/scratch/blast-radius-report.md`.

## 2. Five-Rung Certainty Ladder & Multi-Hop Protocol
1. **Seed 1-Hop Anchors via Plane B:** Run `iwish impact <anchor_or_file>` and inspect `iwish review preview --summary` + `.iwish/adversarial-profile.yaml` to identify changed exports, schemas, routes, IPC messages, and shared state. (If `jg` and TypeSafe JEV are configured on the machine, optionally run `jg "Which modules consume or depend on <changed symbol/behavior>?" .` as a supplemental lead alongside `rg`; skip in `0ms` if uninstalled.)
2. **Trace `2–3` Hops Beyond the Diff:**
   - **Callers & Consumers:** Follow inbound callers, dynamic registries, reflection/dispatch tables, CLI flags, MCP schemas, and cross-language FFI/DTO seams (TS <-> Prisma/SQL, Rust `ts-rs` <-> Zod, Python CLI <-> MCP).
   - **Wire & Persistence Contracts:** Check JSON key renames/arity drops (`ADP-11`), migration ordering, cache key invalidation, background worker queues, and teardown/cleanup order.
3. **Climb the 5-Rung Certainty Ladder (Never Stop at Speculation):**
   - **Rung 1 (Grep/Text):** Raw symbol mentions (lowest certainty).
   - **Rung 2 (AST/Type Graph):** Verified import/call edges and signatures.
   - **Rung 3 (Contract & Schema Parity):** Cross-checked against `DATA_AND_API.md`, `DESIGN.md`, and serialized wire schemas.
   - **Rung 4 (Runtime Seam Probe):** Executed an unmocked test/probe against the real Producer -> Consumer boundary (`M2` SeamWireTracer or targeted integration test).
   - **Rung 5 (Proven Single Safety Invariant):** Stated and empirically verified the *one concrete fact* guaranteeing external callers cannot break — or surfaced a proven breakage with exact file:line & repro output!
4. **Emit Report:** Save structured multi-hop trace, rung achieved, and any outside-diff blockers to `.iwish/state/scratch/blast-radius-report.md`.

## 3. Point-of-Need References
- [5-Rung Certainty Ladder, Multi-Hop Seams & Probe Rubric](references/5-rung-certainty-ladder-rubric.md)
