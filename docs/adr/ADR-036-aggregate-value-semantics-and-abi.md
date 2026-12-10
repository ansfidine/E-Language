# ADR-036: Aggregate value semantics and native ABI

- **Status:** **Approved and implemented** — Development Order 010 §9
- **Date:** 2026-12-12
- **Owner decision:** by-value aggregate model approved in DO010
- **Related:** ADR-031, ADR-032, ADR-033, ADR-037, ADR-038

## Context

M07 arrays were lowered as raw C arrays. Raw arrays cannot be assigned,
returned, or passed by value. Structures were C structs but aggregate
parameters/returns were rejected. DO010 approves a complete by-value model.

## Decision

### Language semantics

- Fixed arrays are value types with copy semantics.
- Structure values copy by assignment.
- `array = otherArray` and `define T a[N] = existingArray` copy the whole
  array; subsequent mutation of one copy does not affect the other.
- Structures may be parameters and return values by value.
- Fixed arrays may be parameters with explicit dimensions
  (`T name[N]`), and may be returned with dimensions on the return type
  (`function T[N] name(...)`).
- Function calls pass aggregate values by value; callees receive independent
  copies.

### Native representation

Raw C arrays cannot express these semantics, so every interned fixed-array
type is emitted as a wrapper:

```c
typedef struct {
    T data[N];
} ec_array_<TypeId>;
```

- Array variables, fields, parameters and returns use the wrapper type.
- Indexing reads/writes `wrapper.data[index]`.
- Whole-array copy lowers to C structure assignment.
- Nested arrays wrap recursively.
- Structure typedefs use wrapper types for array fields.
- Aggregate typedef emission is dependency-ordered (arrays of structures and
  structures containing arrays both work).
- Structure parameters/returns use the generated `ec_struct_<id>_<name>`
  types directly.

### Layout and ABI

- Wrapper and structure layout follow the native C17 ABI; the semantic layout
  calculator accounts for natural alignment and padding.
- Generated C includes `_Static_assert` checks for structure sizes and field
  offsets.
- The ABI is intentionally compiler-generated and source-transparent; users do
  not write wrapper names.
- No hidden allocation is introduced.

## Consequences

- Arrays and structures behave as values in both French and English.
- The generated C is slightly more verbose but uses standard C17 and copies
  via ordinary assignment.
- Pointer fields/null, dynamic arrays and pointer arithmetic remain deferred.
