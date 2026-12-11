# ADR-041: Dynamic allocation and ownership

- **Status:** **Architecture approved; implementation deferred to DO013**
- **Date:** 2026-12-12
- **Related:** ADR-012, ADR-039, ADR-040, ADR-042

## Approved decision

- Allocation is explicit; no implicit heap allocation for aggregates/strings.
- `MemoireAllouer<T>(count)` / `MemoryAllocate<T>(count)` is the approved future
  surface; `count` is an element count, not a byte count.
- Allocation failure returns null (`nul`/`null`) and is observable.
- Size arithmetic is checked; alignment is at least natural element alignment.
- Zero-sized allocation policy is still to be finalized in DO013.
- Freeing null is a no-op. Detailed invalid/repeated/interior release behavior
  remains a DO013 proposal.
- No GC, reference counting or automatic scope-based free.
- Ordinary `Pointer<T>` carries **no mandatory ownership type, move operation
  or borrow syntax**. Ownership remains a documented programming
  responsibility.
- The memory API names are library names, not language keywords:

| French | English |
| --- | --- |
| `MemoireAllouer` | `MemoryAllocate` |
| `MemoireReallouer` | `MemoryReallocate` |
| `MemoireLiberer` | `MemoryFree` |
| `MemoireTaille` | `MemorySize` |
| `MemoireCopier` | `MemoryCopy` |
| `MemoireDeplacer` | `MemoryMove` |
| `MemoireRemplir` | `MemoryFill` |

Illustrative future syntax (not executable in DO012):

```c
define Pointer<integer> p = MemoryAllocate<integer>(1);
if (p != null) { PointerValue(p) = 25; MemoryFree(p); p = null; }
```

## Alternatives

Typed, byte-count and element-count allocation are compared in
`docs/architecture/MEMORY_LIBRARY.md`. Typed allocation is preferred long term
but requires a type-argument mechanism or contextual intrinsic typing.

## Consequences

Explicit C-style management preserves portability and educational value. DO012
implements null, making allocation failure representable, but does **not**
implement allocation or release. Runtime allocation tracking is optional future
instrumentation, not a safety guarantee.

## Non-goals

GC, automatic reference counting, implicit deep copy, thread-safe allocation
semantics and full invalid-access detection.
