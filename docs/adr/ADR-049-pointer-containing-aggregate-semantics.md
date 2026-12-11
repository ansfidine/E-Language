# ADR-049: Pointer-containing aggregate semantics

- **Status:** **Implemented (DO014 Phase B)**
- **Date:** 2026-12-12
- **Related:** ADR-036, ADR-037, ADR-039, ADR-040, ADR-042, ADR-048, ADR-050

## Decision

- Structure fields may have typed pointer types, including self and mutual
  references.
- Pointer fields require explicit initialization with null or a compatible
  pointer value in positional or named initializers.
- `define Struct value;` is rejected when the aggregate contains pointer fields
  anywhere in its by-value layout (`E-T0058`). Pointer-free aggregate default
  initialization is unchanged.
- Omitted named fields remain missing-initializer errors; the compiler never
  inserts an implicit null for a pointer field.
- Initializer expressions execute in source order; pointer assignment is
  shallow.
- Pointer fields are ordinary addressable storage. `PointerAddress(value.field)`
  produces the correct nested pointer type.
- Reading or writing through a pointer field receives the mandatory runtime null
  check for every dereference.
- Heap allocation preserves native uninitialized-storage semantics; allocating a
  pointer-containing structure does not initialize its fields.
- Shallow aggregate copies copy pointer values. They do not allocate, deep-copy,
  transfer ownership, repair aliases or release the destination's former
  pointee.
- Reallocating a pointer-containing structure preserves stored field bytes while
  native reallocation is valid. It does not repair self-references or links to
  the old address. A moved node referenced by other nodes requires explicit
  programmer updates and is not automatically relocated.
- Pointer arrays, pointer arithmetic/indexing, dynamic arrays, general pointer
  equality and implicit pointer defaults remain deferred.

## Layout

Pointer fields contribute the authoritative 8-byte size and alignment.
Pointee size does not contribute to the containing structure. Existing natural
alignment, padding, checked arithmetic and aggregate limits apply. Generated C
asserts size, alignment and field offsets.
