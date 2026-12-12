---
name: rea
version: "2.9.0"
category: reverse-engineering
description: "Extracts clean-room technical evidence from compiled binaries, Electron/JS bundles, mobile APKs, or captures into forensic report artifacts. Use when inspecting closed targets. For open catalogs use awesome-re; for repos use absorb-repo."
provides_contracts:
  - file:specs/research/re-and-prior-art-evidence.md
  - anchor:[@research:RE-01]
outputs:
  - specs/research/re-and-prior-art-evidence.md
templates:
  - templates/spokes/research/re-and-prior-art-evidence.template.md
---

# `rea` — Standalone Artifact, Binary & Runtime Reverse-Engineering Adapter (`rea-agents 6.9.0`)

## 1. Primary Goal, Clean-Room Firewall & Standalone-First Parity
Extract verifiable behavioral facts (`ev_*`) and explicit unknowns (`unk_*`) from compiled binaries, standalone desktop/mobile/game bundles, firmware images, WebAssembly/EVM modules, offline databases/filesystems, and runtime captures into `specs/research/re-and-prior-art-evidence.md` (`[@spoke:re-and-prior-art-evidence]`, `[@research:RE-01]`) via `rea-agents 6.9.0`—staging unpacked scratch slices strictly inside `.iwish/state/scratch/re-probe-<slug>/`.
- **Clean-Room Specification Firewall & Standalone-First Parity:** Emit abstract wire protocols, message schemas, endpoint contracts, and state machines ONLY (never copy decompiled pseudocode or proprietary source-map code into `specs/` or `src/`). When optional deep RE providers (`Ghidra`, `Frida`, `jadx`, `Binwalk`) or `rea` MCP servers are absent, log `degraded_inputs`, fall back to built-in read-only static inspectors (`file`, `strings`, `nm`, `otool`, `objdump`, `readelf`, `unzip`), and record gaps as `unk_*` without auto-installing heavy toolchains.

## 2. Mandatory Pre-RE Gates & Source-Repo Skip Guard
1. **Gate 0 (`OFFICIAL_API_PREFERRED`):** Verify first whether an official vendor API/SDK or official OSS repo covers `>= 80%` of the required capability; if yes, emit `OFFICIAL_API_PREFERRED` (`[@research:RE-01]`) and skip RE.
2. **Gate 1 (`/awesome-re` Prior-Art Invocation):** Run `python3 -B skills/awesome-re/scripts/sync_catalog.py --query "<target>" --json` before probing; stop redundant RE on `ADOPT_PRIOR_ART` (`-> absorb-repo`) and proceed only on `ESCALATE_TO_REA` with confirmed operator authorization (confirming ambiguous local targets or dynamic `Frida`/`GDB`/`LLDB` runtime attach with the user first).
3. **Raw Source-Repo Skip Guard (with `/absorb-repo` Hybrid JS/TS Exception):** Immediately stop `rea` on readable `.py`, `.ts`, `.rs`, `.go`, `.java`, or `.md` source repositories during general brownfield `/bootstrap` and delegate to `absorb-repo` or `how`. **Sole permitted exception:** when explicitly delegated by `/absorb-repo` in **Hybrid JS/TS Semantic Graph Mode** (`>= 25` JS/TS files or JS bundles `> 30KB`), invoke read-only `analyze_javascript_application`, `trace_application_feature`, and `compare_javascript_export_shapes` to extract static module/export graphs cleanly.

## 3. Target-First & Summary-First Protocol (`rea 6.9.0`)
1. **8-Family Routing & Coverage Discipline:**
   - Route across JS/Electron (`ASAR`, Bun/Deno/SEA, `.pyc`, V8 `cachedData`), Native (`Mach-O`/`ELF`/`PE`, Go/Rust, crash/kernel), Managed/Game/Storage (`.NET`, `IL2CPP`, `UnityFS`, Godot `.pck`, `SQLite`+WAL, `NTFS`), Mobile (`APK`/JNI), Firmware (`HEX`/`UF2`/`uImage`), `WASM`/`EVM`, Captures (`HAR`/`.saz`/`qlog`/Playwright/`PCAP`), and `AgentEnv`.
   - Query `detail: "summary"` first and page slices via `inspect_analysis_view` (`parent_evidence_id`, `{kind: "retained-evidence", evidence_id}`), treating `coverage.status: "unavailable"` (`items.rows: null`) or `reason: "no_pseudocode"` as explicit `unk_*` rather than proof of absence.
2. **Evidence Provenance, Redaction & Catalog Enrichment:**
   - Record every verified claim with `ev_*` ID, artifact SHA-256 prefix, and exact symbol/offset/ordinal pointer while redacting all `Authorization`, `Cookie`, bearer tokens, and private PTY echoes.
   - Register reusable new clean-room protocol discoveries into `entries.personal.json` via `sync_catalog.py --add-personal-json`, then close active native sessions (`close_binary` / `reset_investigation`).

## 4. References
- [Target-First Artifact Routing, Safe Probes, `ev_*`/`unk_*` Ledger & Clean-Room Firewall (`rea 6.9.0`)](references/target-routing-and-evidence.md)
- [`rea 6.9.0` Capabilities, MCP Tool Families, AgentEnv Workflows & Contract Invariants](references/rea-6-9-capabilities-and-contracts.md)
