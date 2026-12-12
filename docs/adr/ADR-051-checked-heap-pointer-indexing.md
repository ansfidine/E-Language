# ADR-051: Checked heap-pointer indexing

- **Status:** **Approved and implemented (DO015 Phase B)**
- **Date:** 2026-12-12
- **Related:** ADR-005, ADR-031, ADR-041, ADR-047, ADR-049, ADR-052

## Decision

E Language supports `pointer[index]` for a pointer that is the **exact base of
a live registered ELib allocation**.

- Indexing is zero-based.
- The base expression and index expression are each evaluated exactly once,
  base first.
- Required checks, in order: null, exact live allocation base, canonical type
  identity/element size/alignment, non-negative index, index below the recorded
  element count, checked byte offset.
- Null uses `E-R0012`; unregistered/interior base `E-R0017`; type/layout mismatch
  `E-R0018`; bounds `E-R0010`.
- Checks are active in debug and release.
- Reading, writing and taking the address of an indexed element are supported.
- Taking an address performs validation without reading uninitialized contents.
- Indexed element pointers are ordinary interior pointers; they do not create
  allocations, registry entries or ownership relationships.
- A nonzero interior pointer is not a valid `MemoryFree`/`MemoryReallocate`
  argument or a valid independent indexing base.
- Indexing requires an explicit `memoire.eh`/`memory.eh` import.
- Fixed-array indexing remains the existing separate checked path.
- Unrestricted pointer arithmetic, pointer ordering, subtraction and array decay
  remain deferred.

## Assignment rule

An indexed destination is validated before the right-hand expression executes.
If the right-hand expression contains a call with a pointer **or
pointer-containing aggregate** argument, or a memory release/reallocation,
assigning through a heap-indexed destination is rejected with `E-T0062`: such a
call may invalidate the destination. Use a temporary.

A heap-index expression whose index expression may release/reallocate the base
is rejected with `E-T0063`. A reallocation count expression that may
release/reallocate its pointer argument is rejected with `E-T0064`. Direct
pointer arguments, pointer-containing structures/arrays, nested calls and
unknown imported effects are treated conservatively.

## Limitations

Raw pointer identity cannot distinguish every derivation history. Address reuse,
stale interior pointers and complete use-after-free detection are not guaranteed.
The registry validates exact live bases at access time only.
