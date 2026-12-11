# ADR-050: Aggregate pointer provenance

- **Status:** **Implemented (DO014 Phase B)**
- **Date:** 2026-12-12
- **Related:** ADR-024, ADR-040, ADR-047, ADR-049

## Context

Pointer fields must not bypass the existing local-address escape analysis.
A returned aggregate can hide a pointer to automatic storage.

## Decision

Each aggregate-related symbol carries a conservative summary:

| Summary | Meaning |
|---|---|
| `Clean` | No pointer to automatic storage is known to be embedded |
| `Caller` | Pointer content is caller-provided or otherwise non-local |
| `MayLocal` | A pointer to automatic storage may be embedded |

The analysis tracks summaries through:

- direct, nested and array element initialization;
- positional and named initializers;
- aggregate copies and assignments;
- field assignments, including heap-backed and caller-backed aggregates;
- by-value parameters, returns and calls;
- conditional branches, short-circuit expressions and loop-carried state;
- pointer-to-pointer call arguments and aggregate mutation through calls;
- pointer aliases of the same pointer-to-aggregate type.

Returning an aggregate or pointer whose summary is `MayLocal` is rejected with
`E-T0010`. Storing a provable local address or local-containing aggregate into
caller or heap storage is rejected at the assignment. Storing it into automatic
local storage remains allowed; a later escape is checked at the boundary.

## Conservatism

The summary is aggregate-level rather than a full per-field shape graph. Once a
local pointer may have entered an aggregate, later field clearing may not recover
`Clean`. Pointer aliases of different types are not fully tracked. These choices
may reject some valid programs but do not silently permit known local escapes.
Complete interprocedural lifetime verification is not claimed.

## Non-goals

Mandatory ownership/borrowing annotations, full alias analysis, graph ownership,
automatic relocation and complete temporal memory safety.
