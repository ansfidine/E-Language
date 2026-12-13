# Memory Safety Policy — Stabilized collections and extended memory (DO018)

**Status:** Approved policy and implemented subset. Compile-time type/lifetime
checks, mandatory null-dereference guards, checked arithmetic, bounds, loop
steps, conversions, allocation-size checks and the live-allocation registry are
implemented. Complete native-pointer temporal safety is not claimed.

## 1. Memory philosophy

E Language uses explicit, C-style memory management. It does **not** introduce
mandatory ownership types, move semantics, a borrow checker, garbage
collection, reference counting, hidden heap allocation, automatic deep copying
or implicit release. `Pointeur<T>`/`Pointer<T>` is an ordinary pointer value.
Ownership is a documented programming responsibility, not a type-system
property.

## 2. Safety layers

1. **Compile-time rejection** — type errors, invalid address targets, local
   address escape, read-only counters, aggregate layout/size errors, definite
   null dereferences, invalid null contexts/operations, unsupported allocation
   element types, invalid constant counts and release of statically known
   automatic/interior storage.
2. **Mandatory runtime diagnostics** — checked arithmetic, array bounds, loop
   steps, conversions, null dereferences (`E-R0012`), invalid release
   (`E-R0013`), invalid reallocation (`E-R0014`), invalid allocation size
   (`E-R0015`) and registry failure (`E-R0016`). These checks are emitted in
   debug and release builds.
3. **Registry instrumentation** — live base-allocation bookkeeping in debug and
   release; bounded debug leak reporting on stderr without changing exit status.
4. **Undefined/unsupported behavior** — operations outside the approved subset
   are rejected or documented; they are never silently compiled.

## 3. Null pointers

- `nul`/`null` is contextually typed by a pointer declaration, assignment,
  comparison, argument or return. It is not an integer, float, boolean, string,
  empty aggregate or address zero.
- Null equality uses `==`/`!=` with one typed pointer operand. Null ordering,
  null-to-null comparison, null arithmetic, integer-to-pointer conversion and
  implicit pointer-to-boolean conversion are rejected.
- A statically definite null dereference is rejected (`E-T0049`).
- Every other dereference reads, writes, member access, array element access,
  nested dereference or address-of-through-dereference emits a real
  `ec_null_check` call before the native access. Failure reports `E-R0012` with
  the EC file/line and exits non-zero.
- Assigning null does not free memory, modify the former target or invalidate
  other aliases.
- Null checks cannot be removed by optimization; there is no null-check
  elimination pass.

## 3.1 Native C17 pointer lifetime classification

E Language uses raw native pointers. Under C17 rules an expired pointer value
is indeterminate, so the live-allocation registry is **best-effort
instrumentation**, not a portable temporal-safety guarantee.

| Operation | Required treatment |
|---|---|
| Dereference of a valid null pointer | Mandatory `E-R0012` |
| Release of null | No operation |
| Release of a live allocation | Supported |
| Release of live automatic storage | Static rejection when provable, otherwise registry `E-R0013` |
| Release of an interior pointer | Static rejection when provable, otherwise registry `E-R0013` |
| Reallocation failure | Original allocation remains valid |
| Successful reallocation | Returned pointer is the valid handle |
| Evaluation of an expired pointer | Invalid program operation |
| Double release through expired pointer | Not a portable guarantee; best-effort observation only |
| Use after release | Not universally detectable |
| Stale pointer after address reuse | Not guaranteed detectable |
| Pointer comparison with expired storage | Invalid program operation |

The mandatory null check and registry validation remain active in debug and
release. Sanitizer success does not prove complete temporal memory safety.

## 4. Dynamic allocation guarantees

- Allocation count types are `byte`, `short`, `integer` and `long`.
- A zero count returns null without allocation.
- Negative dynamic counts and `count * element_size` overflow are runtime
  errors, never wrapped into a smaller allocation.
- Allocation failure returns null; storage is uninitialized.
- `MemoryFree(null)` is a no-op.
- Interior release and release of automatic storage are rejected by the
  registry or at compile time while the underlying pointer is still valid.
  Double release through an expired pointer is **not** a portable guarantee.
- The registry enforces combined live+tombstone occupancy at or below 75% of
  power-of-two capacity and performs reallocation metadata preparation before
  native `realloc`.
- Reallocation failure preserves the original allocation in the registry.
- Reallocation validates canonical identity, element size and alignment before
  native reallocation or zero-count release.
- Partial aggregate updates never erase an existing local-address summary.
- The registry is active in debug and release.

## 4.1 Checked heap-pointer indexing

`pointer[index]` is supported only when the pointer is the exact base of a live
registered allocation. Checks in order: null (`E-R0012`), exact base
(`E-R0017`), canonical type/layout (`E-R0018`), non-negative and in-bounds index
(`E-R0010`). Indexing is zero-based, checks run in debug and release, and the base
and index are evaluated exactly once, base first. Indexed element addresses are
interior pointers and are not independent allocation bases or release targets.
Indexing requires an explicit memory-module import. Fixed arrays retain their
separate bounds path. An index expression that may release/reallocate the base is
rejected with `E-T0063`; a reallocation count that may release/reallocate its
pointer argument is rejected with `E-T0064`. Assignment through a heap index with
a pointer/pointer-aggregate call RHS is rejected with `E-T0062`. These effect
checks also apply to imported module functions and pointer-containing aggregate
arguments.

## 4.2 Pointer-containing aggregates

