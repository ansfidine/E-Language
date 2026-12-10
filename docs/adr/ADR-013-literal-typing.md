# ADR-013: Literal typing

- **Status:** **Proposed** — requires owner approval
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

### Other literals

- String and character literals are typed by their literal kind (ADR-012 for
  strings; character semantics pending `OQ-18`).
- Boolean and null literals remain reserved; their typing is not yet approved
  (`OQ-17`).

## Consequences

- `define integer x = 19;` and `define decimal d = 3.14;` are accepted with
  range/precision checks.
- `define integer x = 3_000_000_000;` is an error (out of range) rather than a
  silent switch to `long`.
- Constant evaluation and runtime wrapping agree by construction.
- The AST keeps literal text; typing happens in M04.

## Trade-offs and alternatives

| Alternative | Trade-off |
|---|---|
| C-style first-fitting type + suffixes | Familiar, but surprising and error-prone for beginners |
| Always default to `entier`, floats to `double` | Simple, but rejects large literals that would fit `long` contexts |
| Context-only typing (no default) | Explicit, but verbose and awkward in expressions |

## Approval required

Approve the context-typing rules and defaults before literal type checking is
implemented.
