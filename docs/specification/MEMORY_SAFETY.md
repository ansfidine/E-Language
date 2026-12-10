# Memory Safety Policy — Proposed (DO011)

**Status:** Proposed policy. Implemented behavior is limited to compile-time
type/lifetime checks and the runtime checks already documented for arithmetic,
bounds, steps, publications and conversions.

## 1. Safety layers

1. **Compile-time rejection** — type errors, invalid address targets, local
   address escape, read-only counters, aggregate layout/size errors.
2. **Runtime diagnostics** — checked arithmetic, array bounds, loop steps,
   conversions and (proposed) null dereference/allocation failures.
3. **Optional debug instrumentation** — allocation registry, double-free and
   use-after-free detection; higher cost, not a production guarantee.
4. **Undefined/unsupported behavior** — operations outside the approved subset;
   must be documented and not silently compiled.
5. **Explicit low-level operations** — future FFI/unsafe boundary.

## 2. Guarantees and non-guarantees

Guaranteed for the implemented subset:

- checked signed integer arithmetic and conversions;
- checked fixed-array indexing;
- checked simplified-loop advancement;
- rejection of direct local-address escapes;
- deterministic evaluation order in the supported subset.

Not guaranteed:

- complete detection of invalid native pointer access;
- freedom from stack overflow under recursion/deep calls;
- thread safety, data-race freedom or concurrency semantics;
- use-after-free/double-free detection without optional instrumentation;
- ownership correctness before the memory model is approved.

## 3. Deterministic behavior

- No silent narrowing or unchecked allocation-size arithmetic.
- Allocation failure and deallocation effects must be explicit.
- Diagnostics include the original EC source location.
- Runtime checks do not reorder observable source operations.

## 4. Low-level boundary

Any future C interop must mark ownership transfer and validity requirements.
The compiler must not infer ownership from C signatures or silently insert
frees.
