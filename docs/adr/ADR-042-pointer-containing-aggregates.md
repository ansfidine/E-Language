# ADR-042: Pointer-containing structures and recursive types

- **Status:** **Proposed** — owner approval required; not implemented
- **Date:** 2026-12-12
- **Related:** ADR-032, ADR-036, ADR-039, ADR-040

## Proposed decision

- Structure fields may be pointers to primitives, structures or the same
  structure for recursive links.
- Self-reference is allowed only through pointers, never by-value cycles.
- Pointer fields default to null (subject to ADR-040 approval); explicit
  initialization remains recommended.
- Layout uses pointer size/alignment; recursive layout validation stops at a
  pointer boundary.
- Aggregate assignment is shallow: pointer values are copied; pointed-to
  objects are not copied or freed.
- Ownership of pointed-to objects is not transferred by structure copy.
- Pointer arrays follow the same shallow-copy/ownership rules.
- Deep copy requires an explicit future operation; never automatic.
- Structure lifetime does not imply pointed-to object lifetime.

## Consequences

Linked lists/trees become possible without changing by-value aggregate
semantics, but ownership and null rules must be approved first. Pointer fields
remain rejected until then.

## Non-goals

Automatic deep copy, GC, implicit ownership transfer, serialization and
recursive by-value layout.
