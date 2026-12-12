# Inline Story Mounting, `src_merkle_sha256` Provenance & Optional `.screen.js` Sharding Rubric (`fe-story-mounter`)

## 1. Purpose, 100% `DESIGN.md` Fidelity & Non-Fabrication Invariant
`fe-story-mounter` eliminates fragmented per-story HTML preview files, `.slot-box` debug stubs, and hardcoded Python HTML templates. Every mounted Story screen in `specs/design/visuals/design-system-and-portals.html` traces back 100% to canonical `specs/brand/*`, `specs/DESIGN.md`, Story `ui-spec.md` / `story.md`, and real `src/` files on disk.

## 2. Deterministic Discovery & Bundle Export Pipeline (`FeStoryMounter`)
| Discovery Input | Extraction & Merkle Rules | Fallback Behavior When Absent |
| :--- | :--- | :--- |
| `iwish.config.yaml` | Read `project.name`, `project.mission`, `project.portals` (`shelled`, `mobile`, `chromeless`), and `frontend_features_dir` | Derive project name from root directory; use neutral starter portals (`app`, `public`) |
| `specs/brand/tokens/tokens.json` & `brand-guideline.md` | Resolve dual Light + Dark W3C DTCG `$value` token trees and flat `#hex` maps; emit `brand-fonts.generated.css` ONLY when `specs/brand/assets/fonts/*.woff2` exists | Record `L0_WIREFRAME_NEUTRAL` (`[@pattern:PAT-L0-WIREFRAME-NEUTRAL]`) for headless/skipped `L0_NONE` sessions |
| `specs/design/host-shell-contract.md` | Merge portal shell wrapper, shell mode (`shelled`, `mobile`, `chromeless`, `public`), and router/CLI entry via `MarkdownASTParser` | Derive shell mode from `iwish.config.yaml` portal definition |
| `specs/design/ux-patterns-registry.md` | Extract `[@pattern:*]` / `[5.x]` patterns, categories, and verified component paths | Keep `patterns: []` without fabricating domain-specific widgets |
| `specs/product/feature-hierarchy-dag.md` | Group routes/commands, labels, and `[@fr:*]` anchors by portal for Feature Map navigation | Synthesize route index from mounted stories or portal base routes |
| `specs/design/mounted-stories.json`, `specs/epics/**/ui-spec.md`, `story.md` | Merge Story ID, Epic ID, target portal, route, reused `[@pattern:*]`, and `>= 5` UI states into canonical `specs/design/mounted-stories.json` | Keep `mounted_stories: []` (`0` fake stories invented) |
| `frontend_features_dir` / `src/` | Match `.tsx`, `.jsx`, `.vue`, `.svelte`, `.py`, `.ts` source files as metadata chips and compute `src_merkle_sha256` -> `PLANNED_WIREFRAME \| CODE_ALIGNED \| DRIFTED_FROM_CODE` | `source_files: []`, provenance state `PLANNED_WIREFRAME` |
| Optional `specs/design/visuals/screens/<story_id>.screen.js` (`[@pattern:PAT-SCREEN-CAPSULE-SHARD]`) | Roll up disjoint parallel-swarm screen capsules under `exclusive_file_lock` into `iwish-screens-bundle.js` | Skip `iwish-screens-bundle.js` cleanly when single-file HTML renders all screens directly |

## 3. Inline Slot, 5-State & XSS/Error Boundary Contract
1. **Inline Portal Mounting:** Mount each Story screen directly inside its target `portal` Host Shell (`shelled` Web, `mobile`, or `chromeless` CLI terminal surface)—never in separate per-story `.html` files and never with a code-viewer tab.
2. **Minimum `>= 5` Lifecycle States:** Support interactive toggling across `populated`, `loading`, `empty`, `error`, and `permission_denied` grounded in `ui-spec.md` §4 or `story.md` §3.2.
3. **XSS & Optional Shard Isolation:** Sanitize all interpolated strings via `IWishVizRuntime.esc(value)`, and when optional `.screen.js` capsules are active, mount each capsule inside `[data-story-scope="<story_id>"]` via `IWishVizRuntime.mountStoryWithBoundary()` so an error in one story never breaks sibling tabs.
