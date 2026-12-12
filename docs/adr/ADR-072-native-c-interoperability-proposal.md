# ADR-072: Native C interoperability remains a proposal

- **Status:** **Proposed — architecture only (DO018)**
- **Date:** 2026-12-12
- **Related:** ADR-001, ADR-044, ADR-047, ADR-067

## Decision

DO018 designs but does not implement native C interoperability. The proposal in
`docs/architecture/NATIVE_C_INTEROPERABILITY.md` defines a deliberate boundary
for external declarations, ABI types, ownership classes, effects and errors.

No external declaration syntax, arbitrary native linking, pointer casts,
dynamic loading, callbacks or ownership transfer is added. The compiler
continues to emit one C17 translation unit for E code.

## Consequences

Future work must obtain owner approval for syntax, linkage, string conversion,
borrowed lifetimes, error conventions and the initial supported subset before
implementation.
