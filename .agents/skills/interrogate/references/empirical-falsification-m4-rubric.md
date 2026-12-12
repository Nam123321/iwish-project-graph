# Reference: Empirical Falsification (`M4`) & Repro JSON Schema (`interrogate`)

## 1. Executable-Proof Law (`AdversarialFalsifier` / `M4`)
- **No Repro, No Blocker:** Any `HIGH` or `CRITICAL` claim from a reviewer that cannot be demonstrated by a real failing command/test (or concrete static compiler failure) MUST be demoted from `ACT_ON` to `CONSIDER` or `DISMISSED`.
- **Zero Self-Deception:** Run repros against the real production module — never mock the function under test to force a failure, and clean up scratch repro scripts in `.iwish/state/scratch/` after capturing verbatim output.

## 2. Output Schema (`.iwish/state/scratch/interrogate-report.json`)
```json
{
  "source": "interrogate-m4",
  "verdict": "REJECTED",
  "findings": [
    {
      "id": "INT-01",
      "rule_id": "ADP-07",
      "severity": "CRITICAL",
      "bucket": "ACT_ON",
      "file": "src/billing/invoice-service.ts",
      "line": 42,
      "title": "Cross-tenant invoice read bypasses tenant_id predicate",
      "repro_command": "npx vitest run .iwish/state/scratch/repro_rls.spec.ts",
      "exit_code": 1,
      "proof_status": "PROVEN_ACT_ON"
    }
  ],
  "dismissed_with_counter_evidence": []
}
```
Feed directly into `iwish review adjudicate --inputs .iwish/state/scratch/code-review-report.json .iwish/state/scratch/interrogate-report.json --write-report --summary`.
