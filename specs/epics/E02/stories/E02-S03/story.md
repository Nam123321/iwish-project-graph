---
id: E02-S03
epic: E02
title: "Universal Markdown Section/MENTIONS, ADR/SUPERSEDES & Config Annotations"
status: completed
fr_refs: ["FR-02", "FR-08"]
wcs: 4
target_files:
  - crates/pg-extract/src/lang_markdown.rs
  - crates/pg-extract/src/annotations.rs
---
# `E02-S03` — Universal Markdown `Section`/`MENTIONS`, `ADR`/`SUPERSEDES` & Config Annotations

## Acceptance Criteria (`Given / When / Then`)
1. **Given** Markdown documentation containing headings, inline code spans, and relative file links, **When** `MarkdownExtractor` parses the file, **Then** `Section` nodes and `MENTIONS` references to matching code/table/file symbols are emitted with secret/home-path redaction.
2. **Given** MADR or Nygard ADR documents (`adr/` directories or `Status`/`Context`/`Decision` headings) declaring `Supersedes: ...`, **When** `MarkdownExtractor` and Pass 2 resolve the workspace, **Then** `ADR` nodes and `SUPERSEDES` edges link superseding and superseded ADRs cleanly.
3. **Given** `ProjectGraphConfig.annotations` rules (e.g., `jira`, `rfc`), **When** `extract_annotations` scans source and doc files, **Then** matched tags persist via `GraphWriter::upsert_annotations` bound to the narrowest enclosing or immediately following symbol `target_qn`.
