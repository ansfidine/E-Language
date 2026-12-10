# ADR-005: Pointer syntax and intrinsics

- **Status:** Accepted
- **Date:** 2026-12-10
- **Authority:** Master Development Specification v1.0 §9
- **Supersedes:** —

## Context

Pointers are fundamental to E Language's mission: students must understand
addresses and indirection before moving to C. Raw C pointer notation (`*`, `&`)
was considered too cryptic as the initial syntax, but the underlying concepts
must remain real.

## Decision

Approved vocabulary:

| Concept | French | English | C |
|---|---|---|---|
| Pointer type | `Pointeur<T>` | `Pointer<T>` | `T *` |
| Address-of | `PointeurAdresse(x)` | `PointerAddress(x)` | `&x` |
| Dereference | `PointeurValeur(p)` | `PointerValue(p)` | `*p` |

Rules:

- `PointerAddress` requires a modifiable lvalue operand; it yields `Pointer<T>`.
- `PointerValue` yields a typed **lvalue**, readable and writable.
- Both are typed **compiler intrinsics**, not library functions; user
  redefinition is an error.
- Traditional C pointer notation is outside the approved initial syntax.
- Pointer arithmetic, casts, void pointers, const pointers and pointer
  comparisons are not approved (`OQ-16`).

## Consequences

- The parser must disambiguate `Pointeur<T>` from comparison expressions in
  type position (strategy pending, `OQ-16`).
- Codegen lowers to `&` and `*` with real aliasing semantics.
- The reference program (write through pointer, then read the original
  variable) is an aliasing acceptance test.
- Pointer concepts remain fully visible: no hidden references or GC-managed
  handles.

## Alternatives considered

| Alternative | Why rejected |
|---|---|
| Raw C `*`/`&` only | Poor initial readability; the project exists to simplify syntax |
| Reference types with automatic lifetime | Hides pointer mechanics; conflicts with the C transition mission |
| Function-style `pointer_of(x)` / `value_of(p)` in the standard library | Would not be intrinsics; hides typing and lowering from the compiler |
