# E Language Type System — v0.1 (draft)

**Status:** Draft for M01 review. Several decisions are **PENDING** and block
code generation for the affected types.

## 1. Goals

- Static typing with explicit types before variable names (ADR-004).
- Descriptive names instead of abbreviations (`integer`, not `int`).
- A direct, predictable mapping to C17 so students can transition to C.
- Educational diagnostics: type errors must explain *why*.

## 2. Approved type names

| French | English | Intended C representation | Frozen? |
|---|---|---|---|
| `entier` | `integer` | `int` | Name frozen; width/signedness pending |
| `decimal` | `decimal` | `float` | Name frozen; precision pending |
| `double` | `double` | `double` | Name frozen |
| `caractere` | `character` | `char` | Name frozen; Unicode semantics pending |
| `texte` | `string` | *to be specified* | **Representation pending `OQ-01`** |
| `booleen` | `boolean` | `bool` (C17 `<stdbool.h>`) | Name frozen; representation pending |
| `vide` | `void` | `void` | Frozen |
| `octet` | `byte` | `uint8_t` | Name frozen; signedness pending |
| `court` | `short` | `short` | Name frozen; width pending |
| `long` | `long` | `long` | Name frozen; width pending |

`int`, `float`, `char`, `bool` are **not** keywords; using them declares or
references identifiers (and will fail semantically as undefined types once the
type checker exists).

## 3. PENDING decisions that block implementation

### 3.1 String representation — `OQ-01`

`texte` / `string` is the single biggest open type decision. Options:

1. **NUL-terminated `char *`** — closest to C, simplest code generation, but
   teaches nothing about length tracking and has classic overflow risks.
2. **Bounded struct `{ char *data; size_t len; }`** — safer and more modern,
   but introduces a runtime struct and diverges from plain C idioms.
3. **Hybrid** — struct type with C-compatible accessors.

Required decisions: representation, ownership, mutability of literals,
concatenation/comparison semantics, and how `string` values map to `.eh`
headers. No C code generation for `string` until this is approved.

### 3.2 Numeric widths and overflow — `OQ-02`

Required decisions:

- Width and signedness of `entier`/`integer` (C `int` implies platform-defined
  width; is that acceptable for an educational language?).
- Exact widths of `court`/`short`, `long`, `octet`/`byte`.
- Overflow behavior: wrapping (C-style, possibly UB), defined two's-complement
  wrapping, or checked arithmetic with a diagnostic.
- Integer literal typing and range diagnostics.

### 3.3 Character semantics — `OQ-18`

`character`/`caractere` could mean:

- a byte (`char`, ASCII/Latin-1 oriented), or
- a Unicode scalar value (`char32_t`), or
- a UTF-8 code unit.

The chosen meaning affects literals, string indexing and the C mapping.

### 3.4 Literal typing and conversions — `OQ-09`

- Default type of integer literals (likely `entier`) and of float literals.
- Whether implicit widening conversions exist, and which.
- Explicit conversion syntax (no keyword is approved yet).
- Boolean conditions: is `si (entier)` an error, or truthiness? (C-style
  truthiness is likely contrary to the educational goal; needs a decision.)

## 4. Type rules (approved subset)

The only approved typing rules so far concern pointers (ADR-005):

| Expression | Type | Requirement |
|---|---|---|
| `PointerAddress(x)` / `PointeurAdresse(x)` | `Pointer<T>` | `x` is a modifiable lvalue of type `T` |
| `PointerValue(p)` / `PointeurValeur(p)` | `T` (lvalue) | `p` has type `Pointer<T>`; readable and writable |

`nul` / `null` is intended as the null pointer literal; assignability rules are
pending (`OQ-17`).

Function types: explicit parameter and return types (ADR-004, LANGUAGE_SPEC §7).
Recursion is allowed.

## 5. Implementation status

- No type checker exists yet (planned M04).
- The lexer recognises type **names** only; it assigns no semantics.
- The C mappings in this document are intent, not implemented code generation.

## 6. Educational diagnostics (later)

Planned, where technically possible:

- Explain type mismatch in terms of the student's declaration.
- Point at both operands of a failed comparison/assignment.
- Suggest the closest valid type name for typos.
- Bilingual messages (English now; French later, `OQ-20`).

Diagnostics must never silently coerce a value the specification does not
allow.
