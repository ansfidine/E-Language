# ELib Memory Library — `elib.memory` (DO018)

**Status:** Implemented through DO018 for the approved subset. The public names
are ELib library exports, **not** lexer keywords. French `memoire.eh` and
English `memory.eh` resolve to one canonical module and one shared native
runtime.

## 1. Canonical module and headers

| Item | Value |
|---|---|
| Canonical module | `elib.memory` |
| French header | `memoire.eh` |
| English header | `memory.eh` |
| Module metadata | `elib/memory/module.toml` |
| Shared implementation | compiler-assisted native runtime |

A French program includes `#inclure<memoire.eh>`; an English program includes
`#include<memory.eh>`. Standard-library imports are **exact**: `custom/memory.eh`,
`missing/memory.eh` and `../memory.eh` are unresolved, not aliases of the
built-in module. A header from the other language is diagnosed with `E-S0009`.
Importing the module more than once diagnoses a warning `E-S0008` and loads the
canonical module only once.

`elib/memory/module.toml` is the single authoritative declaration. The compiler
embeds a generated Rust representation at build time and never reads module
metadata from the user's working directory.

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
- Structures containing typed pointer fields may be allocated. Their pointer
  fields are **not** initialized by allocation; write them explicitly.
- A live allocation base supports checked `pointer[index]` access. Indexing is
  not a new ELib function; it uses the registry metadata. Interior pointers and
  addresses of ordinary automatic storage are not indexing bases.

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

Reallocation validates canonical type identity, element size and alignment before
native reallocation or zero-count release. The registry is updated only after a
successful native reallocation. On failure, the original record is unchanged. Assigning the null result back to
the only pointer variable loses the handle to the preserved allocation; this is
the usual C `realloc` responsibility and is documented rather than guessed.

Reallocating a structure containing pointer fields copies the stored pointer
values. It does not deep-copy or release pointees, repair self-references, or
rewrite links that pointed to the old address. If other nodes reference a moved
allocation, the programmer must update them explicitly.

## 6. Live-allocation registry

The registry is an open-addressing hash table keyed by live base address. It is
active in **debug and release** builds. Combined live-records plus tombstones are
kept at or below 75% of a power-of-two capacity. Collisions use bounded linear
probing, deletion uses tombstones, and growth/compaction uses transactional
rehashing. Reserved insertion never allocates metadata. It stores:

- base address;
- requested byte size;
- element count and element size;
- natural alignment;
- a non-cryptographic type tag and the element type name;
- source file and line.

Average lookup, insertion and removal are constant time under ordinary
workloads. Capacity arithmetic is checked and no arbitrary small allocation
count limit is introduced. The registry is raw-address bookkeeping, not a
complete temporal-safety system.

Metadata preparation required before reallocation happens before the native
`realloc`; the record is reacquired after any rehash, and all potentially
fallible metadata work completes before the native operation. A successful
reallocation retires the old slot by index without evaluating the expired
pointer, then inserts the newly returned valid pointer without allocation.
Failed native reallocation leaves the original record and contents untouched.

Test-only generated-C fault injection (`EC_MEMORY_TEST_FAULTS`) deterministically
exercises registry growth, rehash, user allocation and user reallocation
failure. It is not a public E API and is absent from ordinary programs.

## 7. Debug leak reporting

In debug builds (`EC_DEBUG=1`), a process-exit hook reports unreleased
allocations to **stderr**:

- total allocation count and requested bytes;
- an overflow marker if the byte total is not representable;
- at most eight records with source location, type, element count and localized
  byte units;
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

Pointer fields, pointer arrays, pointer arithmetic/indexing, array decay,
implicit pointer initialization, general pointer equality, general user
generics, ownership/borrowing types, GC, pointer-containing extended-memory
elements, FFI, packages, file I/O, OOP and E Studio remain deferred. Restricted
dynamic arrays and `MemorySize/Copy/Move/Fill` are implemented in DO017.

## 11. Examples

- `examples/en/dynamic_memory.e`
- `examples/fr/dynamic_memory.e`
- `examples/reference/c17/dynamic_memory.c` (pedagogical traditional C17,
  hand-written documentation, not generated C17)

Generated C17 is obtained with `ec translate --to c` and is a separate artifact.


## DO017 extended operations

The authoritative contract is `elib/memory/module.toml`, validated through the
shared DO018 ELib metadata registry. The added exports are
`MemoireTaille`/`MemorySize`, `MemoireCopier`/`MemoryCopy`,
`MemoireDeplacer`/`MemoryMove` and `MemoireRemplir`/`MemoryFill`.

They use exact registered allocation bases, canonical element identity,
element size and alignment. Offsets and counts are signed 64-bit element units.
Validation precedes destination modification; copy rejects overlap, move
permits it, and fill performs typed assignment.

DO018 stabilizes the contracts: `MemorySize` returns `long`; copy/move/fill
return void; `MemoryFree(null)` is a no-op; null size/copy/move/fill arguments
are controlled diagnostics; zero-count operations validate identity/type/layout
and range before performing no modification. The shared runtime reports
`E-R0021`–`E-R0025` for invalid queries, unrepresentable sizes, invalid ranges,
overlap and base/type/layout mismatches.

DO018 separates recoverable allocation/reallocation cores from the public fatal
wrappers. Collection operations use the cores and return `false` for user,
registry-metadata, native or range failures; invalid descriptor/type/layout
states remain controlled runtime diagnostics. Public `MemoryAllocate` and
`MemoryReallocate` preserve their established behavior.
