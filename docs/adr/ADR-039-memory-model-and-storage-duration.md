# ADR-039: Memory model and storage duration

- **Status:** **Proposed** — DO011 design phase; not implemented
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
- dynamic: explicit allocation/deallocation (future);
- aggregate value: lifetime of the containing object; copies are independent;
- borrowed pointer: non-owning reference, target must outlive use;
- owning pointer: explicit owner responsible for deallocation;
- null: points to no object;
- invalid/expired: target lifetime ended or storage freed.

### Pointer classes

Borrowed and owning pointers are distinct. Aggregate assignment is shallow:
pointers are copied, never deep-copied. Ownership transfer requires an explicit
move; copying an owning pointer without a move/clone is rejected once ownership
is implemented.

### No hidden allocation/GC

No automatic heap allocation, tracing GC, reference counting or hidden deep
copy is introduced. Allocation failure and deallocation are explicit.

## Consequences

The model preserves native C17 execution and educational clarity. It requires
owner approval for null, ownership syntax, allocation and pointer-containing
aggregates before implementation.

## Non-goals

Tracing GC, thread-safety guarantees, automatic lifetime extension, implicit
ownership inference and complete invalid-access detection.
