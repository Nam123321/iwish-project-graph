---
id: "spoke:brand-guideline"
type: "spoke"
hub: "DESIGN.md"
status: "ACTIVE"
maturity_level: "L0_NONE"
summary: "Canonical Brand Identity, Logo Lockups, Color System, Typography & Visual Guardrails"
applies_when: "Applying brand identity, logos, colors, typography, or marketing visuals"
tags: ["brand", "identity", "logo", "colors", "typography"]
links_to:
  - "[@hub:DESIGN]"
  - "[@spoke:tokens-and-brand]"
---
# 🏷️ Canonical Brand Guideline (`[@spoke:brand-guideline]`)

> **Maturity Level:** `L0_NONE` | **Governance Status:** `ACTIVE` (`INFERRED` requires user approval before `APPROVED`)
> **Asset Manifest:** [brand-manifest.yaml](brand-manifest.yaml) | **Marketing Manifest:** [mkt-manifest.yaml](mkt-manifest.yaml)

## 1. Brand Essence & Visual Principles
Clean, high-signal, deterministic developer and operator experience for `iwish-project-graph`.

## 2. Logo System, Lockups & Safe-Zone Rules
Managed vector marks in `specs/brand/assets/logo/` with minimum clear-space rules.

## 3. Color Palette & Semantic Surface Mapping
Semantic token mapping enforced via `specs/brand/brand-manifest.yaml`.

## 4. Typography Scale & Font Stack
Clear typographic hierarchy separating prose, data tables, and code/anchor identifiers.

## 5. Locked Decisions & Anti-Patterns (Merged from Source Package)
Zero hardcoded hex literals in feature components; consume semantic CSS variables only.
