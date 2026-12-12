# Reference: 8 `REAL-USER` Dimensions, Anti-Rubber-Stamp `ui-spec.md` Mutation Rubric, Stress Scenarios & Quick Mode (`simulate-user`)

## 1. Independent `READ_ONLY_SCOUT` Posture & Anti-Rubber-Stamp Law
1. **Fresh-Context Scout Independence:** `simulate-user` runs with `cognitive_posture: READ_ONLY_SCOUT` (`independence_policy: fresh_subagent`) to break author confirmation bias. Read `ui-spec.md`, `specs/DESIGN.md`, `specs/product/personas.yaml`, and `specs/design/layout-contract.yaml` critically as an impatient real human user — not as the designer defending their layout.
2. **Forbidden Rubber-Stamp Anti-Patterns (Automatic Rejection):**
   - Emitting a 2-line summary table where every persona gets `9.5/10` or `10/10` with `"None — flow is intuitive"` in the Blind Spot column.
   - Marking `user_simulation_gate: PASS` with `< 3` concrete friction/blind-spot findings or `0` concrete `Before -> After` mutations applied to `ui-spec.md` / `specs/DESIGN.md`.
3. **Mandatory `>= 3` Concrete Findings & Surgical `ui-spec.md` Mutation Ledger:**
   Every `Standard Mode` report MUST output at least `3` specific findings (`SIM-F01 .. SIM-F03+`) and trace each to an exact mutation in `ui-spec.md`:

   | Finding ID | Persona (`[@persona:*]`) & Viewport | `REAL-USER` Dim & Trigger State | Concrete Friction / Blind Spot Exposed (Clicks vs `patience_budget_clicks`) | Exact Surgical `ui-spec.md` Mutation Applied (`Section: Before -> After`) |
   | :--- | :--- | :--- | :--- | :--- |
   | `SIM-F01` | `[@persona:ops-lead]` (`375px` Mobile) | `E` (Emotion) + `U` (`409` Conflict) | Stale-tab `409` error clears 6 edited fields after 5 clicks (`budget: 4`), forcing re-entry | `Section 4 (Error State)`: Preserve dirty form draft in local state + add `"Compare & Merge Latest"` inline diff CTA |
   | `SIM-F02` | `[@persona:workspace-admin]` (`1280px` Zoom Share) | `S` (Over-the-Shoulder Privacy) | Webhook signing secret & customer email visible unmasked on initial table render during screen-share | `Section 3 & 4 (Populated State)`: Mask secret (`••••••••4f9a`) with explicit `"Reveal (Audit Logged)"` button |
   | `SIM-F03` | `[@persona:support-agent]` (`1280px` Day-30) | `R` (Repeat/Batch) + `A` (`COPY-PASTE`) | Pasting newline-separated emails from spreadsheet into invite input fails validation (`1` by `1` modal takes `30+` clicks) | `Section 2 & 3`: Enable multi-token paste delimiter parsing (`comma / newline / semicolon`) with inline chip validation |

---

## 2. The 8 `REAL-USER` Behavioral Dimensions (Complete Canonical Rubric)
Every dimension MUST evaluate **What Works**, **What Misses**, and **Concrete Fix**:

| Letter | Dimension | Real-World Failure Vectors to Probe | Required Per-Dimension Output |
| :-: | :--- | :--- | :--- |
| **`R`** | **Reality Context** | One-handed mobile on the move, outdoor glare, noisy floor, weak 3G/offline, `B2B / B2C / Hybrid` multi-actor channel constraints | `What Works` / `What Misses` / `Concrete Fix` |
| **`E`** | **Emotion & Motivation** | Handling a live outage, rushed by a deadline/boss, frustrated after a failed retry, or low-trust first visit; step count vs. `patience_budget_clicks` | `What Works` / `What Misses` / `Concrete Fix` |
| **`A`** | **Action Pattern (`JUMP / ABANDON / VOICE / COPY-PASTE`)** | Deep-link jump bypassing wizard step 1, abandoning mid-form and returning next day, dirty Excel/HTML copy-paste, voice dictation punctuation, rapid double-submit, browser Back/Forward | `What Works` / `What Misses` / `Concrete Fix` |
| **`L`** | **Language & Literacy (Input & Output)** | **Input:** abbreviations, Telex/diacritic typos, mixed English-Vietnamese terms, Emoji (`🍜, ✅`), vague search terms. **Output:** zero DB column names or raw enums (`DRAFT_AWAITING_USER`), aligned with `specs/brand/messaging-and-voice.md` | `What Works` / `What Misses` / `Concrete Fix` |
| **`U`** | **Unexpected Paths** | Expired JWT/session mid-submit, stale multi-tab edits, permission downgrade mid-flow, `403/404/500`, keyboard-only (`Tab`/`Shift+Tab`/`Enter`/`Esc`) trap | `What Works` / `What Misses` / `Concrete Fix` |
| **`S`** | **Social Context (`Over-the-Shoulder / Screen-Share Privacy`)** | Customer standing across the counter watching the screen, manager glancing for a 3-second KPI summary, or **Over-the-Shoulder / Screen-Share Privacy** (masking PII/tokens/sensitive revenue by default) | `What Works` / `What Misses` / `Concrete Fix` |
| **`E`** | **Edge Behaviors (`Extreme Data Volume (100+ items / bulk paste / 0-1 item)`)** | **Extreme Data Volume (`100+` items / bulk paste / `0-1` item):** `0` items cold-start empty vs `1` single item vs `100+` paginated/virtualized items, ultra-long unbroken strings, bulk paste across **5 UI States (`Populated, Loading, Empty, Error, Permission-Denied`) × 3 Viewports (`375px, 768px, 1280px`)** + **WCAG 2.1 AA** (`>= 4.5:1` contrast, focus ring, `aria-label`) | `What Works` / `What Misses` / `Concrete Fix` |
| **`R`** | **Repeat Patterns (`Repeat/Batch` Day-30 Muscle Memory)** | Daily/weekly power-user loops (80% of real usage): Reorder, Duplicate, Recent Templates/Filters, Batch Selection, Keyboard Accelerators | `What Works` / `What Misses` / `Concrete Fix` |

