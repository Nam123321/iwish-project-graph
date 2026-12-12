---
id: "ae-round:AE-R01"
type: "ae-round"
hub: "ARCHITECTURE.md"
status: "ACTIVE"
summary: "Adversarial Exploration Round (AE-R01): Multi-Agent Socratic Stress-Test before locking ADRs/FRs"
applies_when: "Resolving high-uncertainty architectural or product trade-offs prior to ADR/FR promotion"
tags: ["ae-round", "adversarial", "debate", "trade-offs"]
promoted_to:
  - "[@adr:ADR-001]"
---
# ⚡ Adversarial Exploration Round `AE-R01`: Initial Architecture & Scope Elicitation

> **Role vs. ADR/TDR:** An AE-Round (`AE-R*`) is the **pre-decision Socratic stress-test** where opposing hypotheses are debated and red-teamed. Once resolved, winning decisions MUST be promoted to `[@adr:*]` or `[@fr:*]` (`G-DECISION-PROMOTION`).

## 1. Contested Question & Failure Hypotheses
How should context discovery and machine integrity hashes be separated?

## 2. Multi-Perspective Red-Team Debate
| Perspective / Persona | Core Argument & Evidence | Identified Blind Spot |
| :--- | :--- | :--- |
| Architect | Proposes separating `specs/index.yaml` from `.iwish/state/sync-lock.json` | Adopted |

## 3. Resolution & Promoted Decisions (`promoted_to`)
- **Winning Resolution:** Use `specs/index.yaml` for agent discovery and `.iwish/state/sync-lock.json` for SHA-256 locks.
- **Promoted Anchors:** `[@adr:ADR-001]`
