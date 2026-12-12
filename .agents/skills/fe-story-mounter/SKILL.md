---
name: fe-story-mounter
version: "2.9.0"
category: design-and-brand
aliases:
  - mount-fe-stories
  - story-mounter
description: "Extracts real frontend portals, CSS variables, SVG sprites, and mounted UI surfaces into `mounted-stories.json` bundles. Use when syncing FE code into design JSON. For HTML preview use preview-fe; for architecture simulators use viz-spec."
provides_contracts:
  - file:specs/design/mounted-stories.json
  - file:specs/design/visuals/design-system-and-portals.html
outputs:
  - specs/design/mounted-stories.json
  - specs/design/visuals/design-system-and-portals.html
references:
  - references/inline-story-mounting-rubric.md
---

# `fe-story-mounter` — Inline Story Mounting, `src_merkle_sha256` Provenance & `.screen.js` Shards

## 1. Primary Goal & Standalone-First Parity
Discover active portals, Light/Dark W3C DTCG tokens, stack-agnostic CSS/module styles, registered `[@pattern:*]` components, Feature Map routes, Story UI specs, and physical `src/` files to mount Epic/Story screens **inline inside their target Portal Host Shell** (`specs/design/mounted-stories.json` + `specs/design/visuals/design-system-and-portals.html` consumed by `preview-fe`).
- **Standalone-First Parity & Zero Fragmentation:** Operates `100%` standalone without fabricating fake stories (`>= 0` real stories discovered; `L0_WIREFRAME_NEUTRAL` recorded when brand tokens are uninitialized), never emits separate per-story `.html` files, `.slot-box` debug stubs, or code-viewer tabs, and resolves `ui_profile.styling_system` (`css_variables`, `css_modules`, `tailwind`, etc.) and `testid_attribute` (`data-testid`) via `.iwish/stack-profile.yaml`.

## 2. Discovery, 3-State Merkle Provenance & Optional Sharding Floor
1. **Stack-Agnostic Token, Font & Brownfield Surface Discovery (`FeStoryMounter`):**
   - Resolve Light + Dark W3C DTCG `$value` trees (`specs/brand/tokens/tokens.json`), `.module.css` / `:root` CSS variables from `.iwish/stack-profile.yaml`, and conditional `brand-fonts.generated.css` (compiled ONLY when `specs/brand/assets/fonts/*.woff2` exists).
   - Audit brownfield frontend surfaces (`audit_brownfield_fe_surfaces()`) to surface `hardcoded_hex_count`, `missing_testid_count`, and `orphan_route_count` against `specs/product/feature-hierarchy-dag.md` and `specs/design/host-shell-contract.md`, and align each Story's interactive `actions[]` and business `data_widgets[]` with Feature Map `v3.0` (`iwish ops qa-feature-map`) so `iwish qa verify-surface-parity` catches orphan buttons or unwired mock charts early.
2. **Inline Slot Mounting & 3-State `src_merkle_sha256` Provenance (`specs/design/mounted-stories.json`):**
   - Skip non-UI stories (`portal_id: "none"`). For every UI/CLI story across `shelled`, `mobile`, and `chromeless` portals, bind `>= 5` lifecycle states (`populated`, `loading`, `empty`, `error`, `permission_denied`), reused `[@pattern:*]` anchors, and matched `source_files` computing `src_merkle_sha256`:
     - `PLANNED_WIREFRAME`: Shift-Left Story UI spec mounted prior to `src/` implementation.
     - `CODE_ALIGNED`: Physical `src/` files match the recorded `src_merkle_sha256` digest.
     - `DRIFTED_FROM_CODE`: Physical `src/` files diverged from the last synchronized preview.
3. **Optional Parallel `.screen.js` Capsule Sharding (`[@pattern:PAT-SCREEN-CAPSULE-SHARD]`):**
   - Keep single-file `design-system-and-portals.html` self-sufficient with zero mandatory `#viewportFrame` or JS function-name handcuffs.
   - When parallel `/build-story` waves emit disjoint `specs/design/visuals/screens/<story_id>.screen.js` capsules, roll them up under `exclusive_file_lock` into `iwish-screens-bundle.js`.
   - Sanitize all interpolated strings via `IWishVizRuntime.esc()` and isolate each mounted capsule inside `[data-story-scope="<story_id>"]` via `IWishVizRuntime.mountStoryWithBoundary()` with deterministic `data-testid` interactive hooks.

## 3. References
- [Inline Story Mounting & Project-Adaptive Discovery Rubric](references/inline-story-mounting-rubric.md)
