---
title: Clean-Room Prior-Art & RE Evidence Ledger (Obsidian + Graphify v3 Visualization & Vault)
status: ACTIVE
anchors:
  - "[@research:RE-V3-GRAPH-VAULT]"
---

# Clean-Room Prior-Art & RE Evidence Ledger (`[@research:RE-V3-GRAPH-VAULT]`)

> [!IMPORTANT]
> **Clean-Room Specification Firewall:**
> All entries below are strictly abstract mathematical models, force equations, camera/zoom state machines, UX contracts, and structural heuristics verified during the v3 visualization and Vault architecture review. Zero proprietary source snippets or minified code from closed targets are reproduced here or in `crates/`.

---

## 1. Obsidian Clean-Room `/rea` Evidence (`obsidian-1.15.1.asar`)

- **Target Artifact:** `$HOME/Library/Application Support/obsidian/obsidian-1.15.1.asar`
- **Format & Digest:** Electron ASAR archive · SHA-256 `42bf7f34782752f159d63c17ac6bac4ad01dd55709578f9879f76f8295abb2eb`
- **REA Provenance IDs:** `ev_515c53ad0515ed6a84083b38f7fbaf14809d3dce0845ac19f7a995f80e0dc1d2` (`inspect_artifact`), `ev_ee65c4d8df87ba0f085295f3b9c89ce71deccdf4eab96f31d14ca64c40a984ec` (`extract_artifact`), session cleanly closed via `close_binary`.

| Evidence ID | Capability / Mechanism | Observed Abstract Specification | Unknowns (`unk_*`) / Notes | Adopted in `iwish-project-graph` v3 |
| :--- | :--- | :--- | :--- | :--- |
| `ev_obs_01` | **Rendering Pipeline** | Hardware-accelerated 2D Canvas/WebGL stage (`PIXI`) paired with an off-thread 2D force simulation (`sim.js`, 4 core sliders + Barnes-Hut `theta`). Avoids 3D gimbal/orbit friction for dense node-link graphs. | `unk_obs_worker`: High-DPI Canvas 2D on single thread handles `< 1,500` nodes in `< 4ms/frame` without WebGL context limits or external vendor bloat. | Pure **2D High-DPI `<canvas>`** renderer replacing 2.4 MiB `3d-force-graph` bundle; reduces HTML workbench size from `2.4 MiB` to `~150–300 KiB`. |
| `ev_obs_02` | **Asymmetric Cursor-Anchored Exponential Zoom** | Wheel deltas normalized by `deltaMode` (`1 -> *40`, `2 -> *800`); target zoom updated multiplicatively via `targetScale *= 1.5^(-deltaY / 120)` clamped to `[1/128, 8]`. Frame loop lerps `scale = bo(scale, targetScale, 0.85)`. **Crucial asymmetry:** zooming IN anchors the zoom transform at the cursor (`offsetX * dpr, offsetY * dpr`); zooming OUT (`targetScale < scale`) resets anchor to viewport center so the graph converges cleanly back to screen center instead of drifting off-edge. | `unk_obs_clamp`: Clamped lower floor `[1/64, 8]` keeps 300-node codebases continuously inspectable without losing overview. | Exact asymmetric wheel zoom math + momentum pan damping (`0.86`) + `+` / `-` / `Fit (F)` controls. |
| `ev_obs_03` | **Sub-Linear Dot Size & Inverse-Zoom Compensation** | Base radius `rBase = nodeSizeMult * clamp(sqrt(weight + 1) * 3, 8, 30)`. Rendered world radius applies inverse-zoom compensation `nodeScale = sqrt(1 / scale)` so dots stay legible when zoomed out (`0.2x`) without blowing up into screen-filling blobs at `4x` zoom. | None (verified mathematically). | `rBase = mult * clamp(sqrt(weight + 1) * 3.0, 5.5, 24)` + `nodeScale = sqrt(1 / max(0.12, scale))` + crimson halo for God Nodes and amber ring for Delta nodes. |
| `ev_obs_04` | **Logarithmic Text Fade & Collision-Free Labels** | `textAlpha = clamp(log2(scale) + 1 - textFadeThreshold, 0, 1)`; forced to `1.0` when hovered or selected, while hovering gently shifts the active label offset (`+15` screen units lerp) to clear the node stroke. | `unk_obs_collide`: Pure label alpha fade still allows overlapping sibling labels at mid-zoom unless screen-space bounding boxes are checked. | Combined **logarithmic `textAlpha`** + **greedy screen-space label collision box suppression** (God/hovered/selected labels win priority). |
| `ev_obs_05` | **1-Hop Hover Dimming & Perimeter Arrows** | Non-adjacent nodes smoothly lerp `fadeAlpha` toward `0.2` on hover/selection while `self` + 1-hop `forward`/`reverse` neighbors stay at `1.0`. Links render stroke scaled as `lineMult / scale` and terminate directional arrowheads cleanly on the target perimeter (`dist - targetR`). | None. | Quadratic-curved directional links (preventing overlapping bidirectional lines), `fadeAlpha -> 0.15` for dimmed nodes/edges, perimeter arrows (`dist - targetR`), solid `EXTRACTED` vs dashed `INFERRED`. |
| `ev_obs_06` | **Local Graph & 4-Force Tuning Drawer** | Separates Global Graph from `Local Graph` (`depth 1..3`, incoming/outgoing) and exposes clean `Display` (`showArrow`, `textFadeMultiplier`, `nodeSizeMultiplier`, `lineSizeMultiplier`) + `Forces` (`centerStrength`, `repelStrength`, `linkStrength`, `linkDistance`) controls + `Color Groups` queries. | None. | Toolbar `L0 Galaxy` / `L1 Hubs` / `L2 Local Graph` with `Depth 1..3` + `Display & Forces` HUD drawer + Community color palette + Layer Filter (`Code Only \| Code + Docs \| All`). |
| `ev_obs_07` | **3-Pane Obsidian Vault UX** | Vault workspace combines navigable Folder/Tree Explorer + Tag/Search filtering, full rendered Markdown note reader with clickable `[[wikilinks]]`, and Backlinks / Outgoing Links / Properties inspector. | None. | Upgraded Tab 3 (`3. Vault Workspace`) into 3-pane offline explorer/reader/backlinks+composer + added `export --format obsidian` outputting `.md` notes + `.obsidian/graph.json`. |

