---
name: design-portal-workbench
version: "2.9.0"
category: design-and-brand
aliases:
  - ui-design
  - make-ui-spec
  - ui-spec
description: "Authors Hub #3 `specs/DESIGN.md`, DTCG tokens, multi-portal Host Shell contracts, and UX patterns registry. Use when specifying design systems. For HTML preview use preview-fe; for vertical stories use spec-story."
outputs:
  - specs/DESIGN.md
  - specs/design/tokens-and-brand.md
  - specs/design/host-shell-contract.md
  - specs/design/layout-and-responsive.md
  - specs/design/layout-contract.yaml
  - specs/design/ux-patterns-registry.md
  - specs/design/iconography-and-a11y.md
references:
  - references/multi-portal-shell-and-ux-patterns.md
  - references/gold-standard-exemplar.md
---

# `design-portal-workbench` — Design System, Multi-Portal Host Shell & Story UI Contracts

## 1. Primary Goal & Standalone-First Parity
Define cohesive multi-portal Host Shell layouts, Light/Dark W3C DTCG semantic tokens, reusable `[@pattern:*]` UX components, and Story UI deltas grounded `100%` in `specs/brand/brand-guideline.md` and `specs/DESIGN.md`—recording `ui_profile.styling_system` and `ui_profile.testid_attribute` (`data-testid`) in `.iwish/stack-profile.yaml`. *(Bespoke rendering of the Derived Visual Artifact `specs/design/visuals/design-system-and-portals.html` is orchestrated by `preview-fe`.)*
- **Standalone-First Parity & Tool-Neutral Binding:** Operates `100%` standalone (`degraded_inputs` logged when upstream hubs are absent). Inspect `brand-guideline.md` and `specs/brand/tokens/tokens.json` first (`brand-asset-intake` when interactive `L0_NONE`, or `L0_WIREFRAME_NEUTRAL` in headless runs), and resolve any **linked design tool** neutrally via `design_tool_binding` (`design_registry`), staging external design outputs inside `.iwish/state/scratch/design-tool/`.
- **Brownfield Zero-Loss Excavation & Surface Hygiene:** Consult `.iwish/state/brownfield-doc-inventory.json`, `docs/*design*.md`, `.iwish/stack-profile.yaml` (`ui_profile.css_tokens`, `ui_profile.semantic_classes`), and `specs/brand/tokens/tokens.json` to migrate `100%` of existing CSS custom properties (`:root`/`@theme`/`.dark`/`.theme-light`), semantic component utility classes (`.btn-*`, `.input-*`), typography scales, `1920px` breakpoints, accessibility rules, and component contracts into `specs/DESIGN.md` and `specs/design/*`—separating routable portal screens/shells from reusable leaf widgets (`ux-patterns-registry.md`) with zero `CSS_TOKEN_SPEC_DRIFT` or surface explosion.

## 2. Domain Principles & Minimum Quality Floor
1. **Six Design Spokes, `5 UI States` x `4 Viewports` & `data-testid` Contract:**
   - **Semantic-Over-Literal Tokens (`tokens-and-brand.md`):** Map Light + Dark DTCG tokens into styling-system tokens matching `.iwish/stack-profile.yaml` `ui_profile.styling_system` (`css_variables`, `css_modules`, `tailwind`, etc.) with zero hardcoded hex drift.
   - **10-Dimension Host Shell (`host-shell-contract.md`):** Lock `app_bar`, `status_footer`, navigation, command palette, context/tenant switcher, breadcrumbs, `RightDrawer`, and chromeless CLI rules across `shelled`, `mobile`, and `chromeless` portals (`G-HOST-SHELL-INTEGRITY`). When `project.project_archetype == "saas"`, cross-check `/saas-baseline` (`specs/product/saas-baseline-checklist.md`) so Legal/Privacy links, About/Version `vX.Y.Z` + Stale-Client Reload banner, Profile/"About Me", Billing/Contracts/Quota tabs, and Export Menus (`CSV/XLSX/Google Sheets/.md/PDF/JSON`) have concrete Host Shell placement.
   - **`5 UI States` x `4 Viewports` (`layout-and-responsive.md`, `layout-contract.yaml`, `iconography-and-a11y.md`):** Cover `Populated`, `Loading`, `Empty`, `Error`, and `Permission-Denied` across `375px`, `768px`, `1280px`, and `1920px` (`@container` reflow, WCAG 2.1 AA `>= 4.5:1` contrast, `ARIA live-region` rules, and deterministic `data-testid` selectors on all interactive controls, forms, nav items, and dialogs).
2. **`Zero-Trust Leverage-Over-Reinvention`, Canonical UI Patterns & `5-Lens Design Army` (`ux-patterns-registry.md`):**
   - Catalog canonical reusable patterns (`DataTableView`, `AdvancedFilterBar`, `RightDrawer`, `MetricCard`, `EmptyState`, `SkeletonLoader`, `Toast`, plus domain patterns), verify physical component paths on disk before marking `REUSE` vs `UPSERT (NEW_FILE)` in brownfield repos, and audit craft across all 5 lenses (`Typography`, `Color & Contrast`, `Layout & Spacing`, `Interaction & Motion`, `Information Architecture`).
3. **Adaptive Delta-Only Story Mode (`G-MICRO-SPEC-DELTA-ONLY` & `G-SIM-REQUIRED`):**
   - Set `headless_spec_only` when `portal_id == "none"`; keep simple pattern-reuse stories inline inside `story.md §3.2`, and emit `<story_dir>/ui-spec.md` (`spec_lifecycle: active_delta`) only for net-new routes, net-new `[@pattern:*]`, or multi-panel flows validated by `simulate-user`.

## 3. References
- [10-Dimension Multi-Portal Host Shell, Linked Design Tool Bindings (`F1..F7`), `data-testid` & 5-Lens Rubric](references/multi-portal-shell-and-ux-patterns.md)
- [Gold-Standard Multi-Portal Workbench & Semantic Token Exemplar](references/gold-standard-exemplar.md)
