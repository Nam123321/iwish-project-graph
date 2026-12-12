---
id: "spoke:ux-patterns-registry"
type: "spoke"
hub: "DESIGN.md"
status: "ACTIVE"
summary: "Registered Reusable UI/UX Patterns & AST-Verified Component Contracts ([@pattern:*])"
applies_when: "Specifying story UI components, verifying physical component paths in brownfield mode, checking pattern reuse, or upserting new UI primitives"
tags: ["design", "patterns", "components", "reuse", "ast-verified"]
links_to:
  - "[@hub:DESIGN]"
---
# 🧩 Registered UX Patterns Catalog (`[@spoke:ux-patterns-registry]`)

> **Zero-Trust Leverage-Over-Reinvention & Brownfield AST Verification Rules:**
> 1. Every Story `ui-spec.md` MUST map its widgets to existing `[@pattern:*]` entries below, or declare an explicit `upsert_patterns` entry (`UPSERT (NEW_FILE)`) to register a new reusable pattern.
> 2. **Zero Hallucinated `.tsx` Paths:** In `brownfield` repositories, every `REUSE` component path registered below MUST be verified against physical files/exports on disk (`src/features` or shared UI directory via `rg` / AST / `scan-ui.mjs`). Never cite unverified or non-existent `.tsx` filenames.

<!-- BEGIN AUTO-UPSERT:PATTERNS-CATALOG -->
### 5.1. PrimaryDataView `[@pattern:5.1]`
- **Category:** `Data Display`
- **Summary:** Sortable and filterable data surface with density toggle and keyboard navigation.
- **Contract & Behavior:** Supports Populated, Loading, Empty, Error, and Permission-Denied states.

### 5.2. ContextualInspectorDrawer `[@pattern:5.2]`
- **Category:** `Overlay & Shell`
- **Summary:** Slide-over right inspector drawer preserving parent route state and URL deep-link.
- **Contract & Behavior:** Closes on `Escape` and maintains focus trap accessibility.

### 5.3. ActionFeedbackToast `[@pattern:5.3]`
- **Category:** `Feedback`
- **Summary:** Non-blocking status notification with correlation ID and undo/retry action.
- **Contract & Behavior:** Auto-dismisses after 5s for success; persists with retry CTA for errors.
<!-- END AUTO-UPSERT:PATTERNS-CATALOG -->
