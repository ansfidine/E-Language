# ADR-043: Pointer arithmetic and dynamic arrays

- **Status:** **Partially approved** — checked exact-base heap-pointer indexing is implemented (ADR-051); unrestricted arithmetic, ordering, subtraction, decay and dynamic arrays remain proposed/deferred
- **Date:** 2026-12-12
- **Related:** ADR-031, ADR-036, ADR-039, ADR-041

## Proposed decision

### Pointer arithmetic

If approved, only within a single array allocation/object:

- `advance(pointer, count)`;
- `retreat(pointer, count)`;
- `distance(first, last)`;
- checks: pointer provenance, array bounds, element size multiplication
  overflow, one-past-end rules;
- no arithmetic on null, freed or unrelated pointers;
- no implicit array decay.

### Dynamic arrays

Distinguish raw pointers from a future length-aware array value:

- raw pointer: address + provenance, no length;
- dynamic array value: pointer + length + capacity + ownership metadata;
- indexing on a dynamic array is bounds-checked;
- passing a dynamic array by value follows explicit copy/move rules;
- no implicit conversion between fixed arrays, dynamic arrays and pointers.

C interoperability requires an explicit boundary and documented layout.

## Consequences

Pointer arithmetic is powerful but hard to check. Length-aware dynamic arrays
are safer and should be preferred for educational code. Both require separate
approval and must not be introduced implicitly.

## Non-goals

General arbitrary pointer arithmetic, pointer tagging, implicit decay,
automatic bounds metadata for raw C pointers and complete invalid-access
detection.
