# ADR-013: Literal typing

- **Status:** **Approved** — context-typed literals with range checking
  (Development Order 005)
- **Date:** 2026-12-10
- **Authority:** Development Order 002, §7
- **Supersedes:** —

## Context

The lexer preserves literal text. The language must decide how integer and
floating literals acquire types, because C's rules (suffixes, first-fitting-type
selection, implicit narrowing) are subtle and surprising for beginners.

## Decision (proposed)

### Integer literals

- Decimal digits only (no suffixes in the initial release).
- A literal is an **untyped integer constant** until type checking.
- In a typed context (initializer, argument, assignment) it must fit the
  target integer type's range, otherwise a compile-time diagnostic is emitted.
- Without a typed context, the default type is `entier` / `integer`
  (signed 32-bit); a value outside that range is an error rather than silently
  widening.
- Constants are evaluated at compile time with the same wrapping rules as
  runtime (ADR-010).

### Floating literals

- A literal is an **untyped floating constant** until type checking.
- In a context typed `decimal` it is rounded once to binary32; in a `double`
  context to binary64.
- Without a typed context, the default type is `double` (matching C and
  avoiding unnecessary precision loss).
- Out-of-range magnitudes produce a compile-time diagnostic.
- No suffixes in the initial release (`f`, `d` suffixes require approval).

### Default type without an expected type

- An integer literal with no typed context is `entier` / `integer` (signed
  32-bit). A value outside that range is a compile-time error, not a silent
  widening to `long`.
- A floating literal with no typed context is `double` (binary64).
- Constants are evaluated at compile time under the same overflow policy as
  runtime (ADR-010), including checked-overflow diagnostics if Option A is
  approved.

### Boundaries and unary negation

- The minimum signed values require explicit treatment: for `entier`, the
  magnitude `2147483648` exceeds the positive i32 range. `-2147483648` cannot be
  recognised by parsing the literal alone.
- Proposed rule: unary minus applied directly to an integer literal is folded
  at compile time, and the negative value is range-checked against the target
  type. The alternative (requiring a wider context) must be compared before
  approval. Unary operators are not yet implemented.
- Required tests before implementation: minimum value of each signed type,
  one-past-minimum value, unary negation of the minimum, `INT_MIN / -1`, and
  out-of-range literal diagnostics in both language modes.

### Other literals

- String and character literals are typed by their literal kind (ADR-012 for
  strings; character semantics pending `OQ-18`).
- Boolean literals are implemented. Null literals are contextually typed as
  pointers and implemented in DO012 (ADR-040).

## Consequences

- `define integer x = 19;` and `define decimal d = 3.14;` are accepted with
  range/precision checks.
- `define integer x = 3_000_000_000;` is an error (out of range) rather than a
  silent switch to `long`.
- Constant evaluation and runtime overflow behaviour agree by construction
  (both follow ADR-010, not implicit wrapping).
- The AST keeps literal text; typing happens in M04.

## Trade-offs and alternatives

| Alternative | Trade-off |
|---|---|
| C-style first-fitting type + suffixes | Familiar, but surprising and error-prone for beginners |
| Always default to `entier`, floats to `double` | Simple, but rejects large literals that would fit `long` contexts |
| Context-only typing (no default) | Explicit, but verbose and awkward in expressions |

## Implementation status

The context-typing rules and defaults are approved and implemented in M04.2,
including range checks and minimum-integer folding. Suffixes remain unapproved.
