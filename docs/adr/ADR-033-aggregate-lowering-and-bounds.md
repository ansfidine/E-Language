# ADR-033: Aggregate HIR, C17 lowering and bounds checks

- **Status:** **Approved for M07** — Development Order 008 §8–§10
- **Date:** 2026-12-12
- **Related:** ADR-015, ADR-022, ADR-031, ADR-032

## Context

Arrays and structures must not be reconstructed from source text in the C
backend. Bounds must be checked without relying on undefined behavior.

## Decision

### Typed HIR

- `HirInitializer` distinguishes `None` (aggregate default), `Expr` (scalar or
  structure copy) and `List` (positional, recursive).
- `HirExprKind::Index` and `HirExprKind::Member` carry resolved types;
  member nodes carry `StructId` and field index.
- Assignments to fields/elements use `HirAssignTarget::Expression`; only lvalue
  chains rooted in a variable/parameter/dereference are accepted.

### C17

- Structures are emitted as deterministic
  `typedef struct ec_struct_<id>_<Name>` declarations before prototypes (the
  id keeps Unicode-sanitized names distinct); fields use the same declarator
  builder as locals (so array fields keep their dimensions).
- Declarations use a type/declarator split: `int32_t ec_v_1[3] = { ... };`.
- Default initialization is emitted as `{0}`, which is valid for every
  supported aggregate and yields empty strings with length zero.
- Structure copy/assignment lowers to C structure assignment; arrays are never
  assigned as whole values.
- Indexing lowers to
  `array[ec_check_index((int64_t)index, (size_t)length, file, line)]`.
  `ec_check_index` reports `E-R0010` and exits `1` for a negative or
  out-of-range index. Constant out-of-range indices are already rejected by
  semantic analysis.
- Structure fields are emitted as `ec_f_<index>_<sanitized-name>` to avoid C
  keyword collisions and index-based name collisions; member access lowers to
  `(base).ec_f_<index>_<name>`.

### Limits

- No pointer arithmetic, array decay, VLA, dynamic allocation or aggregate
  function ABI is introduced.
- Sanitizer coverage includes aggregate access and bound failures.

## Consequences

Generated C remains readable and uses standard C17. Index checks are the only
new runtime trap; they are localized and mapped to the original EC source line.
