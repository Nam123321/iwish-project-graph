---
id: "spoke:prompt-templates-registry"
type: "spoke"
hub: "AI_AND_AGENTS.md"
status: "ACTIVE"
summary: "Versioned Product System Prompts, Structured Output Schemas, IDPI Defenses & Per-Prompt Token Ceilings"
applies_when: "Authoring or modifying product system prompts, structured JSON schemas, IDPI boundaries, or prompt FinOps budgets"
tags: ["ai", "prompts", "guardrails", "idpi", "finops"]
links_to:
  - "[@hub:AI]"
  - "[@spoke:model-routing-policy]"
---
# 💬 Prompt Registry, Safety Boundaries & FinOps Guardrails (`[@spoke:prompt-templates-registry]`)

## 1. Registered Product Prompts (`[@prompt:*]`)
| Prompt Anchor | Purpose & Routing Tier | Max Input / Output Budget | Lifecycle & IDPI Guard |
| :--- | :--- | :--- | :--- |
| `[@prompt:system-router]` | Core Routing & Classification Prompt | `800-token target budget` | `ACTIVE` |

## 2. Indirect Prompt Injection (`IDPI`), Structured Output & Egress Guardrails
1. **Strict Data/Instruction Separation:** Wrap all user inputs, retrieved RAG chunks, webhook payloads, and 3rd-party tool outputs inside explicit untrusted delimiters (never string-interpolate untrusted text into system instructions).
2. **Schema-Validated Structured Outputs:** Validate every tool call and structured LLM response against a strict typed schema (`Zod` / `Pydantic` / JSON Schema) before executing downstream domain mutations.
3. **Egress PII & Secret Scrubbing:** Scan model outputs before rendering or external dispatch to block cross-tenant leakage, system-prompt exfiltration, and raw credential/PII exposure.
4. **Prompt Versioning & Eval Regression Gate:** Every prompt change bumps semantic version (`vX.Y`) and requires golden-dataset regression pass + token-budget verification prior to production rollout.
