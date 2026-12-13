# ADR-116: Restricted numeric dispatch

- **Status:** Proposed — pending Gate C owner approval (DO023)
- **Date:** 2026-12-14
- **Related:** ADR-115, MATH_API_CONTRACT_DO023.md

## Proposal

Only `MathAbs`, `MathMin` and `MathMax` use compiler-known dispatch across
`integer`, `long` and `decimal`. Min/max require same-type operands. Mixed types
are rejected; no implicit widening or user overloading is added. Metadata uses
restricted `numeric`/`pointer<numeric>` tokens for these operations.
