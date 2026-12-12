---
name: awesome-re
version: "2.9.0"
category: reverse-engineering
description: "Discovers and triages open-source interoperability prior-art catalogs into `re-and-prior-art-evidence.md` in sub-50ms lookup. Use when checking community APIs first. For binary probing use rea; for repo DNA use absorb-repo."
do_not_use_when:
  - Inspecting a local binary, Electron ASAR, APK, WASM module, or HAR/PCAP trace directly -> use `rea`
  - Dissecting an open-source GitHub repository or book at AST depth into `repo-dna.md` -> use `absorb-repo`
provides_contracts:
  - file:specs/research/re-and-prior-art-evidence.md
  - anchor:[@spoke:re-and-prior-art-evidence]
  - anchor:[@research:RE-01]
outputs:
  - specs/research/re-and-prior-art-evidence.md
---

# `awesome-re` — Offline-First Prior-Art Catalog Triage & Reconciliation

## 1. Primary Goal & Standalone-First Parity
Prevent redundant reverse-engineering by triaging **`17,681` GitHub-verified interoperability projects** in `entries.canonical.json` (`alexgaoth/awesome-reverse-engineered` commit `80f551625282` `#84`) alongside local discoveries in `entries.personal.json` via `python3 -B skills/awesome-re/scripts/sync_catalog.py` in `<50ms` (never running `curl ... | python3`).
- **Standalone-First Parity:** Works `100%` standalone; if local catalog JSONs are absent in clean-room environments, emit `degraded_inputs: ["missing_local_awesome_re_catalog"]`, inspect the project library index (via `iwish_reference_slice` or `specs/_index/library.yaml` if present in the target project), and verify official APIs and prior art via read-only search.

## 2. Gate 0 Official API Check, 4-Axis Matrix & Dual-Catalog Reconciliation
1. **Official API / SDK Gate First (`OFFICIAL_API_PREFERRED`):** Verify first whether an official vendor REST/GraphQL/gRPC API, SDK, webhook, or open standard suffices; if yes, emit `OFFICIAL_API_PREFERRED` and stop RE triage.
2. **Offline `<50ms` Query & `4-Axis Prior-Art Triage Matrix`:** Run `sync_catalog.py --query "<keywords>" --limit 12 --json` and score candidates across `>= 4` axes: (1) *Protocol/Format Coverage & Fidelity*, (2) *Maintenance & Recency*, (3) *SPDX License & Legal/ToS Safety* (blank license = all rights reserved; block DRM/exploit tools as `REJECT_TOS_OR_STALE`), and (4) *Integration Effort & Risk*.
3. **5 Verdicts & Canonical Overwrite Hygiene:** Emit `OFFICIAL_API_PREFERRED | ADOPT_PRIOR_ART | REFERENCE_ONLY | ESCALATE_TO_REA | REJECT_TOS_OR_STALE` into `specs/research/re-and-prior-art-evidence.md` (`[@spoke:re-and-prior-art-evidence]`, `[@research:RE-01]`), handing `ADOPT_PRIOR_ART` OSS repos to `absorb-repo`. Enrich new `/rea` findings via `sync_catalog.py --add-personal-json` and reconcile via `--reconcile` (where canonical `entries.canonical.json` supersedes matching URL or `target_app_slug` records into `superseded_archive` while preserving `local_notes`/`ev_ids`).
4. **Risk & Handoff Checkpoints:** Surface copyleft/blank-license ToS gray zones, canonical supersede conflicts, or `ADOPT_PRIOR_ART` vs `ESCALATE_TO_REA` handoffs before downstream execution.

## 3. References
- [taxonomy-and-triage-rubric.md](references/taxonomy-and-triage-rubric.md)
