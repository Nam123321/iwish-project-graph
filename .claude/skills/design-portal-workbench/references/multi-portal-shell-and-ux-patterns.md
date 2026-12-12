# 10-Dimension Multi-Portal Host Shell, `brand-guideline.md` Fidelity, `data-testid` Contract & 5-Lens Rubric (`design-portal-workbench`)

## 1. Mandatory Pre-Flight Brand Readiness, `stack-profile.yaml` & Multi-Archetype Host Shell (`host-shell-contract.md`)
- **Pre-Flight `brand-asset-intake` Invariant:** Inspect `specs/brand/brand-guideline.md`, `specs/brand/tokens/tokens.json`, and `specs/brand/brand-manifest.yaml` BEFORE authoring `specs/DESIGN.md` or rendering `specs/design/visuals/design-system-and-portals.html`. In interactive sessions when `L0_NONE`, invoke `brand-asset-intake` first; in headless/user-skipped runs, activate `L0_WIREFRAME_NEUTRAL` (`[@pattern:PAT-L0-WIREFRAME-NEUTRAL]`) structural wireframes rather than inventing arbitrary brand hex palettes.
- **Stack-Agnostic Styling & Deterministic `data-testid` Contract (`.iwish/stack-profile.yaml`):** Record and honor `ui_profile.styling_system` (`css_variables`, `css_modules`, `tailwind`, `styled_components`, etc.) and `ui_profile.testid_attribute` (`data-testid`). Every interactive control, navigation link, form input, state toggle, and modal action specified in `host-shell-contract.md` or Story `ui-spec.md` MUST declare a deterministic kebab-case `data-testid="<portal>-<surface>-<action>"` selector for zero-flake browser verification and `audit_brownfield_fe_surfaces()` parity.
- **Conditional Brand Font Compilation:** `brand-fonts.generated.css` is compiled ONLY when `specs/brand/assets/fonts/*.woff2` exists in the project's brand kit (never inject hardcoded framework `editorial-fonts.local.css` or forced icon vendor files).
- Every `shelled` portal declared in `iwish.config.yaml` specifies all 10 Host Shell dimensions (while `chromeless` CLI portals specify command/subcommand topology, terminal transcript anatomy, exit codes, and JSON/table output contracts):
  1. **Navigation Topology:** Left Rail / Collapsible Sidebar / Top Bar (`width`, `collapsed_width`, active route semantics, `data-testid` nav anchors).
  2. **Global Command Palette (`Cmd+K` / `Ctrl+K`):** Quick jump across routes, entities, and actions.
  3. **Context / Tenant / Workspace Switcher:** Multi-tenant or environment selector in header/rail.
  4. **Breadcrumb, `app_bar`, `status_footer` & Page Header Bar:** Sticky header with primary CTA slot and persistent status footer slot where applicable.
  5. **Contextual Right Drawer (`RightDrawer`):** Non-destructive detail inspection without losing scroll state.
  6. **Notification & Toast Center:** Transient feedback (`Toast`) + persistent inbox with explicit `ARIA live-region` (`role="status"` / `aria-live="polite"`) rules.
  7. **5 Mandatory UI States & Core Reusable Patterns (`ux-patterns-registry.md`):** `Populated` (`DataTableView`, `AdvancedFilterBar`, `MetricCard`), `Loading` (`SkeletonLoader`), `Empty` (`EmptyState` zero-data CTA), `Error` (Retry), `Permission-Denied` (RBAC/PBAC Lock).
  8. **4 Responsive Breakpoints + `@container` (`layout-contract.yaml`):** `375px` (Mobile), `768px` (Tablet), `1280px` (Desktop), `1920px` (Ultrawide), plus component `@container` queries.
  9. **Keyboard, A11y (`ARIA live-region`) & Selector Contract (`iconography-and-a11y.md`):** Focus ring visibility, `Escape` dismissal, `ARIA live-region` announcements, deterministic `data-testid` coverage, and WCAG AA `>= 4.5:1` text contrast (`>= 3.0:1` UI chrome) across both Light and Dark themes.
  10. **Neutral Linked Design Tool Registration (`design_registry`):** When a linked design tool (`stitch_mcp`, `figma_mcp`, `open_design_mcp`, `pencil_mcp`, or local design-kit provider) is active via `design_tool_binding`, lock `project_id` and `design_system_id` in `design_registry` and stage intermediate tool exports strictly inside `.iwish/state/scratch/design-tool/`.

---

