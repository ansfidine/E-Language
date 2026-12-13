# ADR-119: Mathematical numerical model

- **Status:** Proposed — pending Gate C owner approval (DO023)
- **Date:** 2026-12-14
- **Related:** ADR-117, ADR-118, MATH_API_CONTRACT_DO023.md

## Proposal

Use per-operation accuracy contracts: exact integer/rounding operations, exact
decimal abs/min/max, sqrt ≤1 ULP, elementary functions ≤4 ULP or relative
2^-20 (absolute floor near zero), trig ≤8 ULP for moderate arguments with
documented degradation for large finite arguments. Bit-identical transcendental
results are not required across native libraries; classifications must match.
Reference fixtures use independently generated higher-precision values rounded
to binary32.
