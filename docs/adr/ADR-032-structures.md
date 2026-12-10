# ADR-032: Nominal structures and default initialization

- **Status:** **Approved for M07** — Development Order 008 §7; by-value ABI/addressability/named init extended by ADR-036/037
- **Date:** 2026-12-12
- **Related:** ADR-004, ADR-012, ADR-024, ADR-031

## Context

M07 introduces user-defined records for the student-management example. The
language needs a small, predictable aggregate model before unions, enums and
object-oriented features are considered.

## Decision

```c
struct Student {
    integer id;
    integer scores[3];
}
```

French uses `structure`. A structure is a top-level item, declared before use.
Fields may be primitive types, strings, arrays or previously declared
structures. Field names are unique within the structure.

### Value semantics

- Structures are nominal (`StructId`); two structures with equal fields are not
  interchangeable.
- Structure values copy on initialization and assignment
  (`define Point copy = point;`, `point = other;`), matching C value semantics.
- A declaration without an initializer is allowed for structures and is
  recursively zero-initialized: integers/floats become zero, booleans false,
  characters zero, strings empty, arrays/structures recursively zero.
- Initializer lists are positional and require exactly one element per field
  (`{1, 2}`, nested `{{1, 2}, {3, 4}}`). Designated/named initialization is not
  implemented.
- A structure value may be copied from an expression of the same structure
  type. Comparing structures (`==`, `<`, ...) is not supported.

### Restrictions

- Pointer fields are rejected (`E-T0031`): null-pointer initialization is not
  defined yet, so a zero-initialized pointer field would be unsafe.
- Recursive by-value structures are rejected through unknown-type/order rules.
- Structure parameters and structure returns are rejected (`E-T0032`) until an
  aggregate ABI is approved; arrays follow the same rule.
- Empty structures, duplicate fields, duplicate structure names, unknown
  structures and unknown fields are rejected.
- Structures larger than 1 MiB are rejected.

### Pointer integration

`Pointer<Student>` is a normal pointer type. `PointerValue(pointer).field` reads
and writes a member through a pointer. Pointer fields, pointer arrays and
pointer arithmetic remain deferred.

## Consequences

Structures are plain C-compatible values with no identity, vtable or hidden
state. The ABI stays trivial for the supported subset. Aggregate function
boundaries remain an explicit future decision rather than an accidental ABI.
