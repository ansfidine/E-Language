# E Language Type System — v0.9 (DO018 stabilized collections and metadata)

**Status:** Primitive, pointer, fixed-array, nominal-structure and restricted
dynamic-array types are implemented for the supported subset, including public
header structures with canonical cross-module identity. General user generics,
dynamic string ownership, unions/enums, pointer arithmetic and general pointer
comparisons remain pending. ADR-009…067; see `docs/adr/`.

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
| `Pointeur<T>` | `Pointer<T>` | typed pointer |
| `T[N]` | `T[N]` | fixed-size nested array (C array) |
| structure name | nominal structure | C `struct` | `T*` |

- Widths are fixed across operating systems (ADR-010).
- Boolean storage layout is not a public ABI guarantee.
- Character values are valid Unicode scalar values (no surrogates).
- `void` cannot be a variable type; pointers to `void` are not supported yet.
- `decimal` is binary floating point, not exact base-10 money arithmetic.

## 2. Integers and checked arithmetic

- Signed overflow is checked, never silent (ADR-010 approved: Option A).
- Constant expressions detect overflow for `+ - *`, division/remainder by zero,
  `INT_MIN / -1`, `INT_MIN % -1`, invalid unary negation and out-of-range
  literals.
- M05 enforces the same checks at runtime for non-constant expressions. The
  generated C uses checked helpers and never executes an undefined signed
  operation before reporting the error.
- **Signed minimum contract:** for every signed width, `MIN / -1` and
  `MIN % -1` are errors (`E-R0006`, `E-R0007`); unsigned `byte` division or
  remainder by zero is also an error.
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
- Constant evaluation performs each `decimal` operation at binary32 precision;
  `double` uses binary64. Intermediate results are rounded at every node, and
  code generation materializes `float`/`double` temporaries accordingly.
- Float→integer conversion is explicit, truncates toward zero, and rejects
  NaN, infinity and out-of-range values. Bounds are validated mathematically:
  the upper bound is **exclusive**, so `9223372036854775808.0` cannot enter
  `long` merely because `i64::MAX` rounds to `2^63` as `f64`.
- The truncated value is validated before the C cast; `-0.9` to `byte` yields
  `0`, while `-1.0` is rejected. Runtime helpers and constant evaluation share
  the same boundary contract.
- Floating-point `%` remains unsupported; comparisons remain unsupported.
- No floating comparisons are implemented yet (comparison operators remain
  unsupported).

## 4. Strings and characters

- Strings are immutable UTF-8 with an explicit byte length (ADR-012).
- String literals are static; embedded NUL is preserved at the language level.
- M04.2 supports literals, initialization, assignment compatibility and display
  validation. No concatenation or mutation.
- Dynamic allocation, release and typed reallocation are implemented through
  `elib.memory` (DO013). Borrowing and ownership/borrowing types remain pending;
  no GC, reference counting or mandatory ownership type is introduced. Ordinary
  pointers are borrowed/non-owning by convention, not by a mandatory
  type-system distinction.
- Characters are Unicode scalar values; character literals are validated by the
  lexer (`'A'`, `'\n'`, `'😀'`).
- Character conversions are explicit (`character` ↔ integer family) with scalar
  validation for integer→character.

## 5.1 Fixed-size arrays (M07, ADR-031)

- Syntax: `define integer values[3];` / `definir entier valeurs[3];`.
- Dimensions are positive compile-time integer constant expressions; arrays of
  length zero, VLAs and dynamic lengths are rejected (`E-T0024`).
- Multidimensional arrays are nested arrays with row-major layout.
- Element/length pairs are interned: equal arrays share one `TypeId`.
- Initializer lists are positional (`{1, 2, 3}`); nested arrays require nested
  braces; arity must match exactly (`E-T0025`).
- Omitted aggregate initializers zero-initialize recursively.
- Indexing accepts the integer family and `character`. Constant negative or
  out-of-range indices are compile-time errors (`E-T0027`); all other indices
  are checked at runtime against the static length (`E-R0010`).
- Arrays are value types: declaration/assignment copies are independent
  (`T a[N] = b;`, `a = b;`). They do not decay to pointers.
- Array parameters use explicit dimensions (`T name[N]`); array returns place
  dimensions on the return type (`function T[N] f()`). They are passed/returned
  by value using generated C wrapper structs (ADR-036).
- Arrays containing pointers remain rejected (`E-T0031`) because default
  pointer-element initialization is not approved. Null itself is implemented.

## 5.2 Structures (M07, ADR-032)

- Syntax: `structure Point { entier x; entier y; }` /
  `struct Point { integer x; integer y; }` at top level.
- Structures are nominal: identity is the declared `StructId`, not the field
  list. Declarations are processed in source order; a structure must be
  declared before it is used by value.
- Fields may be primitive types, strings, arrays or previously declared
  structures. Pointer fields remain rejected (`E-T0031`) until pointer-field
  default initialization is approved.
