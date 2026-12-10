# ADR-010: Integer types, widths and overflow semantics

- **Status:** **Approved and implemented** — checked integer arithmetic
  selected (Development Order 005), runtime contract finalized by Development
  Order 006
- **Date:** 2026-12-10 (revised 2026-12-11)
- **Authority:** Development Order 002 §7 and Development Order 003 §11
- **Supersedes:** The initial wrapping-by-default proposal in this ADR's first
  revision

## Context

C leaves integer widths platform-dependent and signed overflow undefined. For
an educational language targeting reproducible behaviour across Linux, macOS and
Windows, both properties are problematic. The type names are approved; the
widths are proposed, and the overflow model requires revision because the
educational objective favors predictable and **visible** errors.

## Decision (proposed)

| E type (fr/en) | Proposed representation | C type |
|---|---|---|
| `entier` / `integer` | signed 32-bit, two's complement | `int32_t` |
| `court` / `short` | signed 16-bit two's complement | `int16_t` |
| `long` / `long` | signed 64-bit two's complement | `int64_t` |
| `octet` / `byte` | unsigned 8-bit | `uint8_t` |

- Widths are **fixed** and platform-independent. `long` is 64-bit everywhere,
  even where C's `long` is 32-bit.
- Division by zero and overflow of `INT_MIN / -1` are errors (constant
  expressions: compile-time diagnostic; runtime: checked helper + localized
  runtime error and nonzero exit status).
- **Signed minimum remainder contract (approved, DO006):** for every supported
  signed width, `MIN / -1` and `MIN % -1` are checked-arithmetic errors
  (`E-R0006`, `E-R0007`). Native C lowering never evaluates these undefined
  operations. Unsigned `byte` division/remainder by zero is also checked.
- Shift semantics that depend on width are **PENDING** and must be specified
  before shifts are implemented.
- Integer literals are range-checked against their target type (ADR-013).
- **Signed overflow is never undefined behaviour and never silently wraps in
  generated C.** The overflow policy is selected below.

## Overflow model options (selected)

| Option | Behaviour | Status |
|---|---|---|
| **A. Checked arithmetic (selected)** | Overflow of `+`, `-`, `*` produces a localized error: compile-time for constants, runtime trap for dynamic values | **Approved and selected** |
| B. Defined two's-complement wrapping | Overflow wraps deterministically | Rejected as default |
| C. Explicit wrapping operators + checked default | Normal operators checked; dedicated wrapping operations opt in | Future; requires separate approval |

**Selected:** Option **A** — checked arithmetic by default. Option C may be added
later through a separate ADR once wrapping-operation vocabulary is approved.
Option B is rejected because it silently hides errors.

## Consequences

- Code generation must not rely on undefined signed overflow; checked lowering
  is required even if a future C compiler changes behaviour.
- Constant folding must use the same policy as runtime, so compile-time and
  runtime results never diverge.
- The runtime milestone must define trap/abort/exit behaviour for dynamic
  overflow errors; until then, constant-expression checks are still required.
- Students can still be taught that **C** signed overflow is undefined — an
  explicit E-to-C teaching note.
- `long` differing from C's `long` must be documented in the migration guide.
- Performance cost of checked arithmetic is accepted for the educational
  target; release-mode optimisation must not remove the checks.

## Implementation requirements

M04.2 performs compile-time constant checks for overflow, division/remainder by
zero, `INT_MIN / -1` / `INT_MIN % -1`, unary negation and literal ranges.

M05 implements runtime enforcement for non-constant expressions through
generated C17 helpers (`ec_add_*`, `ec_sub_*`, `ec_mul_*`, `ec_div_*`,
`ec_rem_*`, `ec_neg_*`). GCC/Clang use `__builtin_*_overflow`; a portable
pre-checked fallback is emitted for other compilers and can be forced with
`-DEC_FORCE_PORTABLE_ARITH` for sanitizer validation. The generated C never
performs the undefined signed operation before reporting an error. Runtime
failures use stable `E-R0001`…`E-R0009` diagnostics, the original EC file/line,
and a nonzero exit status. Sanitizer tests cover builtin and portable paths.
