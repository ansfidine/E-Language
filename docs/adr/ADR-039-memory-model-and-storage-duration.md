# ADR-039: Memory model and storage duration

- **Status:** **Approved and implemented for the DO013 subset** — explicit C-style model, null pointers, dynamic allocation, release and typed reallocation; pointer fields/arithmetic remain deferred
- **Date:** 2026-12-12
- **Related:** ADR-005, ADR-012, ADR-024, ADR-036, ADR-037

## Context

The implemented language has automatic storage, immutable string literals,
aggregate values and borrowed pointers. Dynamic storage, owning pointers, null
and pointer-containing aggregates require one coherent model.

## Proposed decision

### Storage durations

- automatic: function/block activation;
- static: program lifetime (string literals/static runtime tables);
- dynamic: explicit allocation/deallocation (implemented in DO013);
- aggregate value: lifetime of the containing object; copies are independent;
- borrowed pointer: non-owning reference, target must outlive use;
- null: points to no object (implemented in DO012);
- invalid/expired: target lifetime ended or storage freed.

### Pointer classes

`Pointeur<T>`/`Pointer<T>` is an ordinary C-style pointer. Ownership is a
programming responsibility, not a mandatory type-system property. There are no
mandatory owning/borrowed types, move operations, borrow checking, clone
requirements or automatic release. Aggregate assignment is shallow: pointer
values are copied and pointed-to objects are neither copied nor freed.

### No hidden allocation/GC

No automatic heap allocation, tracing GC, reference counting or hidden deep
copy is introduced. Allocation and release are explicit `elib.memory`
operations implemented in DO013.

## Consequences

The model preserves native C17 execution and educational clarity. Null,
allocation, release, typed reallocation and the live-allocation registry are
implemented. Pointer fields, pointer arrays, pointer arithmetic/indexing,
dynamic arrays, general generics and ownership/borrowing types remain
separately gated.

## Non-goals

Tracing GC, thread-safety guarantees, automatic lifetime extension, implicit
ownership inference and complete invalid-access detection.
