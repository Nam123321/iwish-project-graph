---
upstream_package: "rea-agents"
upstream_version: "6.9.0"
upstream_tag: "rea-agents-6.9.0"
upstream_tag_commit: "d74549e495c58eb4a560279fd9f05508401ea0a0"
upstream_head_commit: "52b3358f7e9abb8d2655b0bc66ed35c5fc539842"
upstream_repo: "https://github.com/morluto/rea"
upstream_skill_version: "62"
---

# Reference: `rea 6.9.0` Capabilities, MCP Tool Families, AgentEnv Workflows & Contract Invariants

## 1. What's New in `rea-agents 6.9.0` (Synced Capabilities)
1. **Shipped Standalone Bundles, Game Containers, Firmware & NTFS Acquisitions:**
   - **Standalone Executables:** Static inventory and caller-selected extraction for `.NET` single-file bundles, `Bun --compile` standalone executables, `Deno compile` virtual filesystems, `Node SEA`, `PyInstaller` CArchives, and `CPython 3.7–3.15` `.pyc` headers (`inspect_python_pyc`).
   - **Application & Game Containers:** Bounded reader support for `UnityFS` bundles (rejecting undersized/appended out-of-bounds declarations), `Godot 2/3/4` `.pck` archives, WeChat `.wxapkg` mini-programs, Zstandard ZIP members, classic `iNES` ROM regions, and non-executing `V8` code-cache / Electron `cachedData` header & custom URL protocol inspection.
   - **Embedded Firmware Regions:** Built-in container-preserving inspection and extraction across Intel `HEX`, Motorola `S-record`, U-Boot `uImage` / `FIT`, `ESP` app & flash images, `UF2`, and `DfuSe` alongside Linux `Binwalk`/`Unblob` (`inspect_firmware_regions`, `extract_firmware`).
   - **Offline Filesystems & Databases:** Offline `NTFS` MFT record + paired `USN` journal inventory (preserving extension-attribute ownership and journal-version coverage), fixed local `ReFS` + `NTFS` private runtime ACL/snapshot checks, and quiescent `SQLite` + sibling WAL inspection (`inspect_sqlite_database` with explicit `row_offset`, `next_row_offset`, `order`, and `truncated`).
2. **Offline API Contracts, Browser Traces & Static-vs-Runtime Diffing:**
   - **`inspect_api_contract`:** Target-free local OpenAPI `3.0/3.1/3.2` and GraphQL SDL (`format: "graphql-sdl"`, optional `operations_path`) inventory with paged `api-contract` and `graphql-contract` views; pairs with JavaScript route inventory to diff static client routes against captured HAR traffic.
   - **Offline Playwright v10 & QUIC `qlog`:** `inspect_playwright_trace` imports saved Playwright v10 `.zip` traces offline without launching a browser or fetching URLs; `inspect_web_network_capture` decodes HAR, Fiddler `.saz`, `mitmproxy`, and `aioquic` `qlog` 0.3 with heap-safe string decoding (`REA_CAPTURE_DECODER_OLD_GENERATION_MIB`).
3. **Web & Linux Desktop AgentEnv Synthesis (`6.9.0`):**
   - **Web RL/Eval Environments:** Project retained HAR or `capture_browser_scenario` Evidence through `inspect_analysis_view` (`environment-manifest`, `environment-state`, `environment-coverage`) and export runnable `AgentEnv` bundles (`rea environment-build` / `export_environment_bundle`) supporting verified write plans, variable member sets, sorted creates, toggles, and `method-replay` for safe non-GET reads (withholding unanchored clock writes as `served: false, reason: "unknown-clock"`).
   - **Linux Desktop Build Computers (`start_build_computer`):** Install Linux desktop apps from SHA-256-pinned AppImages or archives with isolated build secrets, select seed/end checkpoints, open seed documents at launch, author multiple tasks from one capture, draft assertions over gzip/XML desktop documents, evaluate unreadable UI state via headless checks or screen judge, and witness exported tasks in a fresh computer.
4. **Native, Mobile & Provider Enhancements:**
   - **Native Static & Deep Providers:** `inspect_binary_hardening` (ELF/PE/Mach-O + per-slice Mach-O encryption), `inspect_native_initializers`, `inspect_elf_unwind_ranges`, `inspect_go_binary` (`include_string_literals`), `inspect_apple_ips` joined to Mach-O slices, Linux core-dump & kernel `CONFIG_*` inspection (`inspect_kernel_build_config`), reusable Ghidra Program checkpoints + Windows P0 DOS `MZ` + RISC-V `ilp32` admission, independent Kuna/directory decompile retries, and native `.appex`/`.xpc`/`.framework` bundle opening.
   - **Android & Managed:** R8 mapping application, Android manifest component inventory, static DEX-to-JNI candidate linking (`inspect_android_jni_bindings`), external DEX caller tracing, `adb` wireless mDNS TCP classification, IL2CPP v108 header/string retention, and `inspect_managed_members` `signature_resolution: "type-names-v2"`.
