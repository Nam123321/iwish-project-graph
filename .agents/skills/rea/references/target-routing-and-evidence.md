---
upstream_package: "rea-agents"
upstream_version: "6.9.0"
upstream_tag: "rea-agents-6.9.0"
upstream_tag_commit: "d74549e495c58eb4a560279fd9f05508401ea0a0"
upstream_head_commit: "52b3358f7e9abb8d2655b0bc66ed35c5fc539842"
upstream_repo: "https://github.com/morluto/rea"
upstream_skill_version: "62"
license: "MIT"
---

# Reference: Target-First Artifact Routing, Safe Probes, `ev_*`/`unk_*` Ledger & Clean-Room Firewall (`rea 6.9.0`)

## 1. Mandatory 2-Step Pre-RE Gate, Source-Repo Skip Guard & Tool Safety Policy
- **Gate 0 (`OFFICIAL_API_PREFERRED`):** Before inspecting any binary, bundle, or runtime, verify whether an Official API/SDK or official OSS repository (`tech-solution-research` / primary vendor docs) covers `>= 80%` of the needed capability. If yes, emit `OFFICIAL_API_PREFERRED` and skip RE immediately.
- **Gate 1 (Mandatory `/awesome-re` Prior-Art Invocation):** Unless an `/awesome-re` prior-art check already ran in the current session/workflow, MUST invoke `/awesome-re` (`python3 -B skills/awesome-re/scripts/sync_catalog.py --query "<target>" --json` + 4-Axis Prior-Art Triage across `entries.canonical.json` (`17,681` projects) and `entries.personal.json`) BEFORE starting any RE probes:
  - When `/awesome-re` returns **`ADOPT_PRIOR_ART`**, STOP redundant RE and present **`Unified Inline Ask`** offering `(Recommended)` adopt the prior-art via `absorb-repo` (skip `/rea`), vs user override for an explicit unmet delta gap, vs `"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt"` / `"Pause so I can read the detailed file first"`, vs `"Manual Input"`.
  - Only proceed to the 8-family RE routing matrix below upon **`ESCALATE_TO_REA`** + verified operator authorization (and trigger `Unified Inline Ask` if target selection is ambiguous like `"my app"`, or before dynamic runtime attach `Frida`/`GDB`/`LLDB`).
- **Skip Source Trees (`-> absorb-repo`):** Inspect file extensions and manifest first. When the supplied path is a readable source repository (`.py`, `.ts`, `.tsx`, `.js` source tree with `src/`, `.go`, `.rs`, `.java`, `.md`), immediately exit `rea` and delegate to **`absorb-repo`**.
- **Never Auto-Install Heavy RE Suites (Standalone-First Parity):** Use connected `rea` MCP tools (`rea-agents 6.9.0`), existing `rea` CLI, or pre-installed host inspection utilities (`file`, `strings`, `nm`, `otool`, `objdump`, `readelf`, `unzip`, `node`, `python3`, plus pre-existing `Hopper`, `Ghidra`, `IDA`, `Kuna`, `jadx`, `apktool`, `WABT`, `tshark`, `sigrok-cli`, `Binwalk`/`Unblob` when already configured). Never run package managers or remote installers autonomously, and never use unauthorized/unlicensed copies of commercial decompilers (`IDA Pro`, `Hopper`, `JEB`). Under Standalone-First Parity, if optional deep providers or local catalogs are absent, log `degraded_inputs`, continue with target-free built-in static inspectors, and track residual gaps as `unk_*`.

---

## 2. Target-First Routing Matrix (`rea 6.9.0` — 8 Artifact Families)

