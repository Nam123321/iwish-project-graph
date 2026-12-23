---
name: preview-fe
version: "2.9.0"
category: design-and-brand
binds_flow: preview-fe
control_mode: causal_dag_artifact
default_hitl_profile: interactive
output_artifact_role: derived_visual_artifact
aliases:
  - visualize-fe-preview
  - fe-preview
composes_skills:
  - design-portal-workbench
  - brand-asset-intake
provides_contracts:
  - file:specs/design/visuals/design-system-and-portals.html
  - file:specs/design/mounted-stories.json
outputs:
  - specs/design/visuals/design-system-and-portals.html
  - specs/design/mounted-stories.json
  - specs/design/visuals/iwish-ssot-summary.json
description: "Synthesizes brand tokens, multi-portal Host Shells, and reusable UX Pattern Library into `design-system-and-portals.html` artifacts with Dev HUD. Use when previewing app-native FE flows. For Hub #3 spokes use design-portal-workbench."
---

# 🎨 Composite Skill: `preview-fe` (`100% App-Native Viewport` & Corner `Dev HUD` FE Preview)

## 1. `100% App-Native Viewport` (`Anti-Meta-Dashboard Rule`) & Derived Visual Contract
`preview-fe` synthesizes `specs/DESIGN.md`, `specs/brand/brand-guideline.md`, `specs/brand/tokens/tokens.json`, compact `< 3 KB` `specs/design/visuals/iwish-ssot-summary.json`, and `specs/design/mounted-stories.json` (`window.__IWISH_FE_WORKBENCH__`) into `specs/design/visuals/design-system-and-portals.html` as a **`Derived Visual Artifact` (`NOT SSOT`, `<!-- @iwish-viz-provenance: agent-v2v4 -->`)** with **Standalone-First Parity** (`degraded_inputs` when optional upstream artifacts are absent, `L0_WIREFRAME_NEUTRAL` when brand intake is uninitialized).
- **Wave-Stepped Dispatch (`Pattern 5.3`):** Run `iwish brief preview-fe` to load the active node + `Pre-Read References` into the Turn-Tail Recency Zone, require concise `mode:return-to-caller` worker receipts (record 1-line `skip_rationale` if skipped), and advance fail-closed via `iwish brief preview-fe --wave next`.
- **Primary Canvas = Real Application UI (`0%` Meta-Inspector Shell & Brownfield `As-Built` Fidelity) + Dedicated `Design System & UX Patterns` Tab:** Render `100%` the application's own authentic UI chrome, Host Shell (`ChromelessTerminal`, `AppShell`, `mobile`), route navigation, and `PrimaryDataView` userflows grounded in real extracted CSS tokens (`extracted_css_variables`), `as_built_ui_blueprint` (real `ActivityBar`/`Sidebar` nav items, `shell_structure.shell_files`, `<symbol>` SVG sprites, and live page/component files in `src/`), `as_built_captures` (real Playwright screenshots captured via `iwish viz capture-as-built --url <dev_url>`), and `CODE_ALIGNED` routable portal screens. In brownfield repositories (`as_built_ui_blueprint.has_as_built_fe == true`): **(a)** capture real running FE screenshots with `iwish viz capture-as-built` whenever the dev server can boot safely, **(b)** read actual `src/` shell/portal/CSS files listed in `shell_structure.shell_files` before authoring (`0` blind spec-only invention), **(c)** set default mode to `As-Built Current UI` (`compareMode: "as-built"`, NEVER defaulting to `"spec-delta"`) displaying real captured screens + audit annotations (`fe_audit_summary`, orphan routes, token drift), and **(d)** strictly isolate future proposals inside `Proposed Spec Delta` (`PROPOSED_SPEC_DELTA`) so proposed specs never misrepresent the live FE. Whenever `bundle.patterns` (`specs/design/ux-patterns-registry.md`) or `bundle.dtcg_tokens` is populated, ALSO provide a dedicated **`Design System & UX Patterns`** tab/view (`#view=design-system`, `data-portal="design-system"` or `data-view="design-system"`) rendering Brand/W3C DTCG token swatches (Light/Dark) and live interactive component previews for `100%` of registered reusable UX patterns (`[@pattern:*]`) with physical `src/` `REUSE` file paths (`G-VIZ-DESIGN-SYSTEM-PATTERNS`). Whenever persona simulation (`SIM-*`) refines UI flows, keep `specs/design/mounted-stories.json` synchronized `1:1` with the rendered workbench.
- **Collapsible Corner `Dev HUD` (`data-hud="inspector"`):** Place all meta-inspection controls inside a floating corner `Dev HUD` (`32px` collapsed pill by default, `Shift+H` presentation hide, zero `"code"` label): `5 UI States` toggles (`Populated`, `Loading`, `Empty`, `Error`, `Permission-Denied`), Light/Dark DTCG switch, `375..1920px` `@container` presets, `PLANNED_WIREFRAME | CODE_ALIGNED | DRIFTED_FROM_CODE` Merkle provenance, and **Brownfield FE Violation Audit** (`fe_audit_summary`).

