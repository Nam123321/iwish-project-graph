---
upstream_repo: "https://github.com/alexgaoth/awesome-reverse-engineered"
upstream_commit: "759944a99f602db23c2e4ba7e390fa55b3550d12"
upstream_pr: "#108"
upstream_baseline_commit: "80f551625282c47c2984bde35280c32d0aa4be58"
upstream_baseline_pr: "#84"
upstream_refreshed_at: "2026-11-30"
canonical_entries_count: 17681
resurrected_entries_count: 131
license_code: "MIT"
license_data: "CC0-1.0"
---

# Reference: Prior-Art Taxonomy, Dual-Catalog Reconciliation & 4-Axis Triage Rubric

## 1. Dual-Catalog Architecture (`entries.canonical.json` + `entries.personal.json`)
`awesome-re` executes deterministic `<50ms` offline lookup across two layered JSON catalogs managed by `skills/awesome-re/scripts/sync_catalog.py`:

1. **Canonical Upstream Catalog (`skills/awesome-re/data/entries.canonical.json`):**
   - Synchronized from [`alexgaoth/awesome-reverse-engineered`](https://github.com/alexgaoth/awesome-reverse-engineered) head `759944a99f602db23c2e4ba7e390fa55b3550d12` (`#108` nightly refresh `2026-11-29` + `.github/workflows/mcp-publish.yml`; original baseline `80f551625282c47c2984bde35280c32d0aa4be58`, `#84`, `17,681` GitHub-verified interoperability, protocol, format, driver, and preservation projects; `131` resurrected records covering `129` discontinued products; `CC0-1.0` data license).
   - Explicitly excludes exploits, jailbreaks, DRM/paywall circumvention, certificate-pinning bypasses, cheats, CAPTCHA solvers, and credential-stuffing bots (`202` scope-dropped upstream).
2. **Project / Personal Enriched Catalog (`skills/awesome-re/data/entries.personal.json`):**
   - Schema v1.0 envelope (`schema_version`, `description`, `entries`, `superseded_archive`).
   - Stores newly discovered clean-room protocol specs, niche OSS prior art, or empirical target findings produced by `/rea` and `/deep-research` when no matching canonical entry exists yet.

*(Security Invariant: Never update local catalogs by downloading and piping remote shell/Python scripts into an interpreter. Always use `python3 skills/awesome-re/scripts/sync_catalog.py` against local JSON/Markdown snapshots or checksummed upstream payloads.)*

---

## 2. Personal Library Enrich + Canonical Upstream Overwrite Protocol

| Operation | Function / CLI Invocation | Deterministic Behavior |
| :--- | :--- | :--- |
| **1. Fast Offline Query** | `python3 skills/awesome-re/scripts/sync_catalog.py --query "<keywords>" --json` | Reconciles in memory and ranks `canonical + active personal` entries in `<50ms` by term/synonym hit weight (`name`, `url` slug, `target_app_slug`, `topics`, `desc`, `category`), log-scaled GitHub stars, archive penalty, and recency (`pushed` date). |
| **2. Enrich Discovery (`/rea` / `/deep-research` -> `awesome-re`)** | `python3 skills/awesome-re/scripts/sync_catalog.py --add-personal-json '<json>'` (`enrich_personal_entry`) | Normalizes `(1) repo URL -> host/owner/repo` and `(2) target_app_slug`. Adds/updates `data/entries.personal.json` **if and only if** no matching repo or `target_app_slug` exists in `entries.canonical.json`. If already canonical, skips active duplication and archives any local `ev_*` notes. |
| **3. Canonical Upstream Sync & Overwrite** | `python3 skills/awesome-re/scripts/sync_catalog.py --reconcile` or `--sync-upstream-readme <path_or_url>` (`merge_and_reconcile_catalogs`) | Whenever `entries.canonical.json` is refreshed from upstream `awesome-re` and contains a matching **normalized GitHub/forge `owner/repo` URL** OR **normalized `target_app_slug`**, **canonical `awesome-re` wins and overwrites/supersedes the personal entry**—moving the personal record from `entries` into `superseded_archive` with `superseded_by_canonical_id`, `match_reason`, and UTC `superseded_at` timestamp while attaching preserved `local_notes`/`ev_ids` as `preserved_local_notes`. |

---

## 3. Upstream 20-Category Taxonomy & Health Signals (`#84`)

- **20 Canonical Categories (`17,681` projects):**
  1. `AI Tools & LLM Clients` (`753` — AI hardware/NPUs, chatbot/coding-agent protocols, private-API MCP bridges)
  2. `Game Decompilations & Reimplementations` (`6,082`)
  3. `Devices, IoT & Hardware` (`3,121` — BLE, smart home/local control, wearables, printers)
  4. `RE Tooling` (`1,171` — `rea`, `Ghidra`, `jadx`, `ImHex`, `mitmproxy`, `x64dbg`)
  5. `Unofficial Web/App API Clients` (`986`)
  6. `Chinese & Asian Platforms` (`770`)
  7. `Online Service Revivals` (`635` — incl. resurrected cloud-brick hardware)
  8. `Automotive` (`536`)
  9. `Firmware & Embedded` (`536`)
  10. `File Formats` (`444`)
  11. `Drivers & Low-level Hardware` (`442`)
  12. `Network & Wire Protocols` (`430`)
  13. `Apple Ecosystem` (`347`)
  14. `Messaging & Social Apps` (`310`)
  15. `Industrial & Building Automation` (`292`)
  16. `Desktop Software Reimplementations` (`236`)
  17. `Third-party Clients` (`208`)
  18. `Collections & Awesome Lists` (`149`)
  19. `Alternative Frontends` (`122`)
  20. `Mobile Apps` (`111`)
- **Activity Health Thresholds:** `Active` (`pushed <= 12 mo`), `Slowing` (`1–3 yr`), `Dormant` (`> 3 yr`), `Archived` (`archived: true` — excluded from default search unless `--include-archived` is passed).

---

## 4. The 4-Axis Prior-Art Triage Matrix

| Axis | Evaluation Criteria | Pass / Healthy Signal | Risk / Reject Signal |
| :--- | :--- | :--- | :--- |
| **1. Coverage & Fidelity** | Auth handshake, endpoints/frames, schema completeness, edge cases (`Interop-Bench` runnable parity) | Documented wire schema + reproducible test vectors; local-control over fragile cloud relay | Partial read-only PoC; hardcoded tokens; broken auth |
| **2. Maintenance & Recency** | Last `pushed` date & `archived` status vs current target app/API version | Pushed within `<= 12–24 mo`; verified against current vendor release | Archived or dormant `> 36 mo`; target vendor rotated protocol |
| **3. License & Legal / ToS Safety** | SPDX license (`MIT/Apache-2.0/BSD` vs `GPL/AGPL` vs blank = all rights reserved), EULA/ToS, interoperability bounds | Clean-room interoperability spec; permissive SPDX license; user-owned account/device scope | Blank/missing license treated as proprietary; `GPL/AGPL` contamination; DRM/security bypass; credential harvesting |
| **4. Integration Effort & Risk** | Stack/language fit, runtime dependencies, account-lockout/breakage blast radius, fallback strategy | Thin adapter (`WRAP_OR_ADAPTER`) or `REFERENCE_ONLY` behavioral insight | Fragile headless-browser scraping, unpinned private headers, or ToS account-ban exposure |

---

## 5. Triage Verdicts & Cross-Skill Handoff Routing

| Verdict | Condition | Next Step |
| :--- | :--- | :--- |
| **`OFFICIAL_API_PREFERRED`** | Official vendor API/SDK, webhook, or open standard covers the use case cleanly | Adopt official interface; skip reverse engineering |
| **`ADOPT_PRIOR_ART`** | Verified OSS prior-art repo passes all 4 axes & SPDX license gate | Hand off to `absorb-repo` for Layer-3 AST dissection (never trust README alone); confirm via `Unified Inline Ask` if an explicit delta gap still justifies `rea` |
| **`REFERENCE_ONLY`** | Prior art clarifies protocol concepts, or license is copyleft (`GPL`/`AGPL`) or blank (`NO-LICENSE` = all rights reserved) | Extract clean-room behavioral notes only; zero code/dependency copy (surface license/ToS ambiguity via `Unified Inline Ask` if unclear) |
| **`ESCALATE_TO_REA`** | No healthy prior art exists in `entries.canonical.json` or `entries.personal.json` and operator holds an authorized local binary/ASAR/APK/WASM/HAR | Hand off to `rea` (`rea-agents 6.9.0`) under Clean-Room Specification Firewall, then enrich `entries.personal.json` via `sync_catalog.py --add-personal-json` |
| **`REJECT_TOS_OR_STALE`** | Violates ToS/anti-circumvention boundary, lacks license clearance, or is fatally broken | Document rejection reason in `specs/research/re-and-prior-art-evidence.md` and abort candidate |

*(Standalone-First Parity note: when local `entries.canonical.json` / `entries.personal.json` files are absent, record `degraded_inputs: ["missing_local_awesome_re_catalog"]`, inspect the project reference index via `iwish_reference_slice` or `specs/_index/library.yaml` if present, and continue triage using targeted read-only search without failing.)*
