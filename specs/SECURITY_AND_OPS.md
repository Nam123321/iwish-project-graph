---
id: "HUB-SECURITY_AND_OPS"
type: "core-hub"
status: "ACTIVE"
summary: "Security Guardrails, Path Jail, Secret Redaction, IDPI Firewall, `--read-only` PEP & Supply-Chain Policy"
applies_when: "Configuring path sandboxes, secret redaction, MCP PEP, watchdog lifecycle, or license/dependency compliance"
tags: ["security", "ops", "path-jail", "idpi", "redaction", "mcp", "license"]
---
# SECURITY_AND_OPS.md — Security, Isolation & Operations Hub

> **Index Shard:** `specs/_index/security.yaml` | **Updated:** `2026-12-08`

---

## 1. Threat Model & Trust Boundaries

1. **Untrusted Repository Content (IDPI / Tool Poisoning):** Source comments, docstrings, Markdown headings, and foreign-session Vault capsules come from potentially untrusted inputs and MUST NEVER emit executable instructions. All MCP and CLI payloads returning raw text/comments wrap content with explicit untrusted-data provenance markers and enforce `<= 5,000`-char inline caps.
2. **Workstation Secret & Path Hygiene:** Any snippet, docstring, or Vault capsule persisted or returned undergoes regex + Shannon-entropy secret scrubbing (`Authorization`, `Cookie`, bearer keys, JWTs, PEM blocks, local `$HOME` usernames). `.env*`, `*.pem`, `*.key`, `*.p12`, `*credentials*`, `*secret*` are strictly excluded from graph AST/FTS indexing and surfaced only as coverage skip notes.
3. **Filesystem Sandbox (`cap-std` Path Jail):** All `repo_path`, `rel_path`, and `vault` file resolutions are canonicalized against `project_root` / `<git_common_dir>`; symlink escapes and `..` traversal fail closed with exit code `4`.

---

## 2. Clean-Room Storage & Concurrency Operations

- **`$HOME` Isolation (`PG_CACHE_DIR` / `PG_VAULT_DIR`):** 100% of DB caches, delta overlays, and lock files live inside explicit `PG_CACHE_DIR` or `<git_common_dir>/project-graph/`; running `project-graph` inside clean-room CI or subagent sandboxes creates **`0` stray files in `$HOME`**.
- **Read-Only Capability Enforcement (`--read-only`):** Launching `pg mcp --read-only` enables Policy Enforcement Point (PEP) filtering so mutating tools (`pg_index`, `pg_vault_publish`, `pg_ingest`) are omitted/rejected fail-closed with JSON-RPC `-32003`. Intended for `auditor` and `scout` subagents.
- **Orphan & Deadlock Prevention:** STDIO MCP runs a parent-liveness watchdog (`500 ms` ppid/handle check) so terminated IDE clients never leave orphan processes pinning WAL locks (`#914`). Base snapshots seal cleanly back to `DELETE` mode.
- **Prohibited Ports & Network Policy:** `iwish-project-graph` binds **0 TCP/HTTP ports** (`STDIO` MCP only) and never phones home (`0` update-check HTTP calls in shipped binary).

---

## 3. Supply-Chain & Dependency License Policy

- **Project License:** `MIT` (matching both `codegraph-rust` and `codebase-memory-mcp` upstream ecosystems).
- **Crate Admission:** Require permissive SPDX licenses (`MIT`, `Apache-2.0`, `BSD-2/3-Clause`, `ISC`, `MPL-2.0`, `Zlib`), locked `Cargo.lock`, deterministic builds, and zero `GPL`/`AGPL` Rust crate dependencies.
