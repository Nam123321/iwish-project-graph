# NotebookLM 5-Gate Quality, Enrich-vs-Create, `S1..S5` Citation Ledger, `sdd-cache` & Library Catalog Rubric

This reference consolidates the 1.0 knowledge curation, NotebookLM quality firewall, citation provenance, HTTP revalidation caching, and `specs/library/` catalog standards for `curate-references` (legacy alias: `reference-library`).

---

## 1. `specs/library/` 5-Spoke Catalog Structure (`specs/_index/library.yaml`)

All curated external/internal engineering assets reside inside 5 canonical spokes under `specs/library/` and materialize into `specs/_index/library.yaml`:

| Spoke Directory | Canonical File Pattern & Template | Required Anchor | Minimum Structural Floor |
| :--- | :--- | :--- | :--- |
| **`rd-benchmarks/`** | `specs/library/rd-benchmarks/{internal,plugins}/<slug>-rd-benchmark.md` (`templates/spokes/library/rd-benchmark.template.md`) | `[@lib:rd-<slug>]` | Compare `>= 2` viable alternatives across `>= 4` dimensions (latency, ops, license, COGS) |
| **`notebooks/`** | `specs/library/notebooks/notebook-catalog.yaml` & `syntheses/<slug>.md` (`notebook-catalog.template.yaml`, `notebook-synthesis.template.md`) | `[@lib:notebook-<slug>]` | Bound to domain taxonomy node; records `inherits_from` & verified citations |
| **`absorbed/`** | `specs/library/absorbed/<slug>/repo-dna.md` (`absorbed-dna.template.md`) | `[@lib:dna-<slug>]` | Anchored to upstream commit SHA / `source_hash` (`absorb-repo`) |
| **`design-refs/`** | `specs/library/design-refs/<slug>/design-ref.md` (`design-ref.template.md`) | `[@lib:design-<slug>]` | Captures layout invariants, palette/type tokens & interactive references |
| **`playbooks/`** | `specs/library/playbooks/<slug>-playbook.md` (`playbook.template.md`) | `[@lib:playbook-<slug>]` | Actionable runbook, rollback triggers & verification checks |

---

## 2. 5-Gate NotebookLM Quality Firewall & Prompt Templates (`notebook-quality-gate` + `notebook-request-engineer`)

Before dispatching any query (`notebook_query`) or async deep research (`research_start`) to NotebookLM, pass **all 5 Quality Gates** (avoiding vague compute waste):

1. **Gate 1 — Specificity (`>= 3/5`):** Reject generic *"Tell me about X"* prompts. State exact target components, constraints, and expected deliverable structure.
2. **Gate 2 — Multi-Dimensionality (`>= 4` dimensions):** Probe at least `>= 4` explicit analytical axes (e.g., *Security, Latency/QPS, Data Model, Error Handling, Edge Cases, TCO*).
3. **Gate 3 — Anti-Patterns Avoidance (`>= 1` negative constraint):** Explicitly declare exclusions (e.g., *"Exclude deprecated endpoints and UI CSS styling"*).
4. **Gate 4 — Research Mode Justification:** Match mode to scope—`notebook_query` for quick synchronous lookup vs `research_start` -> `research_status` -> `research_import` for multi-document synthesis.
5. **Gate 5 — Target Resolution:** Resolve target `notebook_id` via `specs/library/notebooks/notebook-catalog.yaml` taxonomy lookup—never hardcode or hallucinate notebook IDs.

### 6 Canonical Prompt Template Categories
- **Domain Exploration:** Concepts, structural mechanics, taxonomy, and non-marketing constraints.
- **Competitive Intelligence:** Target segment, pricing mechanics, architectural differentiation, weaknesses.
- **Technical Evaluation:** Recompute QPS/storage constraints, component trade-off matrix, 10x scale bottlenecks.
- **SDK / API Reference:** Implementation patterns, required parameters, error codes, non-deprecated examples.
- **Situational Research:** Systemic bottleneck diagnosis (cache stampede, connection exhaustion) + architectural trade-off table.
- **Gap Analysis & Interrogation:** Backend/data (`Use Cases, Read/Write ratio, Latency SLA, 3–5yr Storage`) vs Pure UI (`State Management, Component Tree, UX Patterns`).

---

## 3. Enrich-vs-Create Taxonomy Decision Rule (`notebook-registry-manager`)

