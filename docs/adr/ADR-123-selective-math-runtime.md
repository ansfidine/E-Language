# ADR-123: Selective mathematical runtime emission

- **Status:** Accepted — DO024 Gate A/B
- **Date:** 2026-12-15
- **Related:** ADR-119, ADR-120

## Decision

Semantic analysis records whether a program needs the math core and/or decimal
math helpers. Codegen emits neither for unused imports/constants, core only for
integer/status operations, and core plus decimal helpers for decimal operations.
`-lm` is emitted only with decimal helpers.

## Consequences

Constants-only and integer-only programs no longer require `<math.h>` or the
native math library. Decimal behavior is unchanged.
