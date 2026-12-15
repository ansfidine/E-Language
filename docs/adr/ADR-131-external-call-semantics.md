# ADR-131: External call evaluation and optimization semantics

- **Status:** Proposed — pending Gate C owner approval (DO024)
- **Date:** 2026-12-15
- **Related:** ADR-126

## Proposal

External calls are impure and side-effecting. Arguments evaluate left-to-right
exactly once. Calls are not constant-folded, dead-call-eliminated or reordered
across observable effects. Generated C uses typed temporaries to enforce order.
Return conversions must match the approved ABI; no implicit truncation,
widening or pointer reinterpretation is allowed.
