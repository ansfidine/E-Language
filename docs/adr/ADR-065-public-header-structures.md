# ADR-065: Public nominal structures in headers

- **Status:** **Approved and implemented (DO017)**
- **Date:** 2026-12-12
- **Related:** ADR-032, ADR-048, ADR-054, ADR-055

## Decision

Project-local headers may declare nominal structures. A header structure is
public and belongs to its defining module. One global `TypeTable` assigns
stable nominal `StructId`/`TypeId` values, so importers share the defining
identity rather than creating a copy.

- Header structures resolve fields using core types, local header structures
  and structures exposed by the header's own dependencies.
- Implementation-only imports are not visible while resolving public header
  contracts; `E-M0024` reports a required header dependency.
- Implementation structures remain private.
- Duplicate/conflicting definitions, same-name imported types and public
  signatures exposing inaccessible types are rejected.
- Recursive relationships through typed pointers remain allowed; cyclic
  by-value layouts are rejected.
- Each canonical structure is emitted once with native size, alignment and
  field-offset assertions.

## Deferred

Header constants, aliases, public re-exports, cross-module forward declarations
and mutually recursive modules remain pending.