| Target Family | Detection Signals | Primary `rea 6.9.0` MCP / CLI Route & Host Fallback | Key Behavioral Signals Extracted |
| :--- | :--- | :--- | :--- |
| **1. JS / Electron / Standalone Bundles & V8 Cache** | `*.asar`, Electron `.app`/install dir, Vite/Webpack bundles, Bun `--compile`, Deno `deno compile`, Node SEA, PyInstaller, CPython `3.7–3.15` `.pyc`, `.wxapkg`, V8 `cachedData` | `analyze_javascript_application` (`detail: "summary"` -> `inspect_analysis_view`), `trace_application_feature`, `trace_javascript_semantics` (`influences` edges), `inspect_electron_fuses`, `audit_release_exposure`, `open_binary` + `inspect_artifact` (Bun/Deno/PyInstaller/UnityFS/Godot PCK/wxapkg), `inspect_python_pyc`; fallback `file`/`strings`/Python ASAR reader | Module/route inventory, `renderer_declarations`, Electron preload/IPC bridges, disabled inspect fuses, V8 code-cache header boundaries (without executing cache), embedded virtual FS inventories |
| **2. Native Binaries, Crash Dumps & Kernel Artifacts** | `Mach-O` (thin/universal, `.appex`/`.xpc`/`.framework`), `ELF32/64`, `PE32/PE32+`, `.lnk`, `.ips`, Linux `core`, `.ko`, `vmlinux`/`bzImage`, `.beam`, DOS `MZ`, RISC-V `ilp32` | Session: `open_binary` -> `analyze_function` (summary-first -> `parent_evidence_id`), `batch_decompile`, `trace_native_values`, `trace_feature`, `compare_functions` (`same-entry` / `same-evidence`); Target-free: `inspect_binary_hardening`, `inspect_native_initializers`, `inspect_elf_notes`, `inspect_elf_unwind_ranges`, `inspect_native_exports`, `inspect_pe_imports`, `inspect_pe_certificates`, `inspect_pe_load_config`, `inspect_pe_resources`, `inspect_windows_shortcut`, `inspect_go_binary` (`string_literals`), `inspect_rust_binary`, `inspect_gpu_code_objects`, `inspect_model_artifact` (`GGUF`/`safetensors`), `inspect_erlang_beam`, `inspect_apple_ips`, `inspect_recorded_crash`, `inspect_kernel_module`, `inspect_kernel_build_config` | PIE/NX/RELRO/CFG & per-slice Mach-O encryption, constructor/destructor tables, Go `(ptr,len)` strings & modules, Rust `cargo-auditable` crates, CUDA/HIP kernels, GGUF tensor declarations, call graphs & static value flow |
| **3. Managed `.NET`, Game Archives & Offline Storage** | `.NET` PE/CLI or single-file bundle, `.NET NativeAOT`, Unity `global-metadata.dat` (`v24..v39`/`v108`) & `UnityFS`, Godot `2/3/4` `.pck`, Zstd ZIP, `iNES`, `SQLite`+WAL, offline `NTFS` MFT/USN | `inspect_managed_artifact`, `inspect_managed_members` (`type-names-v2`), `inspect_native_load_image` (NativeAOT), `inspect_il2cpp_metadata` + `inspect_analysis_view`, `open_binary` + `inspect_artifact` (`.NET` single-file, `UnityFS`, Godot `.pck`, Zstd ZIP, `iNES`), `inspect_sqlite_database` (`row_offset`/`next_row_offset`/`order`), NTFS MFT + paired USN journal inventory | Managed CIL signatures & field defaults, IL2CPP type/method/string tables, bounded UnityFS/PCK member manifests, quiescent SQLite+WAL schemas, NTFS extension-attribute ownership & journal coverage |
| **4. Mobile & Apple Bundles (`APK` / `AAB` / `IPA` / `.app`)** | `*.apk`, `*.aab`, `AndroidManifest.xml`, `classes*.dex`, Flutter `libapp.so`, Apple `Info.plist`/`.car`/`.nib` | `inspect_android_package`, `inspect_apk_signature` (`v1/v2/v3/v3.1`), `search_android_classes`, `inspect_android_class`, `inspect_android_method` (R8 mappings), `trace_android_references`, `inspect_android_jni_bindings` (`detail: "summary"`), `open_bundle_resources` + `decode_interface_builder` | Exported manifest components/deep-links, APK v1–v3.1 key-rotation lineage, static DEX-to-JNI candidate bindings, Flutter engine/ABI provenance, Apple plist/nib hierarchy |
| **5. Firmware & Logic Signals** | Intel `HEX`, Motorola `S-record`, U-Boot `uImage`/FIT, `ESP32` (`0xE9`)/flash image, `UF2`, `DfuSe`, raw router/IoT blobs, `sigrok` traces | `inspect_artifact` (HEX/S-record/uImage/FIT/ESP/UF2/DfuSe container regions), `inspect_firmware_regions` & `extract_firmware` (caller-selected absolute output dir), `inspect_signal_decoders` & `decode_signal_recording` | Memory-mapped flash segments, bootloader/app partition boundaries, device-tree layouts, paged logic-analyzer protocol annotations |
| **6. WebAssembly (`WASM`) & `EVM` Bytecode** | `*.wasm` (`\0asm`), raw/hex EVM bytecode carriers | `inspect_wasm_artifact` (`detail: "summary"`, WABT 1.0.42), `inspect_evm_interface` (`raw`/`hex`, `detail: "summary"`, bounded `producer_limits`) | Exact import/export WAT signatures, memory/table bounds, JS glue bindings, inferred 4-byte EVM dispatch selectors & mutability candidates |
| **7. Offline API Specs, Network & Browser Captures** | OpenAPI `3.0–3.2`, GraphQL SDL, `*.har`, Fiddler `*.saz`, `mitmproxy`, `aioquic` `qlog` 0.3, Playwright `v10` trace `.zip`, `*.pcap`/`*.pcapng` | `inspect_api_contract` (`api-contract` / `graphql-contract` views), `inspect_web_network_capture` (`api-surface` view), `inspect_playwright_trace`, `capture_browser_scenario` (`allowed_origins`), `inspect_packet_fields`, `inspect_packet_capture`, `inspect_pcap_capture` | Static JS route vs HAR endpoint diffing, redacted auth handshakes, GraphQL operation-to-SDL field bindings, DNS/TLS SNI/QUIC stream summaries, offline Playwright action/network timelines |
| **8. Runtime Observation & AgentEnv / Desktop Builds** | Opt-in local runtime trace or RL/eval environment synthesis request | `capture_process_scenario` (`columns >= 2`, dry-run support), `observe_native_calls`, `observe_javascript_runtime` (`execution_context_id`), `rea environment-build` / `export_environment_bundle`, `start_build_computer` (Linux desktop tasks + witness) | Verified read/write state plans (`environment-state` / `environment-coverage`), witnessed Linux desktop task bundles with seed/end checkpoints |

