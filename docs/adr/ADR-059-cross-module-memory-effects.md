# ADR-059: Cross-module memory effects

- **Status:** **Approved and implemented (DO016)**
- **Date:** 2026-12-12
- **Related:** ADR-050, ADR-051, ADR-057, ADR-060

## Decision

Imported functions are never assumed pure. Phase A invalidation analysis remains
active across module boundaries:

- Calls with pointer arguments may invalidate a captured heap destination.
- Calls with pointer-containing aggregate/array arguments are treated the same
  way.
- Index expressions that may invalidate the captured base are rejected.
- Reallocation count expressions that may release/reallocate the pointer are
  rejected.
- Missing function bodies or unknown imported effects use conservative
  rejection when a previously captured storage location could be invalidated.
- Cross-module allocation/release/reallocation/indexing uses one runtime registry
  and exact canonical identity.

This is conservative effect analysis, not a general ownership or borrow-checking
system.
