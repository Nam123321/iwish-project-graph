---
description: "Backend Services, API Contracts & Access Control"
paths:
  - "crates/**"
---

# Backend Services, API Contracts & Access Control

Path Pattern: `crates/**`

<!-- BEGIN IWISH-COLOCATION-ROUTER -->
## 🧭 I-Wish Micro-Router: Backend Services, API Contracts & Access Control
- **Bound SSOT Hubs:** [DATA_AND_API.md](../specs/DATA_AND_API.md), [SECURITY_AND_OPS.md](../specs/SECURITY_AND_OPS.md)
- **Non-Negotiable Invariants:**
- Route contracts MUST align with `specs/data/api-contracts.md` and typed Client SDK bindings.
- Enforce access control policies on every mutating handler (`specs/ops/access-control-policy.yaml`).
- Emit structured audit and trace logs per `specs/ops/privacy-and-audit-trace.md`.
- **Sync Command:** `iwish sync --from-code`
<!-- END IWISH-COLOCATION-ROUTER -->
