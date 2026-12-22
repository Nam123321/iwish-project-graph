---
name: console
version: "2.14.0"
category: operations
aliases:
  - hub
description: "Manages and launches the local HTML Control Plane on a collision-free port and returns the browser URL. Use when launching Control Plane from chat. For architecture or UI simulators use viz-spec or preview-fe."
use_when:
  - "User triggers `/console` or asks to open, inspect, or stop the project I-Wish Control Plane from chat without switching to a terminal"
  - "Retrieving the authenticated loopback URL (`http://127.0.0.1:<port>/#token=...`) for the active workspace"
do_not_use_when:
  - "Generating or viewing product architecture or design HTML workbenches (use `viz-spec` or `preview-fe`)"
  - "Syncing 8-Hub SSOT Markdown specifications (use `sync-hub`)"
provides_contracts:
  - state:.iwish/state/console-snapshot.html
outputs:
  - chat:console-url
consumes_contracts:
  - file:iwish.config.yaml
default_tools:
  - "Plane B Control Plane CLI: `iwish console start`, `iwish console status`, `iwish console stop`, `iwish console export`"
references:
  - references/console-lifecycle.md
---

# `console` — Chat-Native Local Control Plane Launcher

## 1. Zero-Collision Port & Non-Blocking Launch
Launch or reuse the project-scoped Control Plane daemon via Plane B without blocking the agent session:
1. **Default (`/console` or `start`):** Run `iwish console start` (or `iwish console start --open` when the user asks to auto-open the browser) and reply with the returned `console_url`, `port`, `pid`, and stop command.
2. **Status (`/console status`):** Run `iwish console status` and report `RUNNING` / `STOPPED`, `port`, and `console_url`.
3. **Stop (`/console stop`):** Run `iwish console stop` to terminate the background process and release the leased port in `.iwish/state/ports.json` and `~/.iwish/global-ports.json`.
4. **Offline Snapshot (`/console export`):** Run `iwish console export` when the user wants a read-only `.iwish/state/console-snapshot.html` file.

## 2. Guardrails & Zero-Copy Multi-Worktree Config
- Never expose secrets or hardcode ports; `PortManager` guarantees unique loopback ports across concurrent I-Wish projects, and Console persists shared settings directly under `<git-common-dir>/iwish/` (including `local-config.yaml` and `console-server.json`) so linked worktrees observe updates instantly without file mirroring.
- See [Console Lifecycle & Port Isolation](references/console-lifecycle.md).
