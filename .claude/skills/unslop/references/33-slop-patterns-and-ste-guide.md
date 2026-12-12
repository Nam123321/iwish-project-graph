# Reference: 33 AI-Slop Tells, Diátaxis Quadrants & STE Rewrite Guide (`unslop`)

## 1. High-Frequency AI-Slop Tells (Paired with Plane B `evaluate_unslop_hygiene()`)
1. **Throat-clearing openers:** *"Let's delve into"*, *"In today's rapidly evolving landscape"*, *"It is worth noting that"*, *"In summary / In conclusion"*.
2. **Inflated abstract metaphors:** *"comprehensive tapestry"*, *"seamless synergy"*, *"holistic ecosystem"*, *"game-changer"*, *"robust paradigm"*, *"cutting-edge leverage"*.
3. **Sycophantic padding:** *"Great question!"*, *"You're absolutely right!"*, *"Certainly, I'd be happy to help"*.
4. **Dangling `-ing` fluff clauses:** *"...ensuring seamless scalability while fostering robust maintainability"* -> replace with exact numeric/behavioral guarantees.
5. **Passive actor hiding:** *"Errors are handled gracefully"* -> name the exact module, exception class, and exit code.

## 2. Diátaxis + Simplified Technical English (STE) Floor
- **One idea per sentence**, active voice, exact identifiers (`iwish review preview --summary`, `.iwish/adversarial-profile.yaml`, `HTTP 403`).
- **Reference docs:** scannable tables and falsifiable contracts (`>= N`, exact paths, exact CLI flags).
- **Zero Domain Mangling:** Never rewrite code identifiers, legal/compliance terms, error codes, or SSOT semantic anchors (`[@fr:*]`, `[@adr:*]`, `<!-- BEGIN AUTO-UPSERT:... -->`).