5. **Post-`6.9.0` Upstream Delta (`52b3358f7e9a`, `2026-11-30` Sync):**
   - **One-Off CLI Without MCP (`#14973`):** Supports direct one-off CLI invocations without spinning up a persistent MCP server, plus companion design/optimization workflows (`rea-analysis-optimization`, `rea-tool-design`).
   - **Mach-O, Android OTA & `.pyc` Safety:** Mach-O chained-fixups decoding (`#15147`), Android OTA payload inspection (`#15113`), and explicit `.pyc` bytecode budget limits (`#14386`) preventing unbounded recursion/memory amplification on adversarial bytecode.

---

## 2. Context-Lean MCP Tool Families & Schema Profiles (`rea 6.9.0`)
When connecting `rea` over MCP (`npx rea-agents setup` or manual stdio registration — note `rea mcp add --command` accepts local stdio launchers only in `6.9.0`), keep context overhead minimal:

- **Schema Profiles:**
  - `REA_MCP_INPUT_SCHEMA_PROFILE`: defaults to `compact` (set `full` only when nested input validation prose is required).
  - `REA_MCP_OUTPUT_SCHEMA_PROFILE`: `full` (default), `compact` (bounds each advertised output schema to `4,096` bytes for clients with tight `tools/list` or 1 MiB SSE frame limits), or `off`. Server-side canonical validation remains active in all modes.
  - `REA_MCP_MAX_INPUT_ELEMENTS`: defaults to `1,024` combined inline array elements/object members per MCP call; prefer `{kind: "retained-evidence", evidence_id}` or file inputs rather than huge inline arrays.
- **Scoped Tool Families (`REA_MCP_TOOL_FAMILIES` / `rea setup --tool-families`):**
  - Always include `session` when opening binaries, managing Evidence bundles, or tracking unknowns (`open_binary`, `binary_session`, `get_evidence_bundle`, `export_evidence_bundle`, `record_unknown`), and include `application` when paging retained summaries via `inspect_analysis_view` or updating runtime settings (`update_analysis_settings`).
  - Recommended minimal scopes:
    - *Native known-function analysis:* `session,enhanced,application` (+ `direct` for procedure search/assembly)
    - *Native macOS/iOS bundle:* `native,artifact,session`
    - *Electron / Web JS app:* `browser,electron,application,javascript-runtime,session`
    - *Android APK/JNI:* `android,adb,apktool,session` (+ `flutter` / `jeb` / `frida` when needed)
    - *Firmware extraction:* `firmware,session,direct`
    - *Managed `.NET`:* `managed,session`

---

## 3. Critical `rea 6.9.0` Contract & Recovery Invariants
1. **Unavailable vs. Empty Views:** Unavailable native/BEAM/Go/Rust collections return `items.rows: null`, `coverage.status: "unavailable"`, `coverage.total: null`, `coverage.exhausted: false` (whereas an observed empty table returns `rows: []`). Never treat `unavailable` as proof of absence.
2. **Decompile & Function Comparison Statuses:**
   - `batch_decompile` reports null pseudocode as `items[].status: "unavailable", reason: "no_pseudocode"` (distinct from `status: "error", reason: "unreadable_output"`).
   - `analyze_function` / `trace_native_values` always populate `native_value_flow.limitations` (empty Ghidra high-p-code `LOAD`/`STORE` effects do not prove absence of memory access; Ghidra unmapped in-memory addresses report `not-in-listing`).
   - `compare_functions` supports `function_match.method: "same-entry"` (renamed procedure with identical authenticated entry/slice commitment) and `"same-evidence"`.
   - CLI bundle comparison is `rea compare` (replacing legacy `rea compare-bundles`; MCP `compare_bundles` is unchanged), and Cutter uses `--json-output=true/false`.
3. **Settings, Formats & Lifecycle Cleanup:**
   - Runtime settings responses use `update_mode` (`runtime | restart | parameter`) and `pending_restart`.
   - When binary/arbitrary strings may contain NUL bytes or unpaired UTF-16 surrogates, always request `--format json` or `--format yaml` (Markdown/CSV/TSV/TOON reject unpaired surrogates with `invalid_request`).
   - Process/desktop mixed batches keep physical/provider failures primary and surface `details.secondary_failures` / `cleanup_incomplete`; follow reported cleanup recovery rather than retrying blindly.
   - `close_binary` releases the decompiler session while retaining investigation Evidence in memory; call `reset_investigation` (with optional `save_path`) to checkpoint and clear session state.
4. **Standalone-First Parity & Runtime Attach Consent:**
   - When optional providers (`Ghidra`, `Frida`, `jadx`, `Binwalk`) or MCP servers are absent, log `degraded_inputs`, fall back to built-in target-free static inspectors (`file`, `strings`, `nm`, `otool`, `objdump`, `readelf`, `unzip`, `node`, `python3`), and record remaining gaps as `unk_*`.
   - Before attaching dynamic instrumentation (`Frida`/`GDB`/`LLDB`, `observe_native_calls`, or `capture_process_scenario`), always confirm operator authorization and target PID/scope via `Unified Inline Ask`.
