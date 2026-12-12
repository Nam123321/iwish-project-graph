# Reference: 5-Rung Certainty Ladder & Multi-Hop Seam Matrix (`blast-radius`)

## 1. The 5-Rung Certainty Ladder
| Rung | Method | Confidence | When Sufficient |
| :-: | :--- | :---: | :--- |
| **1** | Raw text grep (`rg`) | Low | Discovery only — never conclude safety at Rung 1 |
| **2** | AST / type / import graph + `iwish impact <anchor>` | Medium | Internal private helper with zero dynamic dispatch |
| **3** | Cross-Hub contract parity (`DATA_AND_API`, `DESIGN`, CLI/MCP schemas) | Medium-High | Pure schema/doc alignment without wire changes |
| **4** | Unmocked runtime seam probe (`M2` SeamWireTracer or targeted integration test) | High | Required for ANY shared service, API/IPC DTO, DB column, or CLI flag change |
| **5** | Single Proven Safety Invariant (explicit falsifiable proof + exit 0 probe) | Verified | Mandatory bar for `risk_tier >= 2` or cross-module refactors |

## 2. High-Risk Outside-Diff Seams to Trace (`2-3` Hops)
- **Wire / Serialization:** JSON response field renames, enum string changes, optional->required fields, queue message schemas (`ADP-11`).
- **Persistence & Migrations:** Column drops, NOT NULL additions without backfill, missing RLS policies on new joins (`ADP-07`).
- **Lifecycle & Teardown:** Hook cursors, file locks, worktree cleanup, connection pool shutdown order, background timers.
- **Cross-Language & Meta-Contracts:** TS <-> Prisma/SQL, Rust `ts-rs` <-> Zod, Python `cli_schema.py` <-> `cli.py` <-> `mcp_server.py`.
