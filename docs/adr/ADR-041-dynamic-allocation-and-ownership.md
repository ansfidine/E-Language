# ADR-041: Dynamic allocation and ownership

- **Status:** **Approved and implemented (DO013)** for allocation, release and typed reallocation; the remaining surface stays deferred
- **Date:** 2026-12-12
- **Related:** ADR-012, ADR-039, ADR-040, ADR-042

## Approved decision

- Allocation is explicit; no implicit heap allocation for aggregates/strings.
- `MemoireAllouer<T>(count)` / `MemoryAllocate<T>(count)` is the implemented
  surface; `count` is an element count, not a byte count.
- Count types are `byte`, `short`, `integer` and `long`.
- A zero count returns null without allocation.
- Allocation failure returns null (`nul`/`null`) and is observable.
- Allocated storage is uninitialized native storage.
- Size arithmetic is checked; negative dynamic counts and multiplication
  overflow are explicit runtime errors (`E-R0015`), never wrapped into a
  smaller allocation.
- Freeing null is a no-op. Double free, interior release, release of automatic
  storage and unrecognized reallocation are controlled runtime errors.
- `MemoireReallouer<T>(pointer, count)` / `MemoryReallocate<T>(pointer, count)`
  is implemented. Reallocating null behaves like allocation; reallocating to
  zero releases and returns null; failure preserves the original allocation.
- The live-allocation registry is active in debug and release. Debug leak
  reporting is bounded, goes to stderr and does not change exit status.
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
| `MemoireTaille` | `MemorySize` | **Deferred** |
| `MemoireCopier` | `MemoryCopy` | **Deferred** |
| `MemoireDeplacer` | `MemoryMove` | **Deferred** |
| `MemoireRemplir` | `MemoryFill` | **Deferred** |

Implemented syntax:

```c
define Pointer<integer> p = MemoryAllocate<integer>(1);
if (p != null) { PointerValue(p) = 25; MemoryFree(p); p = null; }
```

## Alternatives

Typed, byte-count and element-count allocation are compared in
`docs/architecture/MEMORY_LIBRARY.md`. DO013 implements the restricted typed
surface through compiler-assisted ELib calls, not a general generics system.

## Consequences

Explicit C-style management preserves portability and educational value. The
registry detects double free, interior release and unrecognized reallocation,
but remains raw-address bookkeeping, not a complete temporal-safety guarantee.
Address reuse, use after free and pointers escaping to native C code can defeat
it.

## Non-goals

GC, automatic reference counting, implicit deep copy, thread-safe allocation
semantics, pointer arithmetic/indexing, pointer fields, dynamic arrays, general
generics and full invalid-access detection.
