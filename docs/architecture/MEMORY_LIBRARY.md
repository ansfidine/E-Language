# ELib Memory Library — Proposed Architecture (DO011)

**Status:** Proposed. Names and signatures are not approved and are not
registered as keywords. No allocation function is implemented.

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

All names remain proposals (`OQ-22`). They must not become globally reserved
keywords.

## 3. Allocation alternatives

### A. Typed allocation

```text
allocate<Point>(count) -> Pointer<Point>
```

- type-safe element count;
- overflow check `count * sizeof(Point)`;
- requires a type-argument-like mechanism (generics are a non-goal), or a
  compiler intrinsic with contextual result typing;
- recommended long-term surface if a safe syntax can be approved.

### B. Byte-count allocation

```text
MemoryAllocate(byte_count) -> Pointer<byte> or Pointer<void>
```

- simple runtime ABI;
- no element type safety;
- `void*` pointers are not currently supported;
- requires explicit conversion/borrowing to typed storage.

### C. Element-count allocation

```text
MemoryAllocate(count, element_size) -> Pointer<byte>
```

- no generics required;
- multiplication overflow is explicit;
- caller must cast/convert, which weakens type safety.

### D. Compiler-managed allocation expression

A future expression form could combine type, count and alignment, but no syntax
is approved. Do not introduce implicit allocation to avoid the decision.

## 4. Failure, zero size and overflow

Proposed defaults for owner decision:

- allocation failure returns `null` (requires approved null semantics);
- zero-sized allocation returns `null` and allocates nothing;
- multiplication/addition overflow is a runtime error, not wraparound;
- alignment is at least the natural alignment of the element type and never
  below `max_align_t`;
- reallocation failure preserves the original allocation and returns `null`;
- deallocation of null is a no-op (if null is approved).

## 5. Ownership and deallocation

- allocation returns an owning pointer;
- `MemoryFree` consumes the owner; using it afterwards is invalid;
- double free is a runtime error when optional checks are enabled, otherwise
  undefined/unsupported;
- copying an owning pointer requires an explicit move or clone operation;
- no automatic free at scope exit, no GC.

## 6. Optional runtime checks

A debug allocation registry can detect:

- double free;
- free of a non-base pointer;
- some use-after-free accesses;
- leaks at process exit.

Costs: extra metadata, locking/thread-safety decisions, ABI changes, slower
paths and false negatives for pointers escaping to C. It cannot guarantee
complete invalid-access detection with ordinary native pointers.

## 7. Null pointer proposal

See ADR-040. Null is a pointer value distinct from zero integers and empty
strings. Equality with null is pointer-only. Dereference of a null pointer is a
compile-time error when known and a runtime diagnostic when checks are enabled.

## 8. FFI boundary

C functions cannot express E ownership. Future FFI declarations must state:

- whether a pointer is borrowed, owned or transferred;
- required alignment and lifetime;
- whether null is accepted;
- whether the callee may retain the pointer.

No ownership is inferred from C signatures.

## 9. Approval gates

1. approve null semantics and contextual typing;
2. approve pointer comparison/equality scope;
3. approve owning vs borrowed pointer syntax;
4. approve allocation surface and failure behavior;
5. approve pointer fields/recursive structures;
6. approve pointer arithmetic/dynamic arrays separately;
7. implement only after ADRs are accepted.
