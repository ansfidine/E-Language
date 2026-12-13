# ADR-118: Mathematical edge-case semantics

- **Status:** Proposed — pending Gate C owner approval (DO023)
- **Date:** 2026-12-14
- **Related:** ADR-117, MATH_API_CONTRACT_DO023.md

## Proposal

Freeze signed-minimum absolute overflow, min/max signed-zero behavior, pow edge
cases (`0^0=1`, zero negative exponent pole, negative base fractional exponent
domain), sqrt negative domain, radians, tangent no-epsilon pole policy,
log/log10 domain/pole split and exp overflow/underflow behavior. Non-finite
operands/results are rejected. Rounding is halfway away from zero. No silent
invalid result is allowed.
