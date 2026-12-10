# ADR-011: Floating-point representation

- **Status:** **Proposed** — requires owner approval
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

## Consequences

- Generated C uses `float`/`double`; results are reproducible on IEEE-754
  hardware.
- Teachers can discuss precision honestly (binary32 has ~7 decimal digits).
- Decimal formatting in `ecrire` remains a separate open question (`OQ-11`).

## Trade-offs and alternatives

| Alternative | Trade-off |
|---|---|
| Software decimal (base-10) | Better for money, but no native C mapping and slower; out of scope for v1 |
| Extended precision (`long double`) | Platform variance; rejected |
| Undefined rounding | Rejected: not teachable |

## Approval required

Approve IEEE-754 binary32/binary64 and the no-fast-math rule before code
generation for floating-point types.
