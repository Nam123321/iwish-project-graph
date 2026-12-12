---
id: "spoke:layout-and-responsive"
type: "spoke"
hub: "DESIGN.md"
status: "ACTIVE"
summary: "Responsive Breakpoints, Container Queries, Grid Archetypes & Reflow Degradation Rules"
applies_when: "Designing page layouts, responsive reflows, split panels, or mobile/tablet adaptations"
tags: ["design", "layout", "responsive", "breakpoints", "container-queries"]
links_to:
  - "[@hub:DESIGN]"
  - "[@spoke:layout-contract]"
---
# 📐 Layout & Responsive Architecture (`[@spoke:layout-and-responsive]`)

> **Machine-Readable Contract:** [layout-contract.yaml](layout-contract.yaml) (`[@spoke:layout-contract]`)

## 1. Viewport Breakpoints & Container Query Strategy
- **Mobile:** `375px` (single-column stack, bottom sheet actions)
- **Tablet:** `768px` (collapsible navigation rail, 2-column grid)
- **Desktop:** `1280px` (persistent sidebar + main canvas)
- **Wide:** `1920px` (persistent sidebar + main canvas + contextual inspector drawer)

## 2. Approved Layout Archetypes
| Archetype ID | Name | Primary Use Case | Responsive Reflow Rule |
| :--- | :--- | :--- | :--- |
| `ARCH-SHELL-01` | Standard Workspace Shell | Primary portal views | Collapses sidebar below `768px` |
| `ARCH-SPLIT-02` | Master-Detail Split View | List + Inspector flows | Converts detail pane to slide-over drawer below `1280px` |

## 3. Overflow, Scroll & Density Rules
- Prevent horizontal page scroll across all viewports; tables scroll horizontally inside bounded containers.
