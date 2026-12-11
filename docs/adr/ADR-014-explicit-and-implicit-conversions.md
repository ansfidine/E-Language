# ADR-014: Explicit and implicit conversions

- **Status:** **Approved** — explicit bilingual conversion syntax adopted
  (Development Order 005)
- **Date:** 2026-12-10
- **Authority:** Development Order 002, §7
- **Supersedes:** —

## Context

Implicit conversions are a major source of silent bugs. E must decide which
conversions are implicit (safe/ widening), which require explicit syntax, and
which are forbidden.

## Decision (proposed)

### Implicit conversions (value-preserving only)

| From | To | Rationale |
|---|---|---|
| `court` (i16) | `entier` (i32), `long` (i64) | Widening |
| `entier` (i32) | `long` (i64) | Widening |
| `octet` (u8) | `entier`, `long` | Value-preserving widening |
| `entier` (i32) | `double` (binary64) | Exact: binary64 holds all i32 exactly |
| `decimal` (binary32) | `double` (binary64) | Exact widening |
| integer literals | any integer type they fit | Per ADR-013 |

### Explicit conversions only

- `double` → `decimal` (narrowing)
- `double`/`decimal` → any integer type
- `long` → `entier` / `court` / `octet`
- `entier` → `decimal` (binary32 cannot represent all i32 exactly)
- `long` → `double` (loss beyond 2^53)
- Any pointer conversion

The explicit conversion syntax is **approved** and implemented in M04.2;
traditional C-style casts are not an alternative public syntax.

### Forbidden implicitly

- Any narrowing conversion listed above.
- Conversions between `booleen`/`boolean` and numeric types.
- Conversions between pointer types (null is contextually typed only; there is no general pointer cast).

## Approved conversion syntax

```c
definir entier age = convertir<entier>(valeur);
```

```c
define integer age = convert<integer>(value);
```

Approved rules:

- `convertir` / `convert` are reserved conversion keywords with one canonical AST
  form.
- Floating-point-to-integer conversion truncates toward zero.
- Out-of-range integer conversions are rejected.
- NaN or infinity converted to an integer is rejected.
- Pointer conversions are rejected until approved.
- Booleans do not silently convert to numeric values.
- The generic-looking `<type>` parser accounts for the `>>` disambiguation used
  by `Pointer<T>`.
- Conversion syntax is independent of the implicit-conversion policy above.

## Consequences

- `define decimal d = 3.14;` is accepted because the literal is typed in
  context (ADR-013), not because `double` narrows implicitly.
- No silent precision or range loss.
- Explicit conversions are available through the approved syntax; invalid
  conversions are rejected with localized diagnostics.

## Trade-offs and alternatives

| Alternative | Trade-off |
|---|---|
| C-style implicit conversions | Familiar but allows silent narrowing; rejected |
| All conversions explicit | Safest, but verbose for harmless widening |
| `as`-style cast keyword | A candidate for approval; not yet decided |

## Implementation status (M04.2)

The widening table, explicit-only list and approved `convertir<T>` / `convert<T>`
syntax are implemented in the parser and type checker. Conversion diagnostics
are localized and tested. Numeric semantics remain those of ADR-010/011/013;
future pointer/string conversions require separate approval.
