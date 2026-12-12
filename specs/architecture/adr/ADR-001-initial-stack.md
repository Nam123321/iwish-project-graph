---
id: "adr:ADR-001"
type: "adr"
hub: "ARCHITECTURE.md"
status: "ACTIVE"
summary: "Initial Architecture & Colocation Baseline"
applies_when: "Consulting reference library prior to external search"
tags: ["adr", "architecture", "decision"]
links_to:
  - "[@hub:ARCHITECTURE]"
---
# `[@adr:ADR-001]`: Initial Architecture & Colocation Baseline

- **Status:** `ACTIVE` (`DRAFT | ACTIVE | SUPERSEDED`)
- **Date:** `2026-12-12`
- **Derived From:** `[@hub:ARCHITECTURE]`

## 1. Context & Problem Statement
Establish modular boundaries and SSOT synchronization for `iwish-project-graph`.

## 2. Considered Options & Trade-Offs
1. Monolithic unindexed docs; 2. Sharded `specs/index.yaml` + colocation micro-routers.

## 3. Decision & Quantitative Upgrade / Rollback Triggers
Adopt sharded `specs/index.yaml` + `.iwish/state/sync-lock.json` and feature colocation.

## 4. Consequences & Enforcement Gate
Zero sha256 noise in agent context; deterministic 2-axis SSOT verification.