---

## 3. Summary-First Retained Evidence & `ev_*` / `unk_*` Ledger Protocol
Every empirical finding written to `specs/research/re-and-prior-art-evidence.md` MUST distinguish **observed facts (`ev_*`)**, **bounded inferences**, and **unresolved unknowns (`unk_*`)**:

1. **Work Summary-First (`parent_evidence_id` & `retained-evidence`):**
   - Request `detail: "summary"` on large JavaScript graphs, ELF layouts, artifact inventories, APK JNI scans, Go/Rust/BEAM tables, and EVM/WASM modules (`analyze_function` defaults to summary over MCP).
   - Page follow-up slices via `inspect_analysis_view` using `normalized_result.parent_evidence_id`, and pass `{kind: "retained-evidence", evidence_id}` into `compare_functions`, `compare_artifacts`, `match_native_functions`, or `build_call_path` instead of repeating oversized calls.
   - Note `rea 6.9.0` coverage semantics: unavailable views return `items.rows: null` with `coverage.status: "unavailable"` (distinct from an empty observed table `rows: []`); stop paging unavailable collections and record an explicit `unk_*`.
2. **Verified Evidence (`ev_NNN`):**
   - `ev_id`: `ev_001` (paired with REA `evidence_id` / `parent_evidence_id` when produced via `rea`)
   - `artifact_sha256`: First 12+ hex chars of target artifact SHA-256 (plus slice/architecture commitment where applicable)
   - `pointer`: Exact procedure address, symbol name, ASAR logical path, firmware region offset, WASM section, or redacted HAR/Playwright ordinal
   - `observation`: Clean-room behavioral specification (e.g., *"Renderer dispatches `ipcRenderer.invoke('sync:delta')` to main process; local store uses SQLite WAL with `rowid`-ordered sync cursor table"*)
3. **Explicit Unknown (`unk_NNN`):**
   - `unk_id`: `unk_001` (mirroring `record_unknown` / `update_unknown` in active REA sessions)
   - `question`: Specific unresolved runtime/protocol behavior (e.g., *"Server-side validation rule for optional binary frame header flag `0x04`"*)
   - `blocker`: Missing optional engine (`decompiler_not_installed`), `coverage.status: "unavailable"`, `unknown-clock` write replay, or encrypted/remote boundary outside authorized local scope

---

## 4. Clean-Room Specification Firewall & `awesome-re` Enrichment Handoff
1. **Abstract Behavioral Spec Only:** Translate observed mechanisms into clean-room protocol state machines, message schemas, architectural trade-offs, and capability requirements in `specs/research/re-and-prior-art-evidence.md`.
2. **Zero Code or Proprietary Asset Lifting:** Never copy decompiled pseudocode, disassembled instruction blocks, proprietary prompt templates, or raw vendor source-map code into `specs/` or `src/`.
3. **Mandatory Secret & PII Redaction:** Strip `Authorization`, `Cookie`, `Set-Cookie`, bearer tokens, API keys, build secrets, private input echoes, and personal identifiers before writing any trace summary to `.iwish/state/scratch/re-probe-<slug>/` or `specs/`.
4. **Post-Investigation Personal Catalog Enrichment (`rea -> awesome-re`):**
   - When `rea` establishes reusable clean-room protocol/format evidence for a closed product or app not yet listed in `skills/awesome-re/data/entries.canonical.json`, register the clean-room summary in `skills/awesome-re/data/entries.personal.json`:
     ```bash
     python3 -B skills/awesome-re/scripts/sync_catalog.py --add-personal-json '{"name":"<slug>","target_app":"<Target Product>","desc":"<Clean-room behavioral protocol summary>","discovered_via":"rea","ev_ids":["ev_001"],"local_notes":"See specs/research/re-and-prior-art-evidence.md"}'
     ```
   - Whenever upstream `awesome-reverse-engineered` later adds a repository matching that normalized GitHub `owner/repo` URL or `target_app_slug`, `sync_catalog.py --reconcile` automatically overwrites/supersedes the personal entry into `superseded_archive` (`superseded_by_canonical_id` + timestamp) while preserving `local_notes` and `ev_ids`.