---

## 3. Portal-to-Persona Grounding (Zero Generic Retail/DMS Fallback)
1. **Map Every Active Portal:** Read `iwish.config.yaml` and `specs/product/personas.yaml` to identify every active portal (e.g., `tenant`, `admin`, `developer`, `workbenches`, `auth`, `marketing`) and bind `>= 3` domain-authentic personas spanning novice-to-expert proficiency.
2. **Synthesis Guard & Unified Inline Ask Confirmation:** When `personas.yaml` has fewer than `3` entries (or is absent in standalone runs), synthesize `>= 3` `[AGENT_INFERRED]` personas rooted strictly in the target product's real domain and terminology—never copy unrelated retail/DMS sample personas—record missing files under `degraded_inputs`, and ask the user via `Unified Inline Ask` (`(Recommended)` first, plus `"Tạm dừng để tôi đọc kỹ file chi tiết trước khi chốt"` / `"Pause so I can read the detailed file first"` and `Manual Input`) to confirm portal focus and `[AGENT_INFERRED]` personas.

---

## 4. Mandatory Scenario Archetypes & 7-Step Feature Validation Checklist
Cover **`First-Time Onboarding`**, **`Repeat/Batch`**, and **`>= 1` Stress Scenario** per key flow:
1. **First-Time Onboarding Archetype:** Zero-context novice lands cold (`0` items), navigates empty state/CTA without jargon, and completes primary goal within `patience_budget_clicks`.
2. **Repeat/Batch Archetype (Day-30 Muscle Memory):** Returning power user runs bulk selection, duplicate/reorder, recent filter recall, or keyboard shortcut loops without repetitive clicks.
3. **Low-Connectivity / Partial API Failure (Stress):** Slow 3G throttle or secondary widget `500` while core view loads; verify local error + Retry without blanking the workspace.
4. **High-Concurrency / Double-Submit Race (Stress):** Rapid double-click on primary mutation CTA or stale multi-tab update; verify idempotency / disabled-in-flight state / conflict guidance.
5. **Mid-Action Reload & Draft Recovery (Stress):** Fill half of a complex form or drawer, trigger page reload, verify draft preservation or explicit unsaved-changes guard.
6. **Permission Downgrade & Over-the-Shoulder Privacy (Stress):** Role/tenant access revoked mid-session OR screen-shared/over-the-shoulder view; verify safe `Permission-Denied` state and no PII/secret leakage.
7. **Extreme Data Volume (`100+` items / bulk paste / `0-1` item):** Verify cold-start (`0-1` item) guidance AND zero layout breakage, overflow, or jank at `100+` rows, bulk paste, or ultra-long unspaced strings.

---

## 5. `Quick Mode` (4-Point Checklist) vs. `Standard Mode`

| Attribute | `Quick Mode (~30s)` | `Standard Mode (Gate G-SIM-REQUIRED)` |
| :--- | :--- | :--- |
| **Usage** | Rapid iteration inline sanity check (`mode: quick_sanity`) | Mandatory before UI implementation & final QA sign-off |
| **Personas** | `1` primary domain-authentic persona | `>= 3` diverse personas covering every active portal |
| **Findings & Spec Mutations** | Rapid friction bullets | **`>= 3` concrete persona friction/blind-spot findings + exact surgical `ui-spec.md` mutations** (zero rubber-stamp passes) |
| **Coverage** | **4-Point Checklist:** `1. Golden Path Clarity`, `2. Primary Error Recovery`, `3. Patience Budget vs. Clicks`, `4. Mobile/Desktop Spot-Check` | Full `5 UI States × 3 Viewports × 8 REAL-USER Dimensions (What Works / What Misses / Concrete Fix)` |

---

## 6. Natural Output Contract & Optional Browser Tools
- **Report Destination:** Write the User Simulation Friction & Mutation Ledger (`>= 3` findings + `Before -> After` `ui-spec.md` edits) and `user_simulation_gate: PASS` (or `BLOCKED` with `Unified Inline Ask` options) directly into `ui-spec.md` and synchronize `specs/DESIGN.md`.
- **When reviewing specs only (`ui-spec.md`):** Use workspace read/edit tools; do not invent runtime browser metrics.
- **When target UI is running locally:** Prefer isolated `browser` subagent, Playwright scripts, or `chrome-devtools-mcp` / Lighthouse (`LCP/CLS/INP`) and keyboard/axe-core checks against allocated worktree origin (`http://127.0.0.1:<PORT>`) across Mobile (`375px`), Tablet (`768px`), and Desktop (`1280px`).
