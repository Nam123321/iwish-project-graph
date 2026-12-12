---
id: E02-S02
epic: E02
title: "Code Def, Tiered Variable, SQL/Prisma Table & Route/EnvVar Extractors"
status: completed
fr_refs: ["FR-02"]
wcs: 5
target_files:
  - crates/pg-extract/src/lang_ts.rs
  - crates/pg-extract/src/lang_rust.rs
  - crates/pg-extract/src/lang_python.rs
  - crates/pg-extract/src/lang_schema.rs
  - crates/pg-extract/src/lang_polyglot.rs
---
# `E02-S02` — Code Def, Tiered `Variable`, SQL/Prisma `Table` & `Route`/`EnvVar` Extractors

## Acceptance Criteria (`Given / When / Then`)
1. **Given** TypeScript, Rust, and Python modules containing exported/module-level constants, environment lookups, route handlers, and block-local temporaries, **When** extraction runs with `include_local_variables: false`, **Then** `File`, `Module`, `Class`, `Function`, `Method`, `Route`, `EnvVar`, and tiered `Variable` bindings are emitted while ephemeral block-local variables are dropped.
2. **Given** `include_local_variables: true`, **When** extraction runs on a function containing local variables, **Then** block-local `Variable` nodes are retained with `tier: "local"`.
3. **Given** SQL DDL/DML (`CREATE TABLE`, `SELECT`/`JOIN`, `INSERT`/`UPDATE`/`DELETE`), Prisma `model` definitions (including `@@map`), and embedded SQL queries inside code, **When** extraction runs, **Then** `Table` nodes and `READS_TABLE` / `WRITES` references are emitted accurately.
