# M07 — Fixed Arrays and Structures

> **DO010 extension:** array/structure by-value copy, parameters/returns,
> named initialization and addressable fields/elements were completed under
> ADR-036/037. M07 statements below describe the original M07 slice.

- **Order:** Development Order 008
- **Branch:** `feature/m07-aggregates`
- **Correction base:** `74b4d96` (DO008 M06 correction gate)
- **Status:** Implemented; CI tri-platform verified on the follow-up head;
  owner review pending
- **ADRs:** ADR-031 (arrays), ADR-032 (structures), ADR-033 (lowering/bounds)

## 1. Delivered scope

### Fixed arrays

```c
define integer values[3] = {10, 20, 30};
define integer matrix[2][3] = {{1, 2, 3}, {4, 5, 6}};
define integer defaults[4];          /* recursive zero initialization */
```

- dimensions after the name, positive compile-time integer constants;
- nested row-major arrays;
- exact positional initializer lists;
- default aggregate initialization;
- index typing for the integer family and characters;
- compile-time constant bounds rejection and runtime checking;
- 1 MiB aggregate footprint limit.

### Structures

```c
struct Student {
    integer id;
    integer scores[3];
}
```

- top-level `struct`/`structure`, declared before use;
- primitive/string/array/struct fields; unique field names;
- nominal structure identity and value copy/assignment;
- positional initializer lists and recursive zero initialization;
- member access/assignment;
- `Pointer<Student>` plus `PointerValue(pointer).field` integration;
- pointer fields, pointer arrays, structure parameters/returns and structure
  comparison rejected explicitly.

### Compiler pipeline

- AST: `StructDecl`, `FieldDecl`, `ArrayDimension`, `TypeKind::Named`, array
  dimensions on declarations, index/member/initializer-list expressions,
  expression assignment targets.
- Parser: top-level structures, array dimensions, postfix index/member chains,
  initializer lists, expression lvalue targets.
- Types: interned `Array(TypeId, usize)` and nominal `Struct(StructId)`;
  structure metadata and aggregate footprint/pointer scanning.
- Semantic HIR: `HirInitializer::{None, Expr, List}`, `Index`, `Member`,
  `HirAssignTarget::Expression`; full type checking and diagnostics.
- Codegen: structure typedefs, declarator builder, `{0}` defaults, nested brace
  initializers, struct copy/assignment, checked index helper, member access.

## 2. Diagnostics

| Code | Meaning |
|---|---|
| `E-T0024` | invalid array length (non-constant, zero/negative, too large) |
| `E-T0025` | array initializer arity mismatch |
| `E-T0026` | non-integer array index |
| `E-T0027` | constant index out of bounds |
| `E-T0028` | unknown structure type |
| `E-T0029` | duplicate structure or field |
| `E-T0030` | unknown field |
| `E-T0031` | invalid aggregate layout (pointer field/array or size limit) |
| `E-T0032` | unsupported aggregate use (array/structure parameter or return) |
| `E-T0033` | missing scalar initializer |
| `E-T0034` | member access on a non-structure |
| `E-T0035` | indexing a non-array |
| `E-T0036` | initializer list outside a declaration |
| `E-T0037` | structure initializer arity mismatch |
| `E-R0010` | runtime array index out of bounds |

## 3. Generated C contract

- structure typedefs are emitted as `ec_struct_<id>_<Name>` before prototypes;
- declarations use a declarator builder so array fields/locals keep dimensions;
- default aggregate initialization is `{0}`;
- structure copy/assignment uses C value assignment;
- indexing wraps the index in
  `ec_check_index(index, length, source_file, source_line)`;
- the runtime reports `E-R0010` and exits `1` on failure;
- member access lowers to `(base).field`;
- the CLI runs compiler work on a 16 MiB worker stack so long expression
  chains do not overflow the 1 MiB Windows main-thread default;
- no hidden allocation, VLA, pointer arithmetic or array decay is introduced.

## 4. Reference example

`examples/en/student_management.e` and
`examples/fr/student_management.e` implement the same student-record program
with an array of structures, nested score arrays, a primitive helper function,
field/index updates and deterministic output:

```text
102
80
```

Both language modes are native-execution tested.

## 5. Decisions and limits

Implemented decisions are recorded in ADR-031/032/033:

- positional (not named) initializer lists;
- recursive zero initialization for aggregates;
- no array assignment/copy or decay;
- no array or structure parameters/returns;
- no pointer fields/arrays until null semantics exist;
- structures must be declared before use (C-compatible order rule).

The following remain owner decisions for a later order:

- designated/named initializers;
- aggregate parameter/return ABI;
- array assignment/copy semantics;
- pointer fields and null-pointer initialization;
- dynamic arrays/VLAs.

## 6. Verification

```text
cargo fmt --all -- --check                              PASS
cargo clippy --workspace --all-targets -- -D warnings   PASS
cargo test --workspace                                  337 tests PASS
cargo build --workspace                                 PASS
./scripts/sanitizers.sh                                 PASS
```

Sanitizer coverage includes aggregate access, pointer-member access and an
intentional `E-R0010` bounds failure.

## 7. Test additions

- parser: aggregate syntax, default initialization, invalid assignment target,
  bilingual aggregate fixture parity;
- semantic: typed HIR, nested members/indexes, arity/bounds/field/structure
  errors, bilingual diagnostics;
- codegen: typedef/declarator/check lowering, aggregate-boundary rejection;
- native: arrays/structures/nested aggregates, pointer member access,
  runtime bounds failure, bilingual student-management example.
