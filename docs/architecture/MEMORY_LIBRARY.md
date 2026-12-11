# ELib Memory Library — Approved API, implementation deferred to DO013

**Status:** Public API names approved by the owner. Not implemented in DO012.
These are ELib library names, **not language keywords**, and must not be added
to the lexer as reserved tokens. DO013 must finalize header registration and
module resolution.

## 1. Headers

Proposed bilingual headers:

- French: `memoire.eh`
- English: `memory.eh`

They are ordinary ELib modules, not compiler keywords. The compiler must not
hardcode the whole library.

## 2. Candidate public surface

| French | English | Kind | Requires native support |
|---|---|---|---|
| `MemoireAllouer` | `MemoryAllocate` | allocation | yes (allocator entry point) |
| `MemoireReallouer` | `MemoryReallocate` | reallocation | yes |
| `MemoireLiberer` | `MemoryFree` | deallocation | yes |
| `MemoireTaille` | `MemorySize` | size query | maybe (allocator metadata) |
| `MemoireCopier` | `MemoryCopy` | byte copy | no; can wrap C `memcpy` or loops |
| `MemoireDeplacer` | `MemoryMove` | overlapping move | maybe C `memmove` |
| `MemoireRemplir` | `MemoryFill` | byte fill | no; loop or C `memset` |

These names are approved ELib APIs but must not become globally reserved
keywords.

## 3. Allocation alternatives

### A. Typed allocation (approved)

```c
MemoryAllocate<Point>(count) -> Pointer<Point>
MemoireAllouer<Point>(count) -> Pointeur<Point>
```

- `count` is the number of elements, not bytes;
- overflow check `count * sizeof(Point)`;
- allocation failure returns null;
- requires a narrowly scoped typed library-call mechanism, not a general
  generics system;
- approved for DO013 and not executable in DO012.

### B. Byte-count allocation (not approved)

```text
MemoryAllocate(byte_count) -> Pointer<byte> or Pointer<void>
```

- simple runtime ABI;
- no element type safety;
- `void*` pointers are not currently supported;
- requires explicit conversion/borrowing to typed storage.

### C. Element-count allocation (not approved)

```text
MemoryAllocate(count, element_size) -> Pointer<byte>
```

- no generics required;
- multiplication overflow is explicit;
- caller must cast/convert, which weakens type safety.

### D. Compiler-managed allocation expression (not approved)

A future expression form could combine type, count and alignment, but no syntax
is approved. Do not introduce implicit allocation to avoid the decision.

## 4. Failure, zero size and overflow

Proposed defaults for owner decision:

- allocation failure returns `null` (null is implemented);
- zero-sized allocation policy must be finalized in DO013;
- multiplication/addition overflow is a runtime error, not wraparound;
- alignment is at least the natural alignment of the element type and never
  below `max_align_t`;
- reallocation failure preserves the original allocation and returns `null`;
- deallocation of null is a no-op.

## 5. Ownership and deallocation

- ordinary pointers carry no mandatory owner type;
- allocation/release are explicit; `MemoryFree` does not automatically null the
  variable and does not invalidate other aliases;
- freeing null is a no-op;
- double free/use after free/interior free behavior remains a DO013 proposal;
- no automatic free at scope exit, no GC, no reference counting.

## 6. Optional runtime checks

A debug allocation registry can detect:

- double free;
- free of a non-base pointer;
- some use-after-free accesses;
- leaks at process exit.

Costs: extra metadata, locking/thread-safety decisions, ABI changes, slower
paths and false negatives for pointers escaping to C. It cannot guarantee
complete invalid-access detection with ordinary native pointers.

## 7. Null pointers

See ADR-040. Null is implemented, distinct from zero integers and empty
strings, and only null equality is allowed. Definite null dereferences are
compile-time errors; all other dereferences use a mandatory runtime check in
debug and release.

## 8. FFI boundary

C functions cannot express E ownership. Future FFI declarations must state:

- whether a pointer is borrowed, owned or transferred;
- required alignment and lifetime;
- whether null is accepted;
- whether the callee may retain the pointer.

No ownership is inferred from C signatures.

## 9. DO013 implementation gates

1. finalize typed element-count allocation and the narrow type-argument
   mechanism;
2. finalize zero-size, alignment, overflow and allocation-limit behavior;
3. finalize invalid/repeated/interior release behavior;
4. finalize header registration/module resolution for `memoire.eh`/`memory.eh`;
5. keep pointer fields, pointer arrays, recursive structures, pointer
   arithmetic, dynamic arrays and general generics out of DO013;
6. obtain independent review and owner authorization before implementation.
