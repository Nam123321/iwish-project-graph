# Macro-Meso-Micro Unknowns Taxonomy, Ledger Schema & Reconcile Protocol (`unknowns`)

## 1. Three-Layer Blind-Spot Discovery Matrix

| Layer | Active SDLC Context | Mandatory Blind-Spot Probes | Typical Resolution Path |
| :--- | :--- | :--- | :--- |
| **Macro** | Idea / Discovery / `sync-prd-roadmap` Node 0 | Market willingness-to-pay, regulatory deadlines (PDPL, EU AI Act, GDPR, PCI/SOC2), OSS license contamination, irreversible platform/hosting lock-in, unit-economics cliff at 10x scale | `probe` via primary docs/research -> `Unified Inline Ask` or `/radar` Disruption Watchlock |
| **Meso** | `epic-sync --mode confirm` / `build-epic` Stage E0 / `architect` | Missing upstream `provides`/`consumes` anchors, cross-epic DB/config/workspace shared-state contention, PBAC/RLS role gaps, external webhook/OAuth failure modes, lockfile CVEs (`iwish radar check`) | Align in `epic.md` / `ARCHITECTURE.md` / `DATA_AND_API.md` before `USER_CONFIRMED` |
| **Micro** | `plan-safe` Node 3 (`risk_tier >= 2`) / `spec-story` | `0 / 1 / 100+` boundary inputs, partial failure & idempotency, race/TOCTOU windows, Expand-and-Contract migration rollback, `ADP-10` config/seed deadlocks, stack traps in `.iwish/adversarial-profile.yaml` | Mitigate in `impl-plan.md` FMEA + `M1` black-box probes (`tests/eval/sealed/probes/`) |

## 2. Canonical `.iwish/state/unknowns-ledger.yaml` Schema (Parser Contract for `navigator.py`)

Every entry persisted to `.iwish/state/unknowns-ledger.yaml` MUST conform to this YAML structure so `iwish status` (`navigator.py._scan_unknowns_ledger`) and `iwish help --next` parse blockers deterministically:

```yaml
schema_version: "2.0"
unknowns:
  - id: "UNK-001"
    tier: "meso" # macro | meso | micro
    status: "open" # open | resolved | mitigated | superseded | accepted
    epistemic_tag: "UNKNOWN_NEEDS_USER" # VERIFIED | AGENT_INFERRED | UNKNOWN_NEEDS_USER
    severity: "high" # low | medium | high | critical
    rpn: 160 # Severity (1..10) * Occurrence (1..10) * Detection (1..10)
    confidence: 0.45 # 0.0..1.0 (< 0.50 or rpn >= 120 surfaces as navigator blocker)
    title: "Tenant SSO token refresh failure policy under IdP outage"
    question: "Should background workflows pause or fall back to cached session during IdP 5xx?"
    owner_anchor: "[@epic:EPIC-02]"
    radar_watch_topic_id: null # optional link when deferred to /radar
    resolution_evidence: "" # file:line, ADR anchor, or test proof upon closure
```

## 3. Probe-Before-Ask & Escalation Decision Rule
1. **Auto-Resolve via Probe:** If codebase symbols, schema files, `iwish.config.yaml`, or primary official documentation settle the unknown with `confidence >= 0.80`, mark `status: resolved`, `epistemic_tag: VERIFIED`, and cite `resolution_evidence` — do NOT interrupt the user.
2. **Escalate via `Unified Inline Ask`:** Escalate when `rpn >= 120` OR `confidence < 0.50` OR the unknown represents a `1-Way Door` architectural/business policy trade-off.
3. **Radar Handoff:** When the user selects `accepted` / `deferred` for an external market/tech/regulatory unknown, suggest `iwish radar upsert-topic --is-disruption-watch` and link `radar_watch_topic_id`.

## 4. Post-Code `reconcile` Checklist (Replacing Legacy `risk-registry-reconciler`)
At Story or Epic closeout (`ship-verify` / `build-epic`):
1. Load all `status: open` entries scoped to the completed Epic/Story/anchors.
2. Inspect the real git diff, tests, and updated Macro Hubs.
3. Classify each entry:
   - **`resolved`:** Fixed or answered definitively in code/spec (cite exact `file:line` or test name).
   - **`mitigated`:** Guardrail/fallback/monitoring implemented reducing `Post-RPN <= 100`.
   - **`superseded`:** Architecture or scope pivoted so the risk no longer applies (cite ADR/pivot).
   - **`open` (Carry-Forward):** Still unresolved; escalate visibly before merge if `rpn >= 120`.
