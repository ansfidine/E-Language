# ADR-066: Restricted dynamic arrays as an ELib collection

- **Status:** **Approved and implemented (DO017)**
- **Date:** 2026-12-12
- **Related:** ADR-041, ADR-043, ADR-051, ADR-057, ADR-065

## Decision

`elib.collection` provides the approved bilingual vocabulary:
`TableauDynamique`/`DynamicArray`, `TableauCreer`/`ArrayCreate`,
`TableauAjouter`/`ArrayAppend`, `TableauTaille`/`ArrayLength`,
`TableauCapacite`/`ArrayCapacity`,
`TableauRedimensionner`/`ArrayResize`, `TableauLiberer`/`ArrayFree`.

The type is a restricted compiler-assisted abstraction, not a general generic:

- `DynamicArray<T>` has `T* data`, logical `length` and allocated `capacity`.
- Creation for DO017 is allocation-free with capacity zero only; nonzero
  creation remains a pending contract and is rejected.
- Append and resize use checked geometric growth (doubling), preserve the
  descriptor on failure, and initialize newly exposed elements.
- Element access checks logical length in debug and release.
- Descriptors are values but cannot be copied, passed/returned by value,
  embedded in fields/fixed arrays, or produced by memory-copy operations.
- Mutation requires explicit typed-pointer access; typed pointers to descriptors
  are allowed as the restricted mutable-reference mechanism and only for
  approved collection operations.
- Element addresses escape is rejected. Element types initially exclude
  pointers, pointer-containing structures and nested dynamic arrays.
- Release is explicit and resets the descriptor. No garbage collection,
  destructor, reference counting, move semantics or automatic ownership
  transfer is introduced.

## Deferred

Nonzero creation semantics, exact permanent signatures, pointer-valued
elements, nested arrays, deep copy, stable element addresses, descriptor fields
inside aggregates and general user generics remain pending.