## 2. Four-Node Execution Spine (`.iwish/flows/preview-fe.yaml`)
Follow [Unified Inline FE Preview Workbench Rubric](references/unified-fe-workbench-rubric.md):
1. **Node 1 (`brand_tokens_preflight` — `brand-asset-intake`):** Excavate brownfield `:root`/`@theme`/Tailwind/`docs/*design*.md` tokens or greenfield Brand Prism into `tokens.json` and `brand-guideline.md` (`brand-fonts.generated.css` linked ONLY when local `.woff2` fonts exist).
2. **Node 2 (`portal_shell_and_pattern_registry` — `design-portal-workbench`):** Align `DESIGN.md`, `tokens-and-brand.md`, `host-shell-contract.md`, `layout-contract.yaml` (`375px`, `768px`, `1280px`, `1920px`), and `ux-patterns-registry.md` (`[@pattern:*]`) `100%` with `tokens.json`.
3. **Node 3 (`inline_story_mounting` — `preview-fe` Builder):** Consult `skills/fe-story-mounter/SKILL.md` when mounting or reconciling story capsules, run Plane B `FeStoryMounter` + `iwish viz design` to emit `mounted-stories.json`, `iwish-ssot-bundle.js`, and compact `iwish-ssot-summary.json` (`< 3 KB`), author `design-system-and-portals.html`, and re-run `iwish viz design` (or `iwish sync`) so the HTML embeds a self-contained inline SSOT bundle (`IWISH-INLINE-SSOT-BUNDLE`) that renders `100%` of stories in isolated IDE previews without blank fallback banners.
4. **Node 4 (`fe_preview_verification_and_alignment` — `preview-fe` Auditor, `target_write_allowed: false`):** Verify Stage-1/Stage-2 (`iwish viz verify --kind design --strict-browser` + isolated single-file `srcdoc`) multi-viewport render health, WCAG 2.1 AA (`>= 4.5:1`) contrast, and `src_merkle_sha256` alignment read-only before HITL sign-off.

## 3. 5-Point HTML5 Builder Pre-Flight & Offline `file://` Guardrails
1. **Clean Standard HTML5 Closure:** Close structural and interactive tags cleanly so deep lists/tables never blow parse depth or leave nested `role="tab"`/`<button>` states open.
2. **Zero External Font CDNs (`H3`):** Never emit external Google Fonts `<link>` or `@import` URLs; use local `.woff2` assets or system UI/monospace font stacks only.
3. **Zero Network/Module Calls on `file://` (`H2`):** Load `vendor/tailwind-play.local.js`, `iwish-viz-runtime.js`, and `iwish-ssot-bundle.js` directly — zero `fetch()`, zero `XMLHttpRequest`, and zero `<script type="module">`.
4. **Zero Code-Viewer Tabs (`H4`):** Never expose `"View Code"` or `"code"` tab labels in the viewport or `Dev HUD`.
5. **Explicit WCAG AA Theme Pairs (`H8`) & XSS Safety:** Keep semantic colors inside `:root` / `[data-theme]` CSS custom properties (`>= 4.5:1` contrast, `0` hardcoded hex literals outside theme blocks), escape dynamic bundle fields via `IWishVizRuntime.esc()`, and leak zero workstation paths.

## 4. Pre-Read Craft References (Mandatory Read as Baseline & Inspiration — Never a Rigid Template or Ceiling)
Read before authoring to ground the app-native viewport floor and `Dev HUD` ergonomics, while freely tailoring portal chrome and rich domain interactions beyond the baseline:
- [Unified Inline FE Preview Workbench Rubric](references/unified-fe-workbench-rubric.md)
