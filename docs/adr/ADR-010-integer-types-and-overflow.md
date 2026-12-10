# ADR-010: Integer types, widths and overflow semantics

- **Status:** **Proposed** — requires owner approval
- **Date:** 2026-12-10
- **Authority:** Development Order 002, §7 (proposed architectural defaults)
- **Supersedes:** —

## Context

C leaves integer widths platform-dependent and signed overflow undefined. For
an educational language targeting reproducible behaviour across Linux, macOS and
Windows, both properties are problematic. The type names are approved; the
widths and overflow semantics are not.

## Decision (proposed)

| E type (fr/en) | Proposed representation | C type |
|---|---|---|
| `entier` / `integer` | signed 32-bit, two's complement | `int32_t` |
| `court` / `short` | signed 16-bit two's complement | `int16_t` |
| `long` / `long` | signed 64-bit two's complement | `int64_t` |
| `octet` / `byte` | unsigned 8-bit | `uint8_t` |

- Widths are **fixed** and platform-independent. `long` is 64-bit everywhere,
  even where C's `long` is 32-bit.
- Signed integer overflow (+ − ×) is **defined** as two's-complement wrapping.
  It is not undefined behaviour.
- Division by zero and overflow of `INT_MIN / -1` are errors (constant
  expressions: compile-time diagnostic; runtime: trap — exact mechanism to be
  specified with the runtime milestone).
- Shift semantics that depend on width are **PENDING** and must be specified
  before shifts are implemented.
- Integer literals are range-checked against their target type (ADR-013).

## Consequences

- Code generation must preserve wrapping semantics: either compile generated C
  with `-fwrapv` or emit explicit unsigned arithmetic for signed operations;
  the choice is an implementation detail to record in M05.
- Constant folding must wrap identically.
- Students get deterministic behaviour and can still be taught that **C**
  signed overflow is undefined — an explicit E-to-C teaching note.
- `long` differing from C's `long` must be documented in the migration guide.

## Trade-offs and alternatives

| Alternative | Trade-off |
|---|---|
| C-style platform widths | Matches C exactly, but breaks reproducibility and teaching determinism |
| Checked arithmetic (trap/diagnostic) | Safer, but changes performance and requires runtime support in v1 |
| Saturating arithmetic | Predictable but silently wrong for most algorithms |
| Undefined overflow (C) | Rejected for an educational language |

## Approval required

Approve widths and the wrapping rule, or select checked arithmetic. Until
approved, no integer code generation or constant folding may be implemented.
