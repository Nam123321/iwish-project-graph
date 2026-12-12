---
id: "spoke:tokens-and-brand"
type: "spoke"
hub: "DESIGN.md"
status: "ACTIVE"
summary: "Design System Tokens (Color, Typography, Spacing, Elevation, Motion) Mapped from Brand SSOT"
applies_when: "Styling components, configuring CSS/Tailwind variables, or checking surface contrast"
tags: ["design", "tokens", "colors", "typography", "spacing"]
links_to:
  - "[@hub:DESIGN]"
  - "[@spoke:brand-guideline]"
---
# 🎨 Design System Tokens & Surface Hierarchy (`[@spoke:tokens-and-brand]`)

> **Token Source of Truth:** `specs/brand/tokens/tokens.json`

## 1. Semantic Surface & Color Tokens
All HTML UI surfaces (`crates/pg-cli/assets/workbench.html`) read semantic CSS variables from `:root` (Dark) and `html[data-theme="light"]` (Light) — zero hardcoded component or canvas hex literals:

| Semantic Token | Dark (`:root`) | Light (`html[data-theme="light"]`) | Role / Surface Tier |
| :--- | :--- | :--- | :--- |
| `--bg` / `--canvas-bg` | `#0E1420` | `#FDFBF7` / `#F3F1EB` | Root canvas & high-DPI graph stage |
| `--surface` / `--surface-2` | `#141B2A` / `#1A2233` | `#FAF9F5` / `#F1F0EA` | Cards, panels, interactive controls |
| `--fg` / `--muted` | `#E5EAF2` / `#A3A8B7` | `#20221F` / `#777A72` | Primary ink & secondary metadata |
| `--border` / `--border-strong` | `rgba(229, 234, 242, 0.14)` / `rgba(229, 234, 242, 0.30)` | `#D8D7D0` / `#AEACA2` | Crisp `1px` architectural hairlines & monochrome active controls |
| `--primary` / `--accent` | `#FF8A00` | `#0057FF` | Restrained `1px` outline ONLY on active main tab & primary CTA buttons |
| `--ok` / `--ok-bg` | `#12B76A` / `rgba(18,183,106,0.10)` | `#346538` / `#EDF3EC` | Verified / Synced semantic badge |
| `--warn` / `--warn-bg` | `#60A5FA` / `rgba(96,165,250,0.10)` | `#1F6C9F` / `#EDF4FA` | Delta / Inferred / Superseded state (cool slate, zero amber) |
| `--danger` / `--danger-bg` | `#F04438` / `rgba(240,68,56,0.10)` | `#9F2F2D` / `#FDEBEC` | God Node / Stale artifact alert |

## 2. Typography, Spacing & Radius Tokens
- **Font Stack:** `"Geist Sans", "Inter", -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif` (`--sans`) and `"Geist Mono", ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace` (`--mono`).
- **Spacing Scale:** `4px` base unit (`4px`, `8px`, `12px`, `16px`, `24px`, `32px`, `48px`), tabular numerals (`tabular-nums`) for all KPI counters.

## 3. Elevation, Z-Index & Motion Tokens
- **Elevation:** 3-level border and shadow hierarchy.
- **Motion:** `150ms cubic-bezier(0.22, 1, 0.36, 1)` for micro-interactions; respects `prefers-reduced-motion`.
