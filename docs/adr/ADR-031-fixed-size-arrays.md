# ADR-031: Fixed-size arrays

- **Status:** **Approved for M07** — Development Order 008 §6; aggregate ABI/copy/addressability extended by ADR-036/037
- **Date:** 2026-12-12
- **Related:** ADR-004, ADR-010, ADR-013, ADR-029

## Context

E needs aggregate storage for the student-management milestone without
introducing dynamic allocation, VLAs or pointer arithmetic. The Master
Specification reserves dynamic memory for a later phase.

## Decision

### Syntax

```c
define integer values[3];                 /* zero-initialized */
define integer values[3] = {10, 20, 30};
define integer matrix[2][3] = {{1, 2, 3}, {4, 5, 6}};
```

French uses `definir`. A dimension is a positive compile-time integer constant
expression. The approved type notation is written on the declared name, not on
the type (`integer[3] values` is rejected).

### Semantics

- `N` must be `> 0` and the total aggregate footprint must not exceed 1 MiB
  (implementation limit).
- Multidimensional arrays are nested arrays, lowered in row-major C order.
- Initializer lists are positional and require exactly one element per slot;
  nested arrays use nested braces and cannot be flattened.
- Arrays may be default-initialized only when the initializer is omitted:
  every scalar becomes zero, every string becomes the empty string and every
  nested aggregate is recursively zero-initialized.
- Indexing accepts the integer family and `character`; the index is converted
  to a checked runtime index. Constant negative or out-of-range indices are
  compile-time errors (`E-T0027`). Non-constant indices are checked at runtime
  (`E-R0010`).
- Array bounds are part of the type; equivalent element/length pairs share one
  interned `TypeId`.

### Deferred

- variable-length arrays, dynamic arrays and allocation;
- array assignment/copy, array-to-pointer decay and pointer arithmetic;
- array parameters and array returns (owner-approved ABI required);
- arrays containing pointers (null-pointer initialization is not defined).

## Consequences

Arrays are values with fixed layout. No heap, no hidden allocation and no
runtime length is introduced. Index checks are deterministic and localized.
