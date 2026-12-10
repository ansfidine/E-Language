# E Language Type System — v0.1 (draft)

**Status:** Draft for M01 review. Type names are approved; widths, literal
typing, conversions and evaluation order have **proposed resolutions** in
ADR-010 … ADR-015 and await owner approval.

## 1. Goals

- Static typing with explicit types before variable names (ADR-004).
- Descriptive names instead of abbreviations (`integer`, not `int`).
- A direct, predictable mapping to C17 so students can transition to C.
- Educational diagnostics: type errors must explain *why*.
- Deterministic behaviour: no platform-dependent widths or undefined overflow.

## 2. Approved type names and proposed representations

| French | English | Proposed C representation | Decision |
|---|---|---|---|
| `entier` | `integer` | `int32_t` (signed 32-bit) | ADR-010 (proposed) |
| `decimal` | `decimal` | `float` (IEEE-754 binary32) | ADR-011 (proposed) |
| `double` | `double` | `double` (IEEE-754 binary64) | ADR-011 (proposed) |
| `caractere` | `character` | `char` / Unicode semantics | `OQ-18` (pending) |
| `texte` | `string` | immutable UTF-8 `{data, length}` struct | ADR-012 (proposed) |
| `booleen` | `boolean` | `bool` (`<stdbool.h>`) | Representation pending |
| `vide` | `void` | `void` | Frozen |
| `octet` | `byte` | `uint8_t` (unsigned 8-bit) | ADR-010 (proposed) |
| `court` | `short` | `int16_t` (signed 16-bit) | ADR-010 (proposed) |
| `long` | `long` | `int64_t` (signed 64-bit, fixed) | ADR-010 (proposed) |

`int`, `float`, `char`, `bool` are **not** keywords; using them declares or
references identifiers (and will fail semantically as undefined types once the
type checker exists).

## 3. Proposed defaults (Development Order 002)

These are proposals, not frozen semantics. Do not implement them before owner
approval.

### 3.1 Integers — ADR-010

- Fixed widths: i16 (court), i32 (entier), i64 (long), u8 (octet).
- Signed overflow (+ − ×) defined as two's-complement wrapping.
- Division by zero and `INT_MIN / -1` are errors.
- Shift semantics pending.

### 3.2 Floating point — ADR-011

- IEEE-754 binary32 (`decimal`) and binary64 (`double`).
- Round-to-nearest-even, IEEE special values, no fast-math, no extended
  precision.

### 3.3 Strings — ADR-012

- Immutable UTF-8, represented as `{const char *data; size_t length;}`.
- Embedded NUL allowed; equality by bytes and length; operations return new
  values; C interop via explicit conversion functions later.

### 3.4 Literal typing — ADR-013

- Integer literal: untyped until context; must fit the target type; defaults to
  `entier`; out-of-range is an error.
- Floating literal: untyped until context; defaults to `double`; rounded once
  to the target precision.
- No suffix syntax in the initial release.

### 3.5 Conversions — ADR-014

- Implicit conversions only when value-preserving (widening integers,
  i32→double, binary32→binary64).
- Narrowing and float→integer conversions require explicit syntax.
- Conversion syntax is **not approved**; no cast may be implemented yet.

### 3.6 Evaluation order and precedence — ADR-015

- C17 precedence table (proposed).
- Left-to-right operand evaluation; short-circuit `&&`/`||`.
- Deliberate divergence from C where C leaves order unspecified.

## 4. Pending decisions that still block implementation

### 4.1 Character semantics — `OQ-18`

`character`/`caractere` could mean a byte (`char`), a Unicode scalar value
(`char32_t`) or a UTF-8 code unit. This affects literals, string indexing and
the C mapping. Not resolved by the current ADRs.

### 4.2 Boolean representation

`bool` from `<stdbool.h>` is the obvious C mapping, but size, promotion rules
and `afficher`/`display` formatting need approval.

### 4.3 Null pointer typing — `OQ-17`

`nul` / `null` is intended as the null pointer literal; assignability to
`Pointer<T>` and null checks remain pending.

### 4.4 Explicit conversion syntax

A cast operator or keyword has not been approved. Until then, programs that
need narrowing cannot be written.

## 5. Type rules (approved subset)

The only approved typing rules so far concern pointers (ADR-005):

| Expression | Type | Requirement |
|---|---|---|
| `PointerAddress(x)` / `PointeurAdresse(x)` | `Pointer<T>` | `x` is a modifiable lvalue of type `T` |
| `PointerValue(p)` / `PointeurValeur(p)` | `T` (lvalue) | `p` has type `Pointer<T>`; readable and writable |

Function types: explicit parameter and return types (ADR-004, LANGUAGE_SPEC §7).
Recursion is allowed.

## 6. Implementation status

- M04.1 allocates stable pending `TypeId`s for written types; no semantic type
  kinds are assigned yet (M04.2).
- Semantic symbol resolution, scopes and signature checks are implemented.
- No type checker exists yet (planned M04.2).
- The lexer recognises type **names** only; it assigns no semantics.
- The parser preserves types syntactically; it performs no typing.
- All C mappings and numeric semantics in this document are **proposals**.

## 7. Educational diagnostics (later)

Planned, where technically possible:

- Explain type mismatch in terms of the student's declaration.
- Point at both operands of a failed comparison/assignment.
- Suggest the closest valid type name for typos.
- Bilingual messages (implemented for the lexical stage; parser and semantic
  stages follow, `OQ-20`).

Diagnostics must never silently coerce a value the specification does not
allow.
