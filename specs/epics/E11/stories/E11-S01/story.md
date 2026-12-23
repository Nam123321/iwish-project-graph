---
id: E11-S01
epic: E11
title: "Hardened Redaction Gate (5-Bypass Closure), Write-Time Cap & 0600 Export Policy"
status: completed
fr_refs: ["FR-19"]
wcs: 3
target_files:
  - crates/pg-core/src/redact.rs
  - crates/pg-core/tests/core_invariants.rs
  - crates/pg-vault/src/layer1.rs
  - crates/pg-vault/tests/vault_invariants.rs
---
# `E11-S01` — Hardened Redaction Gate (5-Bypass Closure), Write-Time Cap & `0600` Export Policy

## 1. Context & Contract Delta
Establishes the mandatory `G-REDACT` security gate before any portable vault file can leave `.git/`. Closes all 5 verified bypass classes in `crates/pg-core/src/redact.rs` and enforces write-time truncation plus restrictive `0600` permissions on exported capsule files.

## 2. Acceptance Criteria (`Given / When / Then`)
1. **Given** text containing URL credentials (`https://user:pass@host`), Base64 tokens containing `/` (`>= 24` chars), JSON/YAML/KV secrets (`password`, `client_secret`, `webhook_secret`, `api_key`, multi-line env), provider tokens (`glpat-`, `xoxb-`, `rk_live_`, `Authorization: Basic ...`), emails/private IPs (RFC1918/Tailscale), or raw `.env` `KEY=VALUE` lines, **When** `redact_secrets_and_paths` executes, **Then** every secret/PII value is redacted while legitimate SHA-256 / Git commit SHAs and normal code symbols remain intact.
2. **Given** an oversized session summary or body exceeding the distilled write-time cap (`8,000` chars), **When** `publish_session_capsule` writes to disk, **Then** content is truncated deterministically at write time with a `truncated: true` marker in frontmatter (not only at read time).
3. **Given** a portable capsule written to disk on Unix, **When** export succeeds, **Then** file permissions are set to `0600` (`rw-------`) and symlinks/hardlinks are rejected fail-closed.
4. **Given** red-team fixture tests covering all 5 bypass classes, **When** `cargo test -p pg-core -p pg-vault` runs, **Then** 0 sensitive fixtures leak in redacted output or written Markdown files.
