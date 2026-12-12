---
id: "lib:playbook-initial"
kind: "playbook"
title: "iwish-project-graph Reference Artifact"
status: "ACTIVE"
tags: ["library", "reference", "ssot"]
applies_when: "Consulting reference library prior to external search"
source_uri: "internal"
evaluated_at: "2026-12-12"
ttl_days: 365
---
# 📖 Operational & Tool Playbook: iwish-project-graph Reference Artifact (`[@lib:playbook-initial]`)

## 1. Trigger Conditions & Prerequisites
Valid `iwish.config.yaml` and initialized `.iwish/` state directory.

## 2. Step-by-Step Execution & Verification Commands
1. Run `iwish sync`; 2. Run `iwish gate`; 3. Inspect `.iwish/receipts/`.

## 3. Rollback & Recovery Procedure
1. Revert offending commit/deployment; 2. Run `iwish sync` and `iwish gate` to verify baseline integrity.
