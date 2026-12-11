# ELib Memory Library — `elib.memory` (DO013)

**Status:** Implemented in DO013 for the approved subset. The public names are
ELib library exports, **not** lexer keywords. French `memoire.eh` and English
`memory.eh` resolve to one canonical module and one shared native runtime.

## 1. Canonical module and headers

| Item | Value |
|---|---|
| Canonical module | `elib.memory` |
| French header | `memoire.eh` |
| English header | `memory.eh` |
| Module metadata | `elib/memory/module.toml` |
| Shared implementation | compiler-assisted native runtime |

A French program includes `#inclure<memoire.eh>`; an English program includes
`#include<memory.eh>`. A header from the other language is diagnosed with
`E-S0009`. Importing the module more than once diagnoses a warning `E-S0008`
and loads the canonical module only once.

## 2. Implemented public surface

| French | English | Signature |
|---|---|---|
| `MemoireAllouer<T>` | `MemoryAllocate<T>` | `(count) -> Pointer<T>` |
| `MemoireLiberer` | `MemoryFree` | `(pointer) -> void` |
| `MemoireReallouer<T>` | `MemoryReallocate<T>` | `(pointer, count) -> Pointer<T>` |

The type argument is a restricted typed ELib call, not a general generics
system. It is accepted only for the memory-module exports above.

## 3. Allocation

- `count` is an element count, not a byte count.
- Accepted count types: `byte`, `short`, `integer`, `long`.
- A zero count returns null without calling the allocator.
- Allocated storage is native uninitialized storage (`malloc` semantics).
- Allocation failure returns null; callers must check.
- Signed count values are checked at runtime; a negative count is `E-R0015`.
- `count * sizeof(T)` is checked against `SIZE_MAX`; overflow is `E-R0015`.
- There is no arbitrary small heap limit. The only limits are the native
  allocator, the checked size arithmetic and generated-code resource limits.
- The element type must have a non-empty native layout. `void`, pointers,
  arrays and types without a native layout are rejected with `E-T0051`.

## 4. Release

- `MemoryFree(pointer)` releases a live base allocation.
- `MemoryFree(null)` / `MemoireLiberer(nul)` is a no-op.
- Releasing a pointer that is not a live base allocation is `E-R0013`.
- Double free, interior release, a pointer from another allocation and a
  pointer to automatic storage are rejected by the runtime registry.
- A statically known pointer to automatic or interior storage is rejected at
  compile time with `E-T0052`.
- Release does not null the variable and does not invalidate other aliases
  statically. Using a freed pointer remains the programmer's responsibility;
  the registry can only detect what it can recognize by base address.

## 5. Reallocation

`MemoryReallocate<T>(pointer, count)` follows the approved policy:

| Input | Behavior |
|---|---|
| `pointer == null` | Behaves like allocation |
| `count == 0` | Releases the allocation and returns null |
| Same size | Normal native reallocation; pointer may be unchanged |
| Different size | Normal native reallocation; first elements are preserved |
| Incompatible `T` | Controlled error `E-T0002` at compile time when statically known |
| Unrecognized pointer | Runtime error `E-R0014` |
| Allocation failure | Returns null and **preserves the original allocation** |
| Size overflow | Runtime error `E-R0015`; original allocation remains live |
| Metadata/registry failure | Runtime error `E-R0016` |

The registry is updated only after a successful native reallocation. On
failure, the original record is unchanged. Assigning the null result back to
the only pointer variable loses the handle to the preserved allocation; this is
the usual C `realloc` responsibility and is documented rather than guessed.

## 6. Live-allocation registry

The registry is active in **debug and release** builds. It stores:

- base address;
- requested byte size;
- element count and element size;
- natural alignment;
- a non-cryptographic type tag and the element type name;
- source file and line.

Registry operations are linear scans in DO013. The registry is raw-address
bookkeeping, not a complete temporal-safety system.

## 7. Debug leak reporting

In debug builds (`EC_DEBUG=1`), a process-exit hook reports unreleased
allocations to **stderr**:

- total allocation count and requested bytes;
- at most eight records with source location and type;
- a bounded summary for the remainder.

Leak reporting does not change the process exit status. Release builds keep the
registry checks but do not install the leak-report hook.

## 8. Diagnostics

| Code | Meaning |
|---|---|
| `E-S0008` | Duplicate memory-module import (warning) |
| `E-S0009` | Header language mismatch |
| `E-T0050` | Allocation count is not a non-negative integer |
| `E-T0051` | Element type cannot be allocated |
| `E-T0052` | Release of automatic/interior storage (static) |
| `E-T0053` | Non-void expression statement |
| `E-T0054` | Wrong number of type arguments |
| `E-T0055` | Typed call on a non-memory export |
| `E-R0013` | Invalid memory release |
| `E-R0014` | Invalid reallocation |
| `E-R0015` | Invalid allocation size |
| `E-R0016` | Internal registry failure |

## 9. Evaluation order

- The allocation count is evaluated exactly once.
- Reallocation evaluates the pointer exactly once, then the count exactly
  once, before entering the runtime.
- Release evaluates its pointer argument exactly once.
- No hidden allocation, copy, release or ownership transfer is inserted.

## 10. Explicit non-guarantees

The registry does **not** guarantee complete detection of:

- use after free;
- address reuse by a later allocation;
- interior pointers that happen to equal a live base address;
- dangling pointers stored in aggregates;
- pointers that escape to native C code;
- data races or thread safety;
- ownership correctness.

Pointer fields, pointer arrays, pointer arithmetic/indexing, dynamic arrays,
array decay, implicit pointer initialization, general pointer equality,
generics, ownership/borrowing types, GC, `MemorySize/Copy/Move/Fill`, FFI,
packages, file I/O, OOP and E Studio remain deferred.

## 11. Examples

- `examples/en/dynamic_memory.e`
- `examples/fr/dynamic_memory.e`
- `examples/reference/c17/dynamic_memory.c` (pedagogical traditional C17,
  hand-written documentation, not generated C17)

Generated C17 is obtained with `ec translate --to c` and is a separate artifact.
