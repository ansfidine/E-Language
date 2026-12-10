# ADR-037: Named initialization and addressable aggregate components

- **Status:** **Approved and implemented** — Development Order 010 §9
- **Date:** 2026-12-12
- **Owner decision:** colon-named initialization and addressable lvalues approved
- **Related:** ADR-031, ADR-032, ADR-036, ADR-038

## Context

Positional initialization was implemented in M07, but aggregate fields and
elements could not be addressed, and named initialization was deferred.

## Decision

### Named structure initialization

French:

```c
definir Point point = Point { x: 1, y: 2 };
```

English:

```c
define Point point = Point { x: 1, y: 2 };
```

Traditional C17 equivalent (pedagogical, not generated code):

```c
Point point = { .x = 1, .y = 2 };
```

- The syntax is `StructureName { field: expression, ... }`.
- Every field must be specified exactly once; missing fields are `E-T0046`,
  duplicates `E-T0045`, unknown fields `E-T0030`.
- Field expressions are type-checked against the nominal field type.
- Fields are materialized in **source order**, not declaration order. A named
  initializer is a temporary value with recursive initialization; nested named
  initializers and positional array lists are supported.
- Positional `{1, 2}` initialization remains valid.
- No implicit type inference, constructor syntax or mandatory qualifiers are
  introduced.

### Addressable aggregate components

`PointerAddress` accepts any writable lvalue:

French:

```c
PointeurAdresse(point.y)
PointeurAdresse(values[1])
PointeurAdresse(point.scores[0])
PointeurAdresse(PointeurValeur(pointer).field)
```

English:

```c
PointerAddress(point.y)
PointerAddress(values[1])
PointerAddress(point.scores[0])
PointerAddress(PointerValue(pointer).field)
```

Traditional C17 equivalent:

```c
&point.y
&values[1]
&point.scores[0]
&(*pointer).field
```

- Address-of a temporary (`PointerAddress(make().field)`) remains rejected.
- Provenance is propagated from the lvalue root:
  - local array/struct variable → local address, subject to escape rejection;
  - pointer dereference → caller/unknown pointee provenance;
  - nested index/member chains retain the root provenance.
- Returning a pointer to a local field/element (directly or through a local
  pointer) is rejected with `E-T0010`.
- Pointer fields and pointer arithmetic remain deferred.

### Evaluation and storage

- Named initializer field expressions and element initializer expressions are
  evaluated left-to-right, exactly once, and materialized immediately.
- Index expressions are evaluated once, bounds-checked immediately, and stored
  in `size_t` location temporaries before later nested indices or assignment
  right-hand sides.
- Reading an element/field and resolving a writable location share the same
  lvalue resolver.

## Consequences

Aggregate values can be constructed and manipulated naturally in both modes,
while lifetime safety remains conservative and explicit.
