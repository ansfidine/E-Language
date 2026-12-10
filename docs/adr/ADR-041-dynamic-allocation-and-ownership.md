# ADR-041: Dynamic allocation and ownership

- **Status:** **Proposed** — owner approval required; not implemented
- **Date:** 2026-12-12
- **Related:** ADR-012, ADR-039, ADR-040, ADR-042

## Proposed decision

- Allocation is explicit; no implicit heap allocation for aggregates/strings.
- Allocators return owning pointers; borrowed pointers are derived explicitly.
- Allocation failure returns null and is observable.
- Zero-sized allocation returns null.
- Size arithmetic is checked; alignment is at least natural element alignment.
- Reallocation failure preserves the original allocation.
- Freeing null is a no-op; double free/use after free are debug-checked when
  instrumentation is enabled, otherwise unsupported behavior.
- No GC or automatic scope-based free.
- Ownership move is explicit; copying an owning pointer is rejected unless
  cloned/moved.
- Allocation library names remain proposals, not keywords.

Illustrative surface (not approved syntax):

```text
MemoireAllouer(count, size) -> owning pointer / null
MemoireLiberer(owner)
```

## Alternatives

Typed, byte-count and element-count allocation are compared in
`docs/architecture/MEMORY_LIBRARY.md`. Typed allocation is preferred long term
but requires a type-argument mechanism or contextual intrinsic typing.

## Consequences

Explicit ownership preserves C17 portability and educational value. Runtime
memory checking is optional instrumentation, not a safety guarantee.

## Non-goals

GC, automatic reference counting, implicit deep copy, thread-safe allocation
semantics and full invalid-access detection.
