---
id: E02-S01
epic: E02
title: "Core Extractor Registry & index_coverage Fault Tracker"
status: completed
fr_refs: ["FR-02"]
wcs: 4
target_files:
  - crates/pg-extract/src/lib.rs
  - crates/pg-extract/src/model.rs
  - crates/pg-extract/src/registry.rs
  - crates/pg-extract/src/lang_ts.rs
  - crates/pg-extract/src/lang_rust.rs
  - crates/pg-extract/src/lang_python.rs
  - crates/pg-extract/src/lang_schema.rs
  - crates/pg-extract/src/lang_markdown.rs
  - crates/pg-extract/src/lang_polyglot.rs
---
# `E02-S01` — Core Extractor Registry & `index_coverage` Fault Tracker

## Acceptance Criteria (`Given / When / Then`)
1. **Given** a polyglot repository containing TypeScript/TSX/JS/JSX, Rust, Python, SQL, Prisma, Markdown, Go, Java, C/C++, YAML, TOML, JSON, and Shell files, **When** `ExtractorRegistry::new` dispatches by extension, **Then** every supported language resolves offline to a static extractor with zero `dlopen` dependencies.
2. **Given** source files containing syntax errors (e.g., malformed TypeScript or Rust), **When** extraction runs via `oxc_parser` (`0.157.0`) and `syn` (`2.0.119`), **Then** extraction never panics and records `CoverageFault::ParsePartial` or `CoverageFault::ParseUnusable` into `index_coverage`.
3. **Given** an unreadable or non-UTF8 binary file, **When** `index_workspace` processes the workspace, **Then** the file is accounted for in `index_coverage` (`skipped_read` or `parse_unusable`) transparently.