## 2. 5-Lens Design Army Audit & I-Wish Authority Order
Cycle through all **5 Specialist Lenses** sequentially when reviewing `specs/DESIGN.md`, linked design tool mockups, or Story `ui-spec.md` files:
1. **Typography Lens:** Clear hierarchy (`Display` > `H1..H4` > `Body` > `Caption` / `Mono`), body `line-height >= 1.4`, faithful to `specs/brand/brand-guideline.md` & `tokens.json`.
2. **Color & Contrast Lens:** WCAG 2.1 AA (`>= 4.5:1` normal text, `>= 3.0:1` large text/chrome), semantic DTCG token mapping, Light + Dark mode parity, `60-25-10-5` balance.
3. **Layout & Spacing Lens:** Consistent `4px/8px` spacing scale, graceful reflow across `5 UI States x 4 Viewports` (`375/768/1280/1920px`) and `@container` boundaries.
4. **Interaction & Motion Lens:** Clear affordances, complete `hover/focus/active/disabled` states, deterministic `data-testid` hooks, purposeful transitions (`150-300ms`), logical keyboard tab order.
5. **Information Architecture Lens:** Intuitive route placement, designed Empty/Loading/Error/Permission states, persona-authentic copy, gated destructive actions.

### I-Wish Governance Authority Order
Resolve conflicts in descending precedence:
1. Explicit User Approvals & Workflow Gates (`Unified Inline Ask` decisions)
2. Approved Hub #3 (`specs/DESIGN.md`), `specs/brand/brand-guideline.md`, & `specs/brand/tokens/tokens.json`
3. Approved Linked Design Tool Visual Contract (when bound via `design_tool_binding`)
4. Page-Specific Overrides (child rules of `DESIGN.md`)
5. `simulate-user` Multi-Persona Verification Findings (`specs/QUALITY_AND_RELEASE.md`)
6. 5-Lens Design Army Audit & UX Pattern Registry Rules
7. Advisory External Specialist Suggestions (downgraded to `[NEW_UX_PATTERN_PROPOSAL]` on conflict).

---

## 3. Semantic-Over-Literal W3C DTCG Token Fidelity
Frontend specs (`ui-spec.md`), application UI code, and `preview-fe` workbenches enforce **Semantic-Over-Literal** W3C DTCG token binding mapped from `specs/brand/tokens/tokens.json` into `specs/design/tokens-and-brand.md` (`--color-surface-default`, `--color-surface-elevated`, `--color-text-primary`, `--color-border-subtle`, `--color-status-success`, `--color-ai-active`) across both Light and Dark themes and adapted to `.iwish/stack-profile.yaml` `ui_profile.styling_system`, avoiding un-tokenized hardcoded hex drift in production components.

---

## 4. Zero-Trust Leverage-Over-Reinvention & Brownfield Physical AST Path Verification
1. **Mandatory Registry & Physical Codebase Scan:** Inspect `specs/design/ux-patterns-registry.md` (`[@pattern:*]` `[5.x]`) and physical UI directories (`frontend_features_dir`). In `brownfield` mode, every `REUSE` component path and exported symbol MUST exist physically on disk (`rg` / file read); mark genuinely new components `UPSERT (NEW_FILE)`.
2. **Alignment Matrix in `ui-spec.md`:** Map each Story widget to a registered `[@pattern:*]` anchor + verified physical path + `data-testid` contract, and render genuine component previews (never `.slot-box` debug placeholders) when mounted in `preview-fe`.

---

## 5. Design Necessity Score (`F1..F5`) & Workbench Render Health Floor (`F6..F7`)
| Factor | Scale | Weight | Scoring Anchor |
| :--- | :--- | :--- | :--- |
| **`F1` Layout Change** | `0..5` | `x2` | `0` text/data fix -> `2` reposition -> `4` new page on existing shell -> `5` new layout paradigm |
| **`F2` New Visual Components** | `0..5` | `x2` | `0` reuses all `[5.x]` patterns -> `2` 2-3 new widgets -> `4+` new component subsystem |
| **`F3` User-Facing Impact** | `0..3` | `x1` | `0` internal minor -> `1` admin portal -> `2` tenant/customer portal -> `3` cross-portal |
| **`F4` Design System Gap** | `0..3` | `x1` | `0` all tokens/patterns exist -> `1` minor tokens -> `2` new `[@pattern:*]` -> `3` new visual language |
| **`F5` Existing Screen Coverage** | `0..3` | `x1` | `0` current approved screen -> `1` outdated -> `2` partial state coverage -> `3` no screen exists |

$$\text{Raw} = (F1 \times 2) + (F2 \times 2) + F3 + F4 + F5 \quad (\text{Max} = 29), \qquad \text{Score} = \text{Round}\!\left(\frac{\text{Raw}}{29} \times 10\right)$$

- **`0 .. 3`:** Implement directly against `specs/DESIGN.md` semantic tokens & `[@pattern:*]`.
- **`4 .. 6`:** Conservative variant next to the existing approved screen, confirmed via `Unified Inline Ask`.
- **`7 .. 10`:** Full Two-Phase Enrichment (`Static Layout` -> `Dynamic Enrichment` across the active `design_tool_binding` staged inside `.iwish/state/scratch/design-tool/`).
- **Workbench Render Health Floor (`F6`..`F7`):** **`F6`** Dual-Theme Light/Dark WCAG AA (`>= 4.5:1`) contrast & zero code-viewer tab; **`F7`** 4-Viewport (`375/768/1280/1920px`) + `@container` zero-overflow reflow, `data-testid` interactive hooks, & `IWishVizRuntime.esc()` XSS safety.