Prevent **Notebook Sprawl** and duplicate domain silos by tokenizing the incoming topic and computing overlap against `specs/library/notebooks/notebook-catalog.yaml`:

- **Enrich (`> 60%` domain/keyword overlap):** Append new sources and synthesize updates into the existing matching notebook (`[@lib:notebook-<slug>]`).
- **Create (`< 60%` overlap OR `>= 3` distinct unmodeled sub-topics):** Register a new canonical notebook entry in `notebook-catalog.yaml`, linking any shared upstream context via `inherits_from: [<parent-notebook-id>]`.
- **Gray-Zone / Fallback Escalation (`Unified Inline Ask`):** When overlap lands in the `45%–60%` gray zone, OR when NotebookLM MCP is unauthenticated/unavailable (`NLM Fallback`), ask the user inline via **`Unified Inline Ask`** (`(Recommended)` first, bilingual pause-to-inspect option, and Manual Input) to confirm **Enrich vs Create** or switch to `sdd-cache` WebFetch + local `specs/library/` synthesis.

### 1-Row Inline Syntax (`specs/library/notebooks/notebook-catalog.yaml`)
```yaml
- id: "nb-auth-architecture"
  anchor: "[@lib:notebook-auth-architecture]"
  domain_tags: ["auth", "oauth2", "jwt", "pbac"]
  inherits_from: ["nb-platform-security"]
  status: "ACTIVE"
```

---

## 4. `S1..S5` Citation Provenance Ledger

Grade every external or notebook-derived claim in `S1..S5` tiers so downstream Architecture/PRD skills never treat community rumors as verified facts:

| Tier | Source Authority | Verification Requirement | Architectural Eligibility |
| :---: | :--- | :--- | :--- |
| **`S1`** | Official Vendor Docs, Standards (RFC/W3C), or Inspected Source Code (`L3`) | Verified URL / commit SHA / `sdd-cache` `304` or file path | Eligible as sole basis for `[@adr:*]` & `[@fr:*]` |
| **`S2`** | Maintainer Issues, Release Notes, Benchmark Repos with Reproducible Harness | Linked artifact + date/version stamp | Eligible for constraints & trade-off matrices |
| **`S3`** | Curated NotebookLM Synthesis (`notebook-catalog.yaml`) | Pinned to underlying primary `S1/S2` sources | Eligible when source citations are preserved |
| **`S4`** | Secondary Technical Blog, Conference Talk, or Analyst Summary | Cross-check against `>= 1` `S1/S2` source | Supporting context only |
| **`S5`** | Anecdotal Forum/Community Signal (Reddit/HN/SO) | Triangulate across `>= 2` independent sources | Pain-point hypothesis only; NEVER sole ADR basis |

### 1-Row Inline Syntax (`Citation Ledger Table`)
```markdown
| `CIT-01` | `S1` | `https://react.dev/reference/react/useActionState` | `ETag: W/"a1b2c3"` (`304` / `2026-11-15`) | Official hook signature verified for React 19 |
```

---

## 5. `sdd-cache` HTTP Revalidation Protocol (`ETag` / `If-Modified-Since`)

To eliminate redundant web fetches without risking stale cached hallucinations:
1. **URL-Keyed Resource Cache (`sha256(url)`):** Store one JSON entry per URL (no arbitrary TTL; freshness is delegated strictly to origin validators).
2. **Conditional Revalidation (`If-None-Match` / `If-Modified-Since`):** Issue `HEAD` / conditional request before reusing cached content:
   - **`304 Not Modified`:** Serve cached content with original `prompt` metadata surfaced so the agent verifies prompt alignment.
   - **`200 OK` / Validator Changed:** Re-fetch fresh documentation and update stored `ETag` / `Last-Modified`.
   - **No Validator Header:** Responses lacking both `ETag` and `Last-Modified` are **never cached** as verified ground truth; re-fetch directly and verify symlink traversal safety on cache paths.

---

## 6. SPDX License Governance (`specs/ops/dependency-and-license-policy.yaml`)
- **Permitted (`AUTO_ALLOW`):** `MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`.
- **Restricted / Prohibited (`ESCALATE_OR_REJECT`):** `AGPL`, `SSPL`, `GPL`, or restrictive non-commercial licenses—flag immediately and escalate via **`Unified Inline Ask`** (`REFERENCE_ONLY` architectural borrowing vs isolated service boundary vs reject).
