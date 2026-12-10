# E Language Type System — v0.2 (M04.2 implemented subset)

**Status:** Primitive and pointer types, literal typing, checked constant
arithmetic and conversions are implemented for the supported subset. Dynamic
string ownership, arrays, structures, null semantics and pointer arithmetic
remain pending. ADR-009…020 are approved; see `docs/adr/`.

## 1. Primitive types

| French | English | Representation | C17 |
|---|---|---|---|
| `octet` | `byte` | unsigned 8-bit | `uint8_t` |
| `court` | `short` | signed 16-bit | `int16_t` |
| `entier` | `integer` | signed 32-bit | `int32_t` |
| `long` | `long` | signed 64-bit | `int64_t` |
| `decimal` | `decimal` | IEEE-754 binary32 | `float` |
| `double` | `double` | IEEE-754 binary64 | `double` |
| `booleen` | `boolean` | logical | `bool` |
| `caractere` | `character` | Unicode scalar value | `uint32_t` |
| `texte` | `string` | immutable UTF-8 with explicit byte length | `{const char*, size_t}` |
| `vide` | `void` | absence of a value | `void` |
| `Pointeur<T>` | `Pointer<T>` | typed pointer | `T*` |

- Widths are fixed across operating systems (ADR-010).
- Boolean storage layout is not a public ABI guarantee.
- Character values are valid Unicode scalar values (no surrogates).
- `void` cannot be a variable type; pointers to `void` are not supported yet.
- `decimal` is binary floating point, not exact base-10 money arithmetic.

## 2. Integers and checked arithmetic

- Signed overflow is checked, never silent (ADR-010 approved: Option A).
- M04.2 detects constant overflow for `+ - *`, division/remainder by zero,
  `INT_MIN / -1`, invalid unary negation and out-of-range literals.
- Runtime checks for non-constant expressions are required in M05; they must
  not be claimed before native code generation exists.
- Integer division truncates toward zero; the remainder sign follows the
  dividend (`7 / 2 == 3`, `-7 / 2 == -3`, `7 % 3 == 1`).
- Literal ranges: byte 0..255; short ±32768; integer ±2147483648; long ±2⁶³.
- Minimum literals are folded correctly with unary minus
  (`-2147483648`, `-9223372036854775808`).
- Explicit wrapping operations are future work and are not the default.

## 3. Floating point

- `decimal` = binary32, `double` = binary64; round-to-nearest-even; no
  fast-math; IEEE special values and division by zero follow ADR-011.
- Floating literals are context-typed; without context they default to `double`.
- Float→integer conversion is explicit, truncates toward zero, and rejects
  NaN, infinity and out-of-range values.
- No floating comparisons are implemented yet (comparison operators remain
  unsupported).

## 4. Strings and characters

- Strings are immutable UTF-8 with an explicit byte length (ADR-012).
- String literals are static; embedded NUL is preserved at the language level.
- M04.2 supports literals, initialization, assignment compatibility and display
  validation. No concatenation or mutation.
- Dynamic allocation, ownership, borrowing, function-return ownership and
  explicit deallocation remain **pending**; no GC is introduced.
- Characters are Unicode scalar values; character literals are validated by the
  lexer (`'A'`, `'\n'`, `'😀'`).
- Character conversions are explicit (`character` ↔ integer family) with scalar
  validation for integer→character.

## 5. Pointers (ADR-005/ADR-020)

- `Pointer<T>` / `Pointeur<T>` with interned structural type identity.
- `PointerAddress(x)` requires a variable/parameter lvalue of type `T`; taking
  the address of arbitrary temporaries is rejected.
- `PointerValue(p)` requires `Pointer<T>` and yields a writable `T` lvalue.
- Pointer assignment requires compatible (identical) pointer types; pointer
  conversions are rejected until specified.
- Nested pointers are supported (`Pointer<Pointer<T>>`).
- Null pointers, pointer arithmetic, comparisons, casts, void pointers and
  dynamic allocation remain pending.

## 6. Function signatures and calls

- Ordinary functions require explicit parameter and return types.
- Entry points have an implicit `integer` return.
- Signatures are stored with stable semantic type IDs; calls validate argument
  count and types, and resolve forward references/recursion.
- No overloading or generics.
- Return checking covers the supported straight-line/nested-block subset: return
  values must match the declared type; non-void functions need a return; void
  functions cannot return a value.

## 7. Literal typing (ADR-013)

- A literal is context-typed by its expected type.
- Integer literal defaults: `integer`; out-of-range without context is an error
  (not a silent widening).
- Floating literal defaults: `double`; `decimal` context rounds to binary32.
- Integer literals may be typed by a floating context (decimal/double).
- No integer/float suffixes are approved.
- Boundary and minimum-value tests are implemented.

## 8. Conversions (ADR-014)

Implicit, value-preserving only:

| From | To |
|---|---|
| `byte` | `short`, `integer`, `long`, `double` |
| `short` | `integer`, `long`, `double` |
| `integer` | `long`, `double` |
| `decimal` | `double` |

Explicit only (`convertir<T>` / `convert<T>`):

- narrowing integers, integer↔floating, float→integer (truncation),
  character↔integer family, float precision narrowing.
- Out-of-range constants, NaN/infinity to integer, boolean→numeric and pointer
  conversions are rejected.
- `integer`→`decimal` is not implicit (binary32 cannot represent all i32);
  use explicit conversion.

## 9. Display typing

`display`/`afficher` accepts integer family, floating family, boolean,
character and string expressions. `void` and pointer values are rejected with
`E-T0011`. Formatting details remain `OQ-11`.

## 10. Typed HIR

Every expression carries a resolved `TypeId`; identifiers carry symbols; calls
carry canonical callee symbols; explicit/implicit conversions and operator
nodes are represented. Literal values, pointer operations, assignment targets
and source spans are preserved. The C backend must not reconstruct types from
raw source text.

## 11. Diagnostics

Stable `E-T` codes cover invalid types, incompatible assignments, literal
range, arithmetic operands, constant overflow, division by zero, conversions,
pointer operations, display types, return validation, calls and assignment
targets. French/English messages share codes, spans, severities and exit status.
Runtime checks remain M05.

## 12. Pending decisions

- Dynamic string ownership and allocation/deallocation (ADR-012 details).
- Arrays/structures/unions/enums/aliases (M09).
- Null pointer semantics (`OQ-17`), pointer arithmetic/casts (`OQ-16`).
- General function overloading/generics.
- File I/O, include/module resolution, package format.
- Complete conversion matrices for pending types.
- Runtime overflow/error behavior and C lowering (M05).
