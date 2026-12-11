# Memory Safety Policy — Implemented null protection (DO012)

**Status:** Approved policy. The implemented subset includes compile-time
type/lifetime checks, mandatory null-dereference guards, checked arithmetic,
bounds, loop steps, conversions and publication behavior. Dynamic allocation
and release are approved for DO013 but are not implemented.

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
   null dereferences and invalid null contexts/operations.
2. **Mandatory runtime diagnostics** — checked arithmetic, array bounds, loop
   steps, conversions and null dereference (`E-R0012`). Null checks are emitted
   in debug and release builds and are not an optional instrumentation mode.
3. **Optional future instrumentation** — allocation registry, double-free and
   use-after-free detection for DO013+; not implemented and not a production
   guarantee.
4. **Undefined/unsupported behavior** — operations outside the approved subset
   are rejected or documented; they are never silently compiled.

## 3. Null pointers (implemented)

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
- Null checks cannot be removed by optimization in DO012; there is no
  null-check elimination pass.

## 4. Guarantees and non-guarantees

Guaranteed for the implemented subset:

- checked signed integer arithmetic and conversions;
- checked fixed-array indexing and simplified-loop advancement;
- rejection of direct and block-scoped local-address escapes;
- mandatory null-dereference protection in debug and release;
- deterministic evaluation order in the supported subset, including checks
  before RHS side effects for assignment targets.

Not guaranteed:

- complete detection of invalid native pointer access (dangling, interior,
  freed or out-of-bounds pointers beyond fixed arrays);
- freedom from stack overflow under recursion/deep calls;
- thread safety, data-race freedom or concurrency semantics;
- use-after-free/double-free detection without future instrumentation;
- automatic ownership correctness or lifetime extension.

## 5. Deterministic behavior

- No silent narrowing or unchecked allocation-size arithmetic.
- Allocation failure and release effects will be explicit when DO013 is
  implemented; allocation returns null.
- Diagnostics include the original EC source location.
- Runtime checks do not reorder observable source operations.

## 6. Low-level boundary

Any future C interop must mark ownership transfer and validity requirements.
The compiler must not infer ownership from C signatures or silently insert
frees. FFI is outside DO012.
