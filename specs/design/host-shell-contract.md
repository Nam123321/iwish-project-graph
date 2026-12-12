---
id: "spoke:host-shell-contract"
type: "spoke"
hub: "DESIGN.md"
status: "ACTIVE"
summary: "Multi-Portal Host Shell Architecture, Navigation Chrome, Slot Mounting & State Preservation"
applies_when: "Mounting feature screens into portals, managing shell slots, drawers, or topbars"
tags: ["design", "shell", "portals", "navigation", "slots"]
links_to:
  - "[@hub:DESIGN]"
  - "[@spoke:layout-and-responsive]"
---
# 🖼️ Portal Host Shell Contract (`[@spoke:host-shell-contract]`)

## 1. Portal Shell Inventory & Mounting Modes
| Portal ID | Portal Title | Shell Mode (`shelled | chromeless | public`) | Shell Wrapper | Router Entry |
| :--- | :--- | :---: | :--- | :--- |
| `cli` | Self-Contained CLI (`project-graph index|query|trace|impact|vault|compare|export|mcp`) | `chromeless` | `AppShell` | `crates/pg-cli/src/main.rs` |
| `mcp` | 2026 Headless MCP Server (`STDIO` Only Default) | `chromeless` | `AppShell` | `crates/pg-mcp/src/server.rs` |

## 2. Host Shell Slot & Chrome Invariants
- Every sheltered route mounts inside its declared Portal Host Shell without duplicating global navigation chrome.
- URL search parameters and drawer states remain synchronized across route transitions.
