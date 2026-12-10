# ADR-010: Integer types, widths and overflow semantics

- **Status:** **Proposed — revision required** (overflow model under review)
- **Date:** 2026-12-10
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
  expressions: compile-time diagnostic; runtime: trap — exact mechanism to be
  specified with the runtime milestone).
- Shift semantics that depend on width are **PENDING** and must be specified
  before shifts are implemented.
- Integer literals are range-checked against their target type (ADR-013).
- **Signed overflow is never undefined behaviour and never silently wraps in
  generated C.** The overflow policy is selected below.

## Overflow model options (revision requested)

| Option | Behaviour | Educational consequence | Implementation / C consequence |
|---|---|---|---|
| **A. Checked arithmetic (recommended)** | Overflow of `+`, `-`, `*` produces a localized error: compile-time for constants, runtime trap for dynamic values | Errors are visible and predictable; students learn that finite types have limits | Lower with overflow builtins (`__builtin_add_overflow`, …) or widen-and-compare; runtime trap support in the ELib/runtime milestone |
| B. Defined two's-complement wrapping | Overflow wraps deterministically | Predictable but silent; can hide logic bugs | Requires `-fwrapv` or explicit unsigned arithmetic; constant folding must wrap identically |
| C. Explicit wrapping operators + checked default | Normal operators are checked; dedicated wrapping operations opt in | Best long-term teaching story, but adds vocabulary and syntax that are not approved | Both lowering paths; more parser/type work; deferred until vocabulary approval |

**Recommendation:** Option **A** for the initial implementation. Option C may be
added later through a separate ADR once wrapping-operation vocabulary is
approved. Option B is rejected as the default because it silently hides errors.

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

## Approval required

Approve the widths and **select the overflow model** (A, B, or C). Until
approved, no integer code generation or constant folding may be implemented.
