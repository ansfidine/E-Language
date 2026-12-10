# ADR-024: Pointer lifetime and local-address escape policy

- **Status:** **Approved and implemented (supported subset)** — Development
  Order 007 §6
- **Date:** 2026-12-11
- **Related:** ADR-005, ADR-012

## Context

M05 rejected only the direct return of `PointerAddress(local)`. Pointer aliases
could bypass that check:

```c
function Pointer<integer> getPointer() {
    define integer age = 19;
    define Pointer<integer> ptr = PointerAddress(age);
    return ptr;
}
```

Storing an inner-block address in an outer-scope pointer variable could also
produce a dangling pointer after the block ended.

## Decision

The semantic analyzer tracks a conservative pointer provenance for local pointer
symbols:

- `Local(SymbolId)` — the pointer currently points at that local variable or
  parameter;
- `Caller` — initialized from a parameter or externally supplied pointer;
- `Unknown` — for example a pointer-returning call.

Rules:

1. `PointerAddress(x)` has provenance `Local(x)`.
2. Pointer definitions and assignments copy provenance through identifiers,
   parentheses and same-type conversions.
3. A pointer dereference used as a pointer value propagates the provenance of
   the statically known pointee variable (including nested-pointer cases).
4. Assigning/storing a local address into a variable declared in an ancestor
   scope is rejected with `E-T0010`; same-scope and inner-scope pointer variables
   are accepted.
5. Returning `Local` provenance, or any expression containing a direct local
   address, is rejected with `E-T0010`.
6. Returning a caller-provided pointer (parameter or value returned by an
   ordinary helper) is allowed.
7. No full borrow checker, region inference or garbage collector is introduced.

## DO008 refinement: conditional and loop state

- Conditional branches capture incoming provenance, are analyzed independently,
  and merge only reachable normal states; an `if` without `else` merges with the
  incoming state.
- Loops compute a bounded fixed point over initializer/condition/body/update,
  continue and break states. `for` follows body-then-update execution order.
  A 32-iteration cap becomes `MayLocal` rather than looping indefinitely.
- Branches that return/break/continue do not contribute to the merge point.
- Unreachable pointer assignments do not affect the post-merge state.

## Unresolved cases

- Path-sensitive provenance through arbitrary branches/loops requires
  conservative merging in M06; when paths differ, the origin must be treated as
  possibly local rather than silently safe.
- Indirect escape through a pointer stored in another aggregate/call boundary,
  external FFI, or dynamic allocation is not proven safe.
- Windows hard-link identity is not used for source protection.
- Recursion depth, stack exhaustion and native memory lifetime remain runtime
  concerns, not statically proven properties.

No general memory-safety claim is made.
