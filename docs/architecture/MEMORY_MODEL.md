# E Language Memory Model — Implemented through DO017

**Status:** Owner-approved direction. Automatic storage, aggregate values,
ordinary pointers, null-pointer semantics, explicit dynamic allocation,
release, typed reallocation and a live-allocation registry are implemented for
the documented subset.

## 1. Design principles

- native C17 execution, no hidden VM or tracing garbage collector;
- explicit ownership and failure behavior;
- deterministic evaluation order;
- educational diagnostics before unsafe low-level operations;
- no silent heap allocation or implicit array decay;
- French and English semantics are identical;
- unsupported behavior is documented, not guessed.

## 2. Storage durations

| Storage | Lifetime | Current status |
|---|---|---|
| Automatic | Function/block activation | Implemented |
| Static/immutable string storage | Program lifetime | Implemented for literals |
| Aggregate value storage | Containing object lifetime | Implemented |
| Dynamically allocated | Allocation → explicit free (or leak) | **Implemented (DO013)** |
| Borrowed pointer target | Target object's lifetime | Partially checked |
| Owning pointer | Optional programming responsibility, not a type | Not mandatory |
| Null pointer | No object | Implemented (DO012) |
| Invalid/expired pointer | Not valid | Statically detectable cases rejected; registry checks implemented |
| Registered heap base | Exact live allocation base | Checked indexing and release metadata |
| Interior pointer | Into a live allocation | Addressable indexed element; not a release/indexing base |

### 2.1 Automatic storage

Locals, parameters, loop counters and compiler temporaries live for the
enclosing activation. Existing escape analysis rejects returning addresses of
local scalars, aggregates, fields and elements. It is conservative, not a
formal proof.

### 2.2 Static storage

String literals and generated runtime tables have program lifetime. They are
immutable. No mutable global variables are implemented.

### 2.3 Aggregate value storage

Fixed arrays and structures are values. Copies are independent. Addresses of
fields/elements are borrowed from the containing object. Structures may contain
typed pointer fields, including self and mutual references; copies remain
shallow and pointer-containing aggregates require explicit pointer-field
initialization.

### 2.4 Dynamic storage

Dynamic storage requires explicit allocation and deallocation. It never happens
implicitly: aggregate copies, assignment, parameters and returns copy values;
they do not allocate.

## 3. Pointer model

`Pointeur<T>`/`Pointer<T>` is a single ordinary pointer type. There are no
mandatory owning/borrowed pointer types, no mandatory move operation, no borrow
checker, no automatic reference counting and no hidden release. Ownership is a
documented responsibility.

| Property | Meaning | Current status |
|---|---|---|
| Address + provenance | Where the pointer came from | Conservative static analysis |
| Nullness | Whether it currently refers to no object | Static refinement + mandatory runtime check |
| Null pointer | Points to no object | Implemented (`nul`/`null`) |
| Invalid/expired | Target lifetime ended or freed | Limited static detection; registry checks implemented |

Provenance and nullness are separate. A non-null pointer may still be invalid,
dangling or expired.

## 4. Aliasing

- Multiple borrowed pointers may alias one object.
- Mutation through one alias is visible through others.
- Aggregate assignment copies values; pointer fields are copied shallowly.
  Pointed-to objects are not copied or freed.
- There is no mandatory unique-owner rule, move operation or hidden reference
  counting in ordinary pointer semantics.
- No implicit deep copy and no implicit release.

## 5. Ownership and release

Ownership is not encoded in `Pointer<T>`. The implemented ELib memory API is:

- `MemoireAllouer<T>(count)` / `MemoryAllocate<T>(count)`;
- `MemoireReallouer<T>(pointer, count)` / `MemoryReallocate<T>(pointer, count)`;
- `MemoireLiberer(pointer)` / `MemoryFree(pointer)`.

Freeing null is a no-op. Release does not null the caller's variable or
invalidate other aliases statically. The live-allocation registry uses an
open-addressing hash table with transactional growth and detects many double
frees, interior releases, release of automatic storage passed through a
function boundary, and reallocations of unrecognized pointers. It is not a
complete temporal-safety mechanism: expired pointer values are indeterminate
under C17, and address reuse or use after free are not universally detectable.

## 6. Null pointers

ADR-040 is implemented for explicit null initialization, assignment, equality
and inequality, arguments and returns:

- one canonical `nul`/`null` token, contextually typed as a pointer;
- `PointerValue(null)` is rejected statically when known (`E-T0049`);
- every other dereference runs a mandatory `ec_null_check` (`E-R0012`) in debug
  and release;
- null is distinct from an empty string and from zero integers;
- pointer fields are implemented with explicit initialization; implicit
  pointer-field defaults remain rejected.
- fixed-size pointer arrays are implemented with explicit initialization and
  shallow copies; restricted dynamic arrays are implemented with explicit
  release and no descriptor copying.

## 7. Failure and diagnostics

| Boundary | Mechanism |
|---|---|
| Compile-time | Type/lifetime/ownership rejection with stable `E-` codes |
| Runtime | Localized diagnostics with source file/line, deterministic exit |
| Registry | Debug and release base-allocation validation |
| Debug leak report | Bounded stderr report, exit status unchanged |
| Undefined/unsupported | Explicitly documented; never silently accepted |
| Low-level interop | Explicit, marked unsafe API (future) |

## 8. Determinism

- Evaluation order remains left-to-right and is unaffected by allocation.
- Allocation count is evaluated exactly once; reallocation evaluates pointer
  before count.
- Allocation failure is observable as null; invalid sizes are explicit runtime
  errors.
- No background collector or finalizer runs between user operations.

## 9. Boundary with C17

Native pointers/interoperability require an explicit boundary. E pointers can
be passed to C APIs only through approved FFI declarations (future). C cannot
see E ownership metadata. The registry is compiler/runtime instrumentation,
not a C language guarantee; pointers escaping to C may bypass its visibility.

## 10. Non-goals

No tracing GC, no automatic heap allocation, no implicit deep copy, no
unchecked allocation arithmetic, no silent ownership transfer, and no promise
of complete invalid-access detection with ordinary native pointers.
Unrestricted pointer arithmetic, pointer ordering, subtraction, array decay,
general interior-pointer indexing, general pointer equality, general user
generics, ownership/borrowing types, pointer-valued collection elements, FFI,
packages, file I/O, OOP and E Studio remain deferred. Restricted dynamic arrays
and typed size/copy/move/fill are implemented in DO017.


## DO017 collection descriptors

A dynamic-array descriptor is a restricted native value containing a typed data
pointer, logical length and allocated capacity. It is not an ordinary structure:
fields are inaccessible, copying is rejected, mutation uses explicit typed
pointer access and release is explicit. Backing storage is registered through
the same memory runtime with the canonical element identity, so allocation,
indexing, reallocation, size queries, copy/move/fill and release share one
registry. Growth and failure-atomic descriptor updates are documented in
ADR-066 and `docs/specification/DYNAMIC_ARRAYS.md`.
