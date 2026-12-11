# Native Aggregate ABI (DO010)

**Status:** Implemented and verified. Source-level syntax is independent of the
generated C names below.

## 1. Language-level model

- Structures and fixed arrays are **values**: declaration, assignment,
  parameters and returns copy the value.
- Copies are independent; mutation of one copy does not affect another.
- Fixed-array parameters use explicit dimensions:
  `function integer sum(integer values[3])`.
- Fixed-array returns place dimensions on the return type:
  `function integer[3] make()`.
- Structure parameters/returns use their nominal type.
- Named initialization uses `Point { x: 1, y: 2 }`; every field appears exactly
  once and values are materialized in source order.

## 2. Generated C representation

### Arrays

Every interned fixed-array type is emitted as a wrapper struct:

```c
typedef struct {
    int32_t data[3];
} ec_array_<TypeId>;
```

- Locals, fields, parameters and returns use the wrapper.
- Indexing lowers to `wrapper.data[checkedIndex]`.
- Whole-array copy lowers to C structure assignment.
- Nested arrays wrap recursively.
- Arrays of structures and structures containing arrays are emitted in
  dependency order.

### Structures

```c
typedef struct ec_struct_0_Point {
    int32_t ec_f_0_x;
    int32_t ec_f_1_y;
    ec_array_<id> ec_f_2_scores;
} ec_struct_0_Point;
_Static_assert(sizeof(ec_struct_0_Point) == 16, "...");
_Static_assert(offsetof(ec_struct_0_Point, ec_f_0_x) == 0, "...");
```

Field names are index-prefixed to avoid C keywords/collisions. Structure IDs
avoid Unicode sanitization collisions.

## 3. Function ABI

- Structure parameter: `ec_struct_<id>_<name> value`.
- Array parameter: `ec_array_<id> value`.
- Aggregate return: wrapper/struct return type.
- Calls pass aggregate values by value; C performs the copy.
- No hidden allocation, no pointer decay and no caller/callee aliasing of the
  aggregate value.

Generated C example:

```c
typedef struct { int32_t data[3]; } ec_array_12;

ec_array_12 ec_fn_make_4(void);
int32_t ec_fn_first_5(ec_array_12 values);

ec_array_12 ec_fn_make_4(void) {
    ec_array_12 ec_v_1 = {0};
    (ec_v_1).data[0] = 1;
    /* ... */
    return ec_v_1;
}
```

## 4. Layout and verification

- Size/alignment use natural C17 layout with checked arithmetic.
- Structures carry `_Static_assert` size, alignment and field-offset checks.
- Array wrappers contain one native array; every wrapper carries size,
  alignment and data-offset assertions.
- Pointer and string layout use the authoritative 64-bit target constants, not
  host `usize`.
- Per-aggregate limit: 64 KiB.
- Cumulative local/temporary storage: 256 KiB per function (`E-C0009`).
  Excludes recursion frames, nested call stacks, ABI spill slots and native
  compiler/OS stack overhead; it is a controlled implementation budget, not a
  stack-overflow guarantee.
- Generated C size limit: 64 MiB (`E-C0010`).
- Structure nesting limit: 64.

## 5. Addressability and provenance

- `PointerAddress` works on variables, parameters, fields and array elements,
  including nested lvalues.
- A pointer to a field/element of a local aggregate inherits the local root
  symbol and is rejected when returned (`E-T0010`).
- A pointer through a caller-owned pointer (`PointerValue(p).field`) has
  caller/unknown provenance and may be returned.
- Address-of a temporary or function result member is rejected.

## 6. Not covered

- pointer arrays and implicit pointer-field default initialization (typed
  pointer fields and explicit null/pointer initialization are implemented);
- dynamic arrays/VLAs; dynamic allocation/release is implemented through
  `elib.memory` and does not change aggregate layout;
- pointer arithmetic and array-to-pointer decay;
- floating-point ranges;
- ABI stability across compilers beyond the supported C17 targets.

Generated names are implementation details, not source-level API.