- Fixed-size arrays of typed pointers are supported with explicit element
  initialization and shallow-copy semantics.
- Pointer fields require explicit null or compatible-pointer initialization.
- Implicit default construction of a pointer-containing aggregate is rejected.
- Pointer fields are shallow-copied; no hidden allocation, release or ownership
  transfer occurs.
- Aggregate pointer provenance rejects known local-address escapes through
  returns, copies, branches, loops, aliases, parameters and heap/caller storage.
- Heap allocation does not initialize pointer fields.
- Reallocation does not repair self-references or links to a moved allocation.
- Unrestricted pointer arithmetic, pointer ordering, subtraction and array decay
  remain deferred.

## 5. Guarantees and non-guarantees

Guaranteed for the implemented subset:

- checked signed integer arithmetic and conversions;
- checked fixed-array indexing and simplified-loop advancement;
- rejection of direct and block-scoped local-address escapes;
- mandatory null-dereference protection in debug and release;
- checked allocation size arithmetic;
- checked exact-base heap indexing with null, base, type and bounds validation;
- base-allocation registry validation for release and reallocation;
- deterministic evaluation order, including allocation-count evaluation once
  and reallocation pointer-before-count evaluation.

Not guaranteed:

- complete detection of invalid native pointer access (dangling, interior,
  freed or out-of-bounds pointers beyond fixed arrays);
- detection of use after free after address reuse;
- thread safety, data-race freedom or concurrency semantics;
- automatic ownership correctness or lifetime extension;
- survival of a failed reallocation if the only handle is overwritten with the
  null result;
- freedom from stack overflow under recursion/deep calls.

## 6. Deterministic behavior

- No silent narrowing or unchecked allocation-size arithmetic.
- Allocation failure is observable as null; invalid sizes are explicit runtime
  errors.
- Diagnostics include the original EC source location.
- Runtime checks do not reorder observable source operations.

## 7. Low-level boundary

Any future C interop must mark ownership transfer and validity requirements.
The compiler must not infer ownership from C signatures or silently insert
frees. FFI remains outside DO013; pointers escaping to native C code may bypass
the registry's visibility.


## DO017 extended memory and collection rules

### Runtime diagnostics

| Code | Meaning |
|---|---|
| `E-R0019` | Invalid/corrupted dynamic-array descriptor |
| `E-R0020` | Invalid dynamic-array length |
| `E-R0021` | Invalid memory-size query (null, interior, unregistered or type mismatch) |
| `E-R0022` | Registered allocation size not representable by public `long` |
| `E-R0023` | Invalid memory range (negative/out-of-range offset or count) |
| `E-R0024` | Overlapping `MemoryCopy` |
| `E-R0025` | Invalid extended memory operation (base/type/size/alignment mismatch) |

Checks are emitted in debug and release builds.

### Extended memory operations

`MemorySize` returns registered bytes for an exact base; it is not collection
length, capacity or `sizeof`. `MemoryCopy` rejects overlap; `MemoryMove` uses
overlapping-safe semantics; `MemoryFill` performs typed value assignment. Range
validation subtracts offset from allocation count instead of computing an
overflowing sum. Validation completes before destination modification.

DO018 stabilizes null and zero-count behavior: `MemoryFree(null)` is a no-op;
`MemorySize`, `MemoryCopy`, `MemoryMove` and `MemoryFill` reject null with a
controlled diagnostic. Negative ranges, interior pointers, unregistered bases,
type/layout mismatches and unrepresentable sizes are controlled errors.
Zero-count operations still validate allocation identity, canonical type,
layout, nonnegative count and offset range, then perform no modification.
`offset == allocationCount` is valid for a zero-length range; a larger offset is
invalid.
Pointer-containing aggregate copy/fill elements and dynamic-array descriptors
are rejected initially.

### Dynamic-array descriptors

A descriptor is not an ordinary aggregate. Copying, by-value signatures,
aggregate fields, fixed arrays, indirect `PointerValue` assignment and
allocation/copy operations are rejected. Mutation requires explicit
`PointerAddress(descriptor)` or an approved typed descriptor pointer. Append and
resize grow with checked arithmetic and preserve the complete descriptor on
failure; resize initializes newly exposed elements. Element access checks
logical length, not capacity. Release resets the descriptor and does not release
element targets recursively.

### Initialization

`MemoryAllocate` still returns uninitialized storage. `MemoryFill`,
`MemoryCopy` and `MemoryMove` do not introduce a general initialization tracker.
Reading an element without prior initialization remains the programmer's
responsibility. Sanitizer success is not proof of complete memory safety.


## DO018 heap initialization investigation

DO018 does not introduce mandatory initialization checking. `MemoryAllocate`
and reallocation still expose uninitialized storage; direct reads remain the
programmer's responsibility. `MemoryFill` initializes its validated range,
while copy/move preserve source representations and do not turn an initialized
bit into a semantic value. The bounded design investigation, prototype results
and proposed future policy are in
`docs/architecture/HEAP_INITIALIZATION_TRACKING.md`.


### DO018 complete memory references

Tested source files: `examples/fr/memoire_stabilisee.e`,
`examples/en/stabilized_memory.e` and
`examples/reference/c17/stabilized_memory.c`. They exercise typed fill, copy,
overlap move, size, zero-count validation, explicit release and `MemoryFree(null)`.
Expected numeric output is `20`, `99`, `10`, `10`, `50`, `10`.

<!-- verified-example: mem-fr -->

<!-- verified-example: mem-en -->
