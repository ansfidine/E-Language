# ADR-011: Floating-point representation

- **Status:** **Approved** — IEEE-754 binary32/binary64 (Development Order 005)
- **Date:** 2026-12-10
- **Authority:** Development Order 002, §7
- **Supersedes:** —

## Context

The approved type names include `decimal` and `double`, but their precision,
rounding and special-value behaviour are unspecified. An educational language
must state these rules explicitly rather than inherit silent platform
variation.

## Decision (proposed)

| E type (fr/en) | Proposed representation | C type |
|---|---|---|
| `decimal` / `decimal` | IEEE-754 binary32 | `float` |
| `double` / `double` | IEEE-754 binary64 | `double` |

- Rounding: round-to-nearest, ties-to-even.
- Special values: `+∞`, `−∞` and `NaN` follow IEEE-754; comparisons follow IEEE
  (`NaN` is not equal to anything, including itself).
- No extended-precision intermediates: operations are performed at their
  declared precision.
- No fast-math transformations: the compiler must not enable options that
  change IEEE results (`-ffast-math` or equivalent is forbidden).
- Float literals are typed per ADR-013.
- Conversion rules are per ADR-014.

## Special values and division by zero (proposed)

- `decimal` and `double` follow IEEE-754 for special values:
  - `+∞`, `−∞`, and `NaN` are representable.
  - `NaN` is not equal to anything, including itself; ordered comparisons with
    `NaN` are false.
  - `+0.0` and `−0.0` are distinct for division and sign purposes but compare
    equal.
- Floating-point division by zero follows IEEE-754: a non-zero numerator yields
  a signed infinity, and `0.0 / 0.0` yields `NaN`. It is not a trap unless the
  owner chooses a checked model; this must be explicit before implementation.
- Operations do not use fast-math or reassociation; compiler optimisations must
  preserve IEEE results.

## Consequences

- Generated C uses `float`/`double`; results are reproducible on IEEE-754
  hardware.
- Teachers can discuss precision honestly (binary32 has ~7 decimal digits).
- Decimal formatting in `afficher`/`display` remains a separate open question
  (`OQ-11`).

## Trade-offs and alternatives

| Alternative | Trade-off |
|---|---|
| Software decimal (base-10) | Better for money, but no native C mapping and slower; out of scope for v1 |
| Extended precision (`long double`) | Platform variance; rejected |
| Undefined rounding | Rejected: not teachable |

## Implementation status

The IEEE-754 binary32/binary64 representation and no-fast-math rule are approved
and implemented in the M04.2 type checker. Runtime code generation and exact
formatting remain M05.
