# E Language Memory Model — Proposed Architecture (DO011)

**Status:** Proposed for owner approval. **No dynamic-memory feature described
here is implemented.** Existing automatic storage, aggregate values, borrowed
pointers and addressability remain the implemented subset.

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
| Dynamically allocated | Allocation → explicit free (or leak) | **Proposed** |
| Borrowed pointer target | Target object's lifetime | Partially checked |
| Owning pointer | Owner-defined | **Proposed** |
| Null pointer | No object | **Proposed** |
| Invalid/expired pointer | Not valid | Statically detectable cases rejected; runtime checks proposed |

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
fields/elements are borrowed from the containing object.

### 2.4 Dynamic storage (proposed)

Dynamic storage requires explicit allocation and deallocation. It never happens
implicitly: aggregate copies, assignment, parameters and returns copy values;
they do not allocate.

## 3. Pointer classes

| Class | Meaning | Current status |
|---|---|---|
| Borrowed pointer | Non-owning reference; target outlives use | Implemented syntax, conservative checks |
| Owning pointer | Responsible for freeing target | Proposed |
| Null pointer | Points to no object | Proposed |
| Invalid/expired | Target lifetime ended or freed | Limited static detection; optional runtime checks proposed |

A pointer value carries an address and a provenance class. Provenance is used
for diagnostics and escape rejection, not as a formal refinement type.

## 4. Aliasing

- Multiple borrowed pointers may alias one object.
- Mutation through one alias is visible through others.
- Aggregate assignment copies values; pointers inside aggregates (once
  approved) are copied shallowly.
- Owning aliases must be unique; creating a second owner requires an explicit
  move operation.
- No implicit deep copy and no hidden reference counting.

## 5. Ownership and transfer

Proposed operations:

- `move(pointer)` → transfers ownership, invalidates the source binding;
- `borrow(pointer)` → creates a non-owning pointer;
- explicit `free(owner)` → ends the allocation lifetime;
- copying an owning pointer is rejected unless explicitly moved or cloned.

No operation is approved or implemented yet. The syntax above is illustrative.

## 6. Null pointer proposal

`nul`/`null` is already reserved. Proposed semantics are in ADR-040:

- contextually typed as any pointer type;
- pointer equality with null only (`==`, `!=`);
- `PointerValue(null)` is rejected statically when known, otherwise a runtime
  diagnostic if checks are enabled;
- pointer fields default to null (subject to approval);
- null is distinct from an empty string and from zero integers.

## 7. Failure and diagnostics

| Boundary | Mechanism |
|---|---|
| Compile-time | Type/lifetime/ownership rejection with stable `E-` codes |
| Runtime | Localized diagnostics with source file/line, deterministic exit |
| Optional debug | Allocation registry, double-free/use-after-free checks |
| Undefined/unsupported | Explicitly documented; never silently accepted |
| Low-level interop | Explicit, marked unsafe API |

## 8. Determinism

- Evaluation order remains left-to-right and is unaffected by allocation.
- Allocation failure must be observable and deterministic (null return or
  documented abort).
- No background collector or finalizer runs between user operations.

## 9. Boundary with C17

Native pointers/interoperability require an explicit boundary. E pointers can
be passed to C APIs only through approved FFI declarations (future). C cannot
see E ownership metadata. Optional runtime checks are compiler/runtime
instrumentation, not a C language guarantee.

## 10. Non-goals

No tracing GC, no automatic heap allocation, no implicit deep copy, no
unchecked allocation arithmetic, no silent ownership transfer, and no promise
of complete invalid-access detection with ordinary native pointers.
