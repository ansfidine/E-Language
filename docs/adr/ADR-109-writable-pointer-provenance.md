# ADR-109: Writable-output pointer provenance

- **Status:** Accepted — DO023 Gate A/B, owner-approved architecture D02
- **Date:** 2026-12-14
- **Related:** ADR-083, ADR-087, WRITABLE_POINTER_PROVENANCE.md

## Decision

Writable output arguments are limited to direct addresses of writable
variables/parameters or output parameters with an approved forwarding chain.
Interprocedural analysis marks output parameters and validates every call-site
argument to a fixpoint. Null, indirect pointer variables, freed/reallocated heap
pointers, member/index addresses, dereferenced pointers and unknown provenance
are rejected (`E-T0097`). Heap output storage is not supported in DO023.

## Consequences

Legitimate modular forwarding remains supported, including nested and
mixed-language calls. Existing output initialization remains null-guarded.
General pointer dereference/arithmetic provenance is not claimed. No general
borrow checker or pointer ABI redesign is introduced.
