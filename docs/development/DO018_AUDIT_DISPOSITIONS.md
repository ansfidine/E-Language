# DO018 Audit Dispositions — Phase A

**Status:** Phase A implementation dispositions. Confirmed defects are corrected;
investigations and migrations continue in their authorized phases.

## A1 — Recoverable registry allocation failures

**Disposition: confirmed defect, corrected.**

Reproduction: the collection fault harness forced registry preparation failure
during first append, growth append and first resize. DO017 called
`ec_memory_prepare_capacity` directly from the public allocation wrappers and
aborted with `E-R0016`; collection operations could not return `false`.

Correction: generated memory runtime now separates recoverable allocation and
reallocation cores from public wrappers. The cores classify OK, user failure,
registry metadata failure, range failure, invalid argument and invalid
allocation. Collection append/resize use the cores and return false for
recoverable failures; invalid descriptor/type/layout states remain controlled
runtime diagnostics. Public `MemoryAllocate`/`MemoryReallocate` wrappers keep
their established fatal registry behavior.

Regression coverage: `collection_runtime_faults.rs` covers first append/resize
allocation failure, registry initialization/expansion/forced-rehash failure,
native allocation/reallocation failure, growth overflow, moving/same-address
simulation, release after failed append/resize, successful retry and zero live
allocations.

## A2 — Permanent public API contracts

**Disposition: contract reconciliation completed in Phase B.**

DO017 signatures are retained and promoted from provisional to approved where
owner decisions authorize them. Nonzero creation, pointer-valued elements,
nested arrays, stable element addresses and exact zero/null contracts remain
pending. Phase B updates specifications and the contract matrix.

## A3 — Heap initialization limitation

**Disposition: confirmed limitation, investigation in Phase D.**

Reproduction is the documented uninitialized-read example. The compiler accepts
it because allocation storage is uninitialized and no initialization-state
analysis exists. It is intentionally not executed as a successful reference.
ASan/UBSan are not claimed to detect every uninitialized read.

Phase D evaluates static, bitmap, range, hybrid and debug-only models and
delivers `docs/architecture/HEAP_INITIALIZATION_TRACKING.md` without enabling a
mandatory production policy.

## A4 — ELib contract fragmentation

**Disposition: confirmed architecture debt, migration in Phase C.**

Independent sources currently include `elib/memory/module.toml`, collection
vocabulary in `compiler/semantic/src/collection.rs`, standard-module resolution,
semantic dispatch, runtime dispatch, documentation tables and bilingual
translation mappings. Phase C introduces validated authoritative module
metadata for memory and collection while preserving the compiler as the
enforcement layer.

## A5 — Invalid documentation example

**Disposition: confirmed defect, corrected.**

`docs/specification/DYNAMIC_ARRAYS.md` appended a `long` multiplication into an
`integer` collection. The type rules correctly reject the narrowing implicit
conversion. The example now uses an `integer` append counter and a separate
`long` traversal position; the C17 fragment remains explicitly pedagogical.
`documentation_dynamic_array_example_executes_bilingually` runs the complete
corrected French and English programs.

## A6 — Descriptor lifetime and aliasing

**Disposition: confirmed conservative gaps, corrected or explicitly rejected.**

Corrected/validated routes:

- descriptor returns, fields, fixed arrays and pointer-to-pointer locals are
  rejected;
- descriptor copies and indirect assignment remain rejected;
- collection append/resize/free now contribute a logical-range mutation effect
  propagated through recursive and cross-module calls;
- indexed element assignment whose RHS may mutate/shrink/release a collection
  reports `E-T0075`;
- descriptor release still contributes heap-release effects for argument-order
  invalidation (`E-T0065`).

No ownership transfer, borrow checker, move semantics or persistent element
addresses are introduced. Unsafe routes that cannot be proven safe remain
rejected.
