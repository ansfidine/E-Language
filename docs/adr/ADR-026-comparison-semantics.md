# ADR-026: Comparison expression semantics

- **Status:** **Approved and implemented** — Development Order 007 §12
- **Date:** 2026-12-12
- **Related:** ADR-010, ADR-011, ADR-013, ADR-014

## Context

The lexer tokenized `== != < <= > >=` but the parser rejected them. DO007
requires deterministic comparison typing and results.

## Decision

- Every comparison yields `boolean`.
- Numeric operands use the approved value-preserving common-type rules and
  implicit widening. Matching widths and operand order are deterministic;
  literal typing is symmetric.
- Mixed numeric/float comparisons are allowed only where the existing rules
  permit value-preserving conversion (`long` to `double` remains rejected
  because precision may be lost).
- Boolean equality/inequality (`==`, `!=`) is supported; boolean ordering is
  rejected.
- Character comparisons compare Unicode scalar values (`uint32_t` code-point
  order) for all six operators.
- String equality/ordering and pointer comparisons remain deferred.
- Floating comparisons preserve IEEE-754 behavior. NaN is not equal to anything
  (including itself); `!=` is true.
- Comparisons are left-associative. Chained comparison intent is not
  introduced: `a < b < c` parses as `(a < b) < c` and is rejected because
  `boolean` and numeric operands are incompatible.
- Invalid operands produce `E-T0022`.

## Consequences

- Comparison expressions can be used directly as `if`/`while` conditions or
  assigned to `boolean` variables.
- No implicit conversion of numbers to booleans exists.
- String/pointer comparison requires a future approved ADR.
