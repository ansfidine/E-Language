# ADR-064: Conservative transitive function effects

- **Status:** **Approved and implemented (DO017)**
- **Date:** 2026-12-12
- **Related:** ADR-028, ADR-050, ADR-059

## Decision

Semantic analysis computes a conservative function-effect summary:

- may release or reallocate a registered heap allocation;
- may write through pointer parameters or pointer targets.

Direct memory operations seed the summary. Function-call edges propagate
effects transitively through a worklist fixed point, covering recursion,
mutual recursion, imported modules and unknown external calls. Prelude calls
are known pure; unknown calls are conservative.

A post-pass over typed HIR rechecks:

- heap-index base/index evaluation;
- heap-index assignment RHS;
- reallocation count evaluation;
- left-to-right function arguments.

Existing `E-T0062`, `E-T0063` and `E-T0064` protections are retained and
extended by `E-T0065` when a later argument may invalidate a pointer evaluated
earlier.

## Consequences

A function is not assumed safe merely because it lacks a direct pointer
parameter. The analysis can reject some safe programs, but does not accept a
program known to evaluate an expired allocation. It is not a complete
ownership or borrow-checking system.
