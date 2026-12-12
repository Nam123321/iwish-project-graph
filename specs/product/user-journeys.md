---
id: "spoke:user-journeys"
type: "spoke"
hub: "PRODUCT.md"
status: "ACTIVE"
summary: "End-to-End Multi-Portal User Journeys, Happy Paths & Failure/Recovery Branches"
applies_when: "Designing multi-step user flows, onboarding, error recovery, or verifying 100% active-portal journey parity"
tags: ["journeys", "flows", "ux", "personas", "recovery"]
links_to:
  - "[@hub:PRODUCT]"
  - "[@spoke:personas]"
  - "[@spoke:prd-and-functional-reqs]"
---
# 🛤️ End-to-End User Journeys (`[@spoke:user-journeys]`)

> **Active-Portal & Recovery Branch Invariant:** Every portal declared in `iwish.config.yaml` (`project.portals`) MUST own `>= 1` `[@journey:*]` mapped to `>= 1` `[@persona:*]` and `>= 1` `[@fr:*]`, documenting **both** a complete Happy Path (within `patience_budget_clicks`) **and** a concrete Failure / Edge-Case Recovery Branch (preserving user draft state).

## 1. Core Multi-Portal Journey Map (`[@journey:*]`)
1. **Initialize & Discover:** Run `iwish init` and `iwish sync` to index all 8 hubs.
2. **Plan & Verify:** Draft story slice specs, run `simulate-user` and `/party-mode`, and verify with `iwish gate`.

## 2. Failure & Edge-Case Recovery Flows (Mandatory Per Journey)
- On validation or gate failure, inspect `.iwish/receipts/` and run targeted remediation before retry.