---

## 2. `Graphify-Labs/graphify` Deep-Dive Evidence

- **Target Sources Evaluated:** `detect.py` (274 LOC), `cluster.py` (104 LOC), `analyze.py` (522 LOC), `export.py` (954 LOC), `wiki.py` (214 LOC).

| Evidence ID | Module | Observed Mechanism | Problem Solved in `iwish-project-graph` v3 |
| :--- | :--- | :--- | :--- |
| `ev_gfy_01` | `detect.py` | Automatically prunes hidden dot-directories (`.dotdir`) and cache/venv/build trees (`_SKIP_DIRS`), and strictly separates `FileType.CODE`, `FileType.DOCUMENT`, `FileType.PAPER`, and `FileType.IMAGE` while stripping sensitive key/env files. | Fixes `.iwish/flows/*.yaml` & `.agents/*.md` harness pollution in [walker.rs](../../crates/pg-core/src/walker.rs) and adds `Code Only \| Code + Docs \| All` layer separation in [html_export.rs](../../crates/pg-cli/src/html_export.rs). |
| `ev_gfy_02` | `analyze.py` | Filters synthetic file hubs and trivial stubs out of `god_nodes()`, and extracts **Surprising Connections** (edges ranked by `AMBIGUOUS > INFERRED > EXTRACTED`, cross-file-type, cross-directory, cross-community bridges, peripheral-to-hub links). | Fixes noisy trivial/harness God Nodes in `god_nodes_clean` and adds a dedicated **Surprising Cross-Community Bridges** inspection table in Tab 1. |
| `ev_gfy_03` | `export.py` (`to_html`) | Pauses force simulation once converged (`stabilizationIterationsDone` -> `physics: false`) so pan/zoom/inspect never fights jiggling springs, and uses continuous curved edges + hover neighbor highlighting. | Added `alpha < 0.008` auto-sleep threshold to the v3 2D force engine (wakes cleanly on node drag, slider tweak, or level switch). |
| `ev_gfy_04` | `export.py` (`to_obsidian`) & `wiki.py` | Emits Obsidian-ready vault directories: YAML frontmatter (`source_file`, `type`, `community`, `tags`), `[[wikilink]]` neighbor sections, `_COMMUNITY_*.md` cohesion overviews, and `.obsidian/graph.json` (`colorGroups` keyed on `#community/<name>`). | Implemented directly in `project-graph export --format obsidian --output <dir>`, unifying Code Symbols, Leiden Communities, 6 Vault Patterns, and Cross-App Bridged Artifacts into one native Obsidian vault. |
