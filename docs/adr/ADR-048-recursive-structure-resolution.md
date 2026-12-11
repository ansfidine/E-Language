# ADR-048: Recursive structure declaration and resolution

- **Status:** **Implemented (DO014 Phase B)**
- **Date:** 2026-12-12
- **Related:** ADR-032, ADR-037, ADR-042, ADR-049, ADR-050

## Context

DO013 rejected every pointer-containing structure. Supporting linked lists,
trees and mutually recursive nodes requires resolving nominal structure names
before all fields are complete, without recursively expanding pointee layouts.

## Decision

Structure declaration uses bounded stages:

1. discover every nominal structure name and predeclare its `StructId`;
2. resolve all field types with all nominal names visible;
3. reject forward by-value embedding and infinite by-value layouts;
4. compute native layouts for the acyclic by-value graph.

Rules:

- Pointer fields may refer to earlier, later or the same structure.
- By-value fields and fixed-array elements may refer only to previously
  declared structures; later embedding reports `E-T0056`.
- Direct or indirect by-value cycles, including cycles through fixed arrays,
  report `E-T0057`.
- Pointer-reference edges do not participate in by-value cycle detection.
- The dependency graph is traversed iteratively with checked structure indexing.
- Generated C emits forward typedefs for every structure before complete
  definitions, making self and mutual pointer references valid C17.
- Complete definitions follow by-value dependency order.
- No C arrow syntax, implicit dereference or new declaration keyword is added.

## Compatibility

The previous declaration-order policy remains for by-value types. Pointer
forward references are the authorized extension. Unknown names remain `E-T0028`
and duplicate names/fields keep their existing diagnostics.

## Non-goals

General recursive type aliases, pointer arrays, pointer arithmetic, dynamic
arrays and automatic recursive destruction.