- Field names are unique (`E-T0029`); unknown fields are `E-T0030`; member
  access on a non-structure is `E-T0034`.
- Values copy on declaration/assignment. Positional initializer lists must
  match the field count (`E-T0037`). Named initialization
  (`Point { x: 1, y: 2 }`) requires every field exactly once, in any source
  order (`E-T0045`/`E-T0046`), and is materialized in source order. Omitted
  initializers are recursively zero-initialized (empty string included).
- Structures may be passed and returned by value (ADR-036). Structure
  comparison remains unsupported.

## 5. Pointers (ADR-005/ADR-020)

- `Pointer<T>` / `Pointeur<T>` with interned structural type identity.
- `PointerAddress(x)` accepts variables/parameters, structure fields and array
  elements, including nested lvalues. Address-of temporaries is rejected
  (`E-T0010`). Aggregate root provenance follows the lvalue chain; returning a
  local field/element address is rejected.
- `PointerValue(p)` requires `Pointer<T>` and yields a writable `T` lvalue.
- Pointer assignment requires compatible (identical) pointer types; pointer
  conversions are rejected until specified.
- Nested pointers are supported (`Pointer<Pointer<T>>`) and lower to C pointers.
- Directly returning the address of a local variable or parameter is rejected
  (`E-T0010`).
- Pointer provenance also rejects returning a local-address alias, returning a
  nested-pointer alias of a local, and storing an inner-scope local address in
  an outer-scope pointer variable. Caller-owned/parameter pointers may be
  returned.
- Branch-sensitive provenance, arbitrary indirect escape and general lifetime
  analysis remain outside the memory-safety claim (ADR-024).
- Null pointers and null equality/inequality are implemented (DO012).
- Pointer arithmetic, ordering, general pointer-to-pointer equality, casts,
  void pointers and dynamic allocation remain pending.
- Every pointer dereference is guarded by a runtime null check (`E-R0012`).

## 6. Function signatures and calls

- Ordinary functions require explicit parameter and return types.
- Entry points have an implicit `integer` return.
- Signatures are stored with stable semantic type IDs; calls validate argument
  count and types, and resolve forward references/recursion.
- No overloading or generics.
- Return checking covers the supported straight-line/nested-block subset: return
  values must match the declared type; non-void functions need a return; void
  functions cannot return a value.
- M06 definite-return analysis is last-statement based: an `if` guarantees a
  return only when all branches do; `do` inherits its body; `while`/`for` are
  conservative because they may execute zero times and are not assumed to
  terminate.

## 7. Literal typing (ADR-013)

- A literal is context-typed by its expected type.
- Integer literal defaults: `integer`; out-of-range without context is an error
  (not a silent widening).
- Floating literal defaults: `double`; `decimal` context rounds to binary32.
- Integer literals may be typed by a floating context (decimal/double).
- No integer/float suffixes are approved.
- Literal typing is operand-order independent: when exactly one operand is a
  literal, it is typed from the non-literal operand. `byteValue + 1` and
  `1 + byteValue` therefore have the same result type.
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

## 9.3 Aggregate bounds and safety (M07)

- Every non-constant index is validated by `ec_check_index` against the static
  array length before the element is read or written.
- A failed check prints a localized runtime diagnostic with `E-R0010`, the
  original EC source file/line and exits with status `1`.
- Aggregate footprint uses native size/alignment/padding accounting and is
  limited to 64 KiB per value; larger arrays/structures are rejected
  (`E-T0031`). Structures carry C17 `_Static_assert` size/offset checks.
- Cumulative local/temporary storage is limited to 256 KiB per function
  (`E-C0009`).
- Default initialization emits C `{0}`, valid for nested arrays/structures;
  strings become `{NULL, 0}` and are displayed as empty without dereferencing
  the null pointer because the length is zero.

## 9. Display typing and native formatting

`display`/`afficher` accepts integer family, floating family, boolean,
character and string expressions. `void`, pointer and aggregate values are
rejected with `E-T0011`/`E-T0009`.

M05 policy (tested):

- Every display statement appends exactly one newline.
- `byte` prints unsigned; `short`/`integer`/`long` print signed with portable
  `inttypes.h` formats.
- `decimal` uses `%.9g`; `double` uses `%.17g` (round-trip precision). Special
  values are standardized by the runtime: `inf`, `-inf`, `nan`; negative zero
  prints `-0`.
- Booleans follow the source mode: `vrai`/`faux` in French, `true`/`false` in
  English.
- Strings are written with `fwrite` and their explicit byte length, preserving
  embedded NUL and UTF-8; characters are encoded to UTF-8 by a runtime helper.
- No user string is ever used as a C format string.

## 9.1 Comparisons and logical expressions (M06)

- `== != < <= > >=` yield `boolean`.
- Numeric operands use the approved common-type/widening rules; literal typing
  is symmetric. Boolean equality/inequality is supported; boolean ordering is
  rejected. Character comparisons use Unicode scalar code-point order.
