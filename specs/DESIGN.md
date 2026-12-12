---
id: "HUB-DESIGN"
type: "core-hub"
status: "ACTIVE"
summary: "Chromeless CLI & Machine-First JSON/Mermaid/DOT UX Contract (Zero Embedded UI)"
applies_when: "Designing CLI subcommands, JSON envelopes, staleness signals, or headless export formats"
tags: ["design", "cli", "chromeless", "ux", "export", "mermaid", "ir"]
---
# DESIGN.md — Chromeless CLI & Structured Output Ergonomics

> **Index Shard:** `specs/_index/design.yaml` | **Updated:** `2026-12-08`

---

## 1. Headless Surface Philosophy (`portal_mode: chromeless`)

Per `[@adr:ADR-01]`, `iwish-project-graph` delivers **zero HTML/WebGL UI**. Every user and AI agent interaction occurs via clean stdout/JSON (`pg` / `project-graph`) or 10 concise STDIO MCP tools:
- **Deterministic Exit Codes:** `0` = OK, `2` = invalid arguments/flag, `3` = stale or unindexed project (when `--strict` set), `4` = path-jail / sandbox violation, `5` = write-lock / read-only PEP rejection.
- **Explicit Staleness & Coverage Transparency:** Every query response includes `staleness: { changed_on_disk, stale_files_count }` and `coverage_summary: { parse_partial, skipped }` (`never silent fabrication`).
- **Visual Handoff Formats (`pg export`):** Emits compact, valid `Canonical Graph JSON IR v1` (`<= 150` nodes per default slice), `Mermaid` flow/sequence snippets, and `Graphviz DOT` for consumption by host UI renderers or agent chat.
