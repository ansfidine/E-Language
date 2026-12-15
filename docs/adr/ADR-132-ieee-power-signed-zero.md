# ADR-132: IEEE signed-zero correction for MathPow

- **Status:** Proposed — pending Gate C owner approval (DO024)
- **Date:** 2026-12-15
- **Related:** ADR-118, MATH_API_CONTRACT_DO023.md

## Proposal

Correct the DO023 zero-base wording to IEEE signed-zero behavior:
`(+0)^positive = +0`, `(-0)^odd positive integral = -0`,
`(-0)^even positive integral = +0`, zero exponent = 1, and zero base with
negative exponent = pole. Implementation, tests and fixtures update only after
approval.
