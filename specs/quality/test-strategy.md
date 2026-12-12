---
id: "spoke:test-strategy"
type: "spoke"
hub: "QUALITY_AND_RELEASE.md"
status: "ACTIVE"
summary: "Stack-Synced Verification Pyramid (UT, IT/RLS, Contract, Live E2E, User Simulation) & Zero-Mock Domain Testing Rules"
applies_when: "Planning story verification (`impl-plan.md`), running stack-synced tests (`iwish.config.yaml`), or auditing behavioral coverage"
tags: ["quality", "testing", "tdd", "rls", "e2e", "simulation"]
links_to:
  - "[@hub:QUALITY]"
  - "[@spoke:quality-gates]"
---
# 🧪 Test Strategy & Stack-Synced Verification Pyramid (`[@spoke:test-strategy]`)

> **Stack-Synced Command Invariant:** Canonical test and build commands MUST stay `1:1` synchronized with `iwish.config.yaml` (`commands.test`: `cargo test --workspace` | `commands.build`: `cargo build --release` | Stack: `Rust 1.82+, SQLite WAL + FTS5, Tree-sitter, MCP 2026 (STDIO)`). Never hardcode foreign package-manager commands that contradict `iwish.config.yaml`.

## 1. 5-Layer Product Verification Pyramid
| Layer | Verification Scope | Canonical Runner (`iwish.config.yaml`) | Isolation & Anti-Mocking Invariant |
| :--- | :--- | :--- | :--- |
| **1. Unit (`UT`)** | Pure domain state machines, validators, pricing/quota math, parser edge bounds | `cargo test --workspace` | Deterministic clock/UUID injection; **never mock the unit under test or swallow exceptions** |
| **2. Integration & Tenant RLS (`IT`)** | Real DB transactions, fail-closed `tenant_id` RLS cross-tenant isolation (`Tenant A` vs `Tenant B`), outbox/queue idempotency | `cargo test --workspace` | Ephemeral/transactional real database fixtures; mocking ORM/SQL away in `IT` is prohibited |
| **3. API & Schema Contract** | Request/Response DTO parity, `400/401/403/404/409/422/429` error envelopes, SDK route alignment | `cargo test --workspace` + `cargo build --release` | Strict schema validation at HTTP/RPC boundary |
| **4. Live-Origin E2E** | Critical multi-portal user journeys (`cli` (`AppShell`), `mcp` (`AppShell`)) across happy path & failure recovery | Isolated dynamic-port dev server + browser runner | Live `http://127.0.0.1:<allocated_port>` origin only (zero static `file:` HTML mocks) |
| **5. Multi-Persona Simulation** | Cognitive load, patience budget, 5 UI states x viewports, WCAG 2.1 AA (`G-SIM-REQUIRED`) | `/simulate-user` (`READ_ONLY_SCOUT` verifier) | Independent `>= 3` persona walkthrough before UI release |

## 2. TDD Red-Green-Refactor & Live-Origin Grounding Rules
- Follow Red-Green-Refactor loop for all feature slices.
- Never hardcode project constants or machine-specific paths in tests or specs.
- **1:1 AC & FMEA Traceability:** Every Story Acceptance Criterion (`AC-*`) and every high-risk FMEA row (`RPN >= 120`) MUST map to `>= 1` executable `UT`, `IT`, or `E2E` test ID.
- **Cross-Tenant Negative Test Mandate:** Every multi-tenant endpoint or repository MUST include an automated negative `IT` test proving `Tenant B` receives `403`/`404` (`0` rows mutated/leaked) when targeting `Tenant A` resource IDs.