- String equality/ordering and pointer comparisons remain deferred.
- IEEE-754 comparison behavior applies, including NaN (`NaN == NaN` is false,
  `NaN != NaN` is true).
- `et`/`and`/`&&`, `ou`/`or`/`||` and `non`/`not`/`!` require boolean operands
  and short-circuit left-to-right. The right operand is evaluated at most once
  and only when required.
- Bitwise/shift operators remain unsupported.

## 9.2 Control-flow typing (M06)

- Conditions require `boolean`; numeric truthiness is rejected (`E-T0020`).
- Curly braces are mandatory for branches and loop bodies.
- Branch and loop bodies have lexical scopes; `for` initializer variables are
  scoped to the loop.
- `break`/`continue` outside a loop are rejected (`E-T0021`); nested loops target
  the nearest enclosing loop.
- Invalid comparison/logical operands use `E-T0022`/`E-T0023`.

## 9.4 Simplified iteration typing (DO009)

- `boucle`/`loop` introduces a scoped read-only counter: `compter`/`counter`
  implicitly, or an explicit `definir`/`define` declaration.
- Explicit counter types are `byte`, `short`, `integer` and `long`; the implicit
  counter is `integer`. Character, floating, pointer and aggregate counters are
  rejected (`E-T0038`).
- Start, end and step expressions are checked against the counter type and
  evaluated once in source order; the counter is not visible in those
  expressions.
- Steps are integer magnitudes. Zero/negative constants are rejected
  (`E-T0040`); non-constant non-positive values abort at runtime (`E-R0011`).
  Floating-point ranges are not implemented.
- Counters are read-only: assignment and address-taking produce
  `E-T0041`/`E-T0042`.
- The counter shares the body block scope, so redeclaration is `E-S0001`;
  nested loops shadow and restore correctly, and no counter remains visible
  after the loop.
- Control-flow analysis is conservative for definite returns. Pointer
  provenance uses the same fixed-point body/continue/break analysis as other
  loops.
- Advancement is overflow-safe: the generated C checks whether the positive
  step fits inside the remaining unsigned distance before adding/subtracting.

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

M07/DO009/DO010 type diagnostics use `E-T0024`…`E-T0046` for array
length/arity/index,
structures, fields, aggregate layout/use, missing scalar initialization and
member access. M05 runtime failures use `E-R0001`…`E-R0009`; M07 adds
`E-R0010` for array-bounds failure and `E-R0011` for an invalid runtime loop
step; DO012 adds `E-R0012` for a null pointer dereference. Runtime messages are
localized and include the original EC file/line and exit status `1`. Native backend rejections use
`E-C0001`…`E-C0010`. Compile-time and runtime diagnostics are explicitly
distinguished.

## 12. Pending decisions

- Dynamic string ownership and allocation/deallocation (ADR-012 details).
- Dynamic arrays/VLAs and pointer arrays.
- Implicit pointer/array default initialization.
- Dynamic arrays and unrestricted pointer arithmetic.
- Unions/enums/aliases (M09).
- Pointer arithmetic, ordering and casts (`OQ-16`), beyond null equality.
- Ownership/borrowing types and the deferred `MemorySize/Copy/Move/Fill` surface.
- General function overloading/generics.
- Public file reading, standard input and general string ownership.
- DO020 implements restricted `File`/`Fichier`, `FileMode`/`ModeFichier` and
  `FileStatus`/`StatutFichier` semantic types. `File` is opaque and non-copyable;
  it is not a structure, pointer, integer or C `FILE *`. `Pointer<File>` is the
  only authorized non-owning access form. `FileMode`/`FileStatus` are restricted
  scalar types with read-only constants and no integer construction.
- Complete conversion matrices for pending types.
- Bitwise operators and `switch`.
- General pointer lifetime/escape analysis beyond the direct local-return check.


## DO017 type additions

### Public nominal structures

Structure declarations may appear in project-local headers. The defining
module plus the canonical declaration identify the nominal type. Imported
references, pointers and arrays use the same `TypeId`; equal field layouts do
not create type equality. Implementation structures remain private.

### Restricted dynamic arrays

`DynamicArray<T>` / `TableauDynamique<T>` is interned per canonical element
type. It is available only after `collection.eh` is imported. The descriptor is
a distinct restricted value type with a 24-byte native representation; its
fields are not source-accessible.

The initial element matrix is: byte, short, integer, long, decimal, double,
boolean, character, immutable string and nominal structures containing no
pointers or dynamic arrays. Pointer elements, pointer-containing structures and
nested dynamic arrays are rejected. Descriptors cannot be copied, passed or
returned by value, embedded in fields/fixed arrays, or used as allocation/copy
elements. Typed pointers to descriptors are allowed only as the restricted
mutable-reference mechanism for approved collection operations.

Element addresses are not approved and are rejected. General user generics,
unions/enums, dynamic strings and pointer arithmetic remain pending.
