# ADR-042: Pointer-containing structures and recursive types

- **Status:** **Copy contract approved; implementation deferred** (outside DO012)
- **Date:** 2026-12-12
- **Related:** ADR-032, ADR-036, ADR-039, ADR-040

## Approved decision

- Structure fields may be pointers to primitives, structures or the same
  structure for recursive links.
- Self-reference is allowed only through pointers, never by-value cycles.
- Pointer fields are copied shallowly: pointer values are copied, pointed-to
  objects are not copied, ownership does not transfer and no hidden allocation
  or release occurs.
- Pointer-field default initialization, pointer arrays, recursive validation
  and lifetime analysis across aggregate copies remain **pending**. Pointer
  fields and arrays of pointers remain rejected by the implemented compiler.
- Layout uses pointer size/alignment; recursive layout validation stops at a
  pointer boundary.
- Aggregate assignment is shallow: pointer values are copied; pointed-to
  objects are not copied or freed.
- Ownership of pointed-to objects is not transferred by structure copy.
- Pointer arrays follow the same shallow-copy/ownership rules.
- Deep copy requires an explicit future operation; never automatic.
- Structure lifetime does not imply pointed-to object lifetime.

## Consequences

The approved copy contract preserves ordinary value semantics. Pointer fields
and pointer arrays remain unimplemented and rejected until a later authorized
milestone.

## Non-goals

Automatic deep copy, GC, implicit ownership transfer, serialization and
recursive by-value layout.
