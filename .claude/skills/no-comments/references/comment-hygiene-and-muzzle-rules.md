# Reference: Multi-Language Suppression Muzzles, SSOT Whitelist & Comment Refactoring (`no-comments`)

## 1. Tracked Suppression Muzzles (`ADP-12` — `SUPPRESSION-MUZZLE-01`)
- **TypeScript / JavaScript:** `@ts-ignore`, `@ts-expect-error`, `eslint-disable`, `eslint-disable-next-line`, `eslint-disable-line`
- **Python:** `# noqa`, `# type: ignore`
- **Rust:** `#[allow(dead_code)]`, `#[allow(warnings)]`, `#[allow(unused...)]`, `#[allow(clippy::...)]`, `#![allow(...)]`
- **Go:** `//nolint`, `//nolint:...`
- **Workaround Comments (`COMMENT-HACK-02`):** `HACK:`, `TEMP WORKAROUND`, `TEMPORARY WORKAROUND`, `DO NOT REMOVE`

## 2. Conversion Matrix (Fix Structure Instead of Deleting Comments)
| Smell | Wrong Fix | Right Fix |
| :--- | :--- | :--- |
| `// @ts-ignore` on API payload | Delete comment and leave `as any` | Define narrow runtime schema/type guard (Zod / DTO interface) |
| `#[allow(dead_code)]` on unused helper | Keep muzzle forever | Wire into live caller or delete dead code (`Subtract Before You Add`) |
| `// HACK: must run before init` | Delete comment silently | Enforce ordering via constructor/state machine + unit test |
| Legitimate upstream library bug | Unticketed muzzle | Keep narrowest-line suppression with `-- reason: <why> -- ticket: <ID>` |

## 3. Protected SSOT Anchors & Valid `Why` Comments (NEVER Strip)
- I-Wish anchors & sync markers: `[@fr:*]`, `[@adr:*]`, `[@entity:*]`, `[@api:*]`, `[@pattern:*]`, `[@insight:*]`, `<!-- BEGIN AUTO-UPSERT:... -->`, `<!-- BEGIN IWISH-SECTION:... -->`, `<!-- BEGIN IWISH-PLAN-BLIND-STRIP -->`.
- Rust `// SAFETY: ...` invariants on `unsafe` blocks, ticketed `@iwish-disable-audit -- reason: ... -- ticket: ...`, and non-obvious concurrency/protocol constraints.
