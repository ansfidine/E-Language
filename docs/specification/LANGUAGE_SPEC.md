# E Language Specification — v0.1 (draft)

**Primary name:** E Language · **Secondary name:** EC (Easy C) · **Compiler:** `ec`

**Status:** Draft for owner and architect review (Milestone M01).
**Authority:** Master Development Specification v1.0, plus explicitly marked
implementation defaults from ADR-009.
**Rule:** Anything marked **PENDING** is not frozen. PENDING areas must not be
implemented as if they were approved; open questions are tracked in
`docs/development/PROJECT_STATUS.md` with `OQ-xx` identifiers.

## 1. Scope

This document specifies the approved subset of E Language for the initial
compiler line: source model, lexical structure, variable declarations, entry
points, function declarations, basic statements, pointers, types and the
compilation model.

Control-flow grammar, structures, the standard library, tooling and the
educational ecosystem are specified at later milestones
(see `docs/development/ROADMAP.md`). Their vocabulary is already reserved
(see `KEYWORDS.md`) but the grammar is not.

## 2. Conformance language

- **MUST / MUST NOT** — mandatory requirement.
- **SHOULD / SHOULD NOT** — recommended unless a documented reason exists.
- **MAY** — optional.

A conforming implementation accepts every valid program described here and
rejects every program that violates a MUST/MUST NOT rule, with a diagnostic.

## 3. Source files

- Source files are UTF-8 text. Source extension: `.e`. Header extension: `.eh`
  (ADR-007).
- A leading UTF-8 BOM is tolerated and ignored.
- The first token of every source file **MUST** be a language directive:

```c
@lang fr;
```

```c
@lang en;
```

Rules:

1. The directive selects the keyword dictionary for the whole file.
2. The directive **MUST** appear exactly once, before any other token.
   Comments and whitespace may precede it.
3. Unknown tags are errors (`E-L0003`).
4. A missing or malformed directive is an error (`E-L0001`, `E-L0002`). For
   error recovery only, the compiler continues with the English dictionary so
   that later diagnostics remain useful. Such a program is never accepted.
5. Keywords of the other mode are ordinary identifiers in this file
   (`function` is an identifier in French mode, and vice versa).

## 4. Lexical structure

### 4.1 Whitespace

Spaces, tabs, carriage returns and newlines separate tokens. Line endings may
be LF or CRLF. A UTF-8 BOM anywhere is treated as whitespace.

### 4.2 Comments — PROPOSED (ADR-009)

Two C-style comment forms are implemented as the proposed default:

```c
// line comment: runs to end of line
/* block comment: may span lines; does not nest */
```

An unterminated block comment is an error (`E-L0101`).

### 4.3 Identifiers

```text
identifier = ident_start, { ident_continue } ;
ident_start = letter | "_" ;
ident_continue = letter | digit | "_" ;
```

- Letters include Unicode alphabetic characters (so `prénom` is a valid
  identifier); this supports French-writing programs.
- Identifiers are case-sensitive.
- Keywords are reserved in the active mode and are lower-case, except the
  approved capitalized pointer vocabulary (`Pointeur`, `PointeurAdresse`,
  `PointeurValeur`, `Pointer`, `PointerAddress`, `PointerValue`).
- The complete reserved-word list is `KEYWORDS.md`; the machine-readable
  registry is `compiler/lexer/src/keywords.rs`.

### 4.4 Literals

| Kind | Syntax | Notes |
|---|---|---|
| Integer | `19`, `0`, `1234` | Decimal digits only. PENDING: hex/binary/separators (`OQ-10`) |
| Floating point | `3.14`, `0.5` | A dot must be followed by a digit. PENDING: exponent notation |
| String | `"Ansfidine"` | Escapes per ADR-009 |
| Character | `'A'`, `'\n'` | Exactly one character `OQ-18` |
| Boolean | `vrai` / `true`, `faux` / `false` | Keyword literals |
| Null | `nul` / `null` | Null pointer literal; typing PENDING (`OQ-17`) |

Escapes implemented as the proposed default (ADR-009): `\n`, `\t`, `\r`, `\\`,
`\"`, `\'`, `\0`. An unknown escape is an error (`E-L0203`) and the literal is
kept best-effort for error recovery.

Strings are UTF-8. Their runtime representation is **PENDING** (`OQ-01`).

### 4.5 Directives

| Directive | French | English |
|---|---|---|
| Language mode | `@lang fr;` | `@lang en;` |
| Library inclusion | `#inclure<lib.eh>` | `#include<lib.eh>` |

The include directive names a `.eh` header. Include search rules and path
validation are **PENDING** (`OQ-13`); see
`docs/architecture/INCLUDE_RESOLUTION.md`. Basic programs require **no include**
and `lib.eh` is optional (ADR-018). The ELib Prelude is automatically available
and is not imported.

### 4.6 Operators and punctuation

Approved symbols (grammar and precedence for expressions are PENDING, `OQ-09`):

```text
{ } ( ) [ ] ; , : .
= == != < <= > >= && || ! & | ^ ~ << >> + - * / %
```

`=` is assignment; `==` is equality. There is no `===`.

## 5. Variable declarations

Approved grammar (ADR-004):

```text
declaration = DEFINE type identifier "=" expression ";" ;
```

French:

```c
definir entier age = 19;
definir texte nom = "Ansfidine";
```

English:

```c
define integer age = 19;
define string name = "Ansfidine";
```

Rules:

1. The type comes before the variable name.
2. Initialization is introduced by `=` and is required by this grammar.
   (Whether declarations without initializers are allowed is **PENDING**;
   do not implement until approved.)
3. Statements end with `;`.
4. Blocks use braces `{ }`.

The following previously explored forms are **rejected** and MUST NOT be
implemented:

```text
definir age : 19;
definir age<entier> = 19;
definir age:entier = 19;
```

Constant declarations: the keyword `fixe` / `const` is approved, but its
declaration grammar is **PENDING** (`OQ-07`).

## 6. Entry points

Approved forms (French shown; English uses `function`, `main`, `void`):

```c
fonction principal() { returner 0; }
fonction principal(vide) { returner 0; }
fonction principal(entier argumentC, texte argumentV[]) { returner 0; }
```

Rules:

1. The entry point has an implicit integer return type; `returner 0;`
   returns the process exit status. (Implicit `return 0;` when omitted is
   **PENDING**.)
2. With two parameters: the first represents the argument count, the second
   represents the command-line arguments (C-style `argc`, `argv`).
3. `argumentC` and `argumentV` are **documentation conventions**, not reserved
   keywords. They are ordinary identifiers.
4. Untyped entry-point parameters (`principal(argc, argv)`) remain a design
   **proposal** and MUST NOT be implemented until approved (`OQ-06`).
5. Ordinary functions always require explicit parameter and return types.

## 7. Functions

Proposed and approved form:

```c
fonction entier addition(entier a, entier b) {
    returner a + b;
}
```

```c
function integer addition(integer a, integer b) {
    return a + b;
}
```

Rules (initial implementation):

1. Explicit return type and explicit parameter types.
2. A non-`vide`/`void` function must return a value on every reachable path
   (semantic milestone, M04).
3. Recursion is allowed.
4. Prototypes and header declarations are **PENDING** (`OQ-24`).

## 8. Statements

Approved for the initial compiler line:

| Statement | Form | Status |
|---|---|---|
| Declaration | `definir entier x = 1;` / `define integer x = 1;` | Approved |
| Assignment | `x = 2;` | Approved; expression grammar pending |
| Return | `returner expr;` / `return expr;` | Approved |
| Output | `afficher expr;` / `display expr;` | Approved (ADR-016); formatting pending (`OQ-11`) |
| File writing | `ecrire(...)` / `write(...)` | Reserved and explicitly rejected (`E-P0109`) until the file I/O specification (`OQ-27`) |
| Block | `{ ... }` | Approved |
| Input | `lire` / `read` | Keyword approved; grammar pending (`OQ-08`) |
| Conditionals | `si`/`if`, `sinon`/`else`, `choisir`/`switch`, `cas`/`case`, `defaut`/`default` | Vocabulary approved; grammar pending (`OQ-15`) |
| Loops | `pour`/`for`, `tantque`/`while`, `faire`/`do`, `arreter`/`break`, `suivant`/`continue` | Vocabulary approved; grammar pending (`OQ-15`) |

**M03 implementation status:** declarations, assignment, return, display
(`afficher`/`display`) and blocks parse in both modes. File writing
(`ecrire`/`write`) is reserved and **rejected explicitly** (`E-P0109`); it is
never treated as console output. The pending rows above (input, conditionals,
loops) and the `fixe`/`const` declaration are **rejected explicitly** with
`E-P` diagnostics; they are never silently parsed as something else.

## 9. Expressions — PENDING precedence

Operator precedence is **not yet approved** (`OQ-09`). The compiler front end
currently tokenizes the C-family operator symbols listed in §4.6. A C-compatible
precedence table is proposed for approval in `docs/adr/` review discussions;
implementation must wait for approval.

Assignment target grammar must support pointer intrinsics as lvalues:

```c
PointeurValeur(ptr) = 20;
```

**M03 implementation status:** the parser implements integer and string
literals, identifiers, pointer intrinsics (`PointerAddress`, `PointerValue`) and
parenthesized expressions. Binary operators, floating literals and boolean/null
literals are rejected explicitly until ADR-013/015 are approved; this is
intentional and tested.

**Mathematical functions (ADR-017/018):** the approved named functions
(`addition`, `soustraction`/`subtraction`, `multiplication`, `division`,
`modulo`) are ordinary functions provided by the **ELib Prelude**, automatically
available without imports, and are not reserved keywords. The compiler may
inline/fold known Prelude functions only with observable equivalence. Traditional
operators remain part of the language and must share one arithmetic semantics.
Arithmetic is not implemented yet.

## 10. Pointers

Pointers are approved and specified in `POINTERS.md`:

- Type: `Pointeur<T>` / `Pointer<T>`
- Address-of intrinsic: `PointeurAdresse(x)` / `PointerAddress(x)`
- Dereference intrinsic: `PointeurValeur(p)` / `PointerValue(p)` (readable and
  writable)

Traditional C `*` / `&` notation is outside the approved initial syntax.

## 11. Types

Type names and intended C mappings are listed in `TYPE_SYSTEM.md` and
`KEYWORDS.md`. The following are **PENDING** and required before the
corresponding features are generated to C:

- `string`/`texte` representation (`OQ-01`) — proposed resolution in ADR-012
- numeric widths, signedness and overflow (`OQ-02`) — proposed resolutions in
  ADR-010 and ADR-011
- literal typing and implicit conversions (`OQ-09`) — proposed resolutions in
  ADR-013 and ADR-014
- evaluation order and operator precedence — proposed resolution in ADR-015

Proposed defaults are recorded as ADRs 010–015 and require owner approval
before implementation.

## 12. Bilingual semantics

French and English modes are semantically identical
(`BILINGUAL_RULES.md`):

- One shared lexer, two keyword dictionaries, one token universe.
- One parser, one AST, one semantic analyzer, one type system, one C backend.
- Equivalent programs must produce identical token kinds (after the language
  directive), identical ASTs, and semantically equivalent C.
- Diagnostics are produced by one engine with stable, language-independent
  codes and localized messages: French diagnostics for French sources, English
  diagnostics for English sources.
- When the directive is missing or invalid, the diagnostic language is selected
  explicitly (`--diag-lang fr|en`, default English for recovery).

A feature is incomplete if only one mode supports it.

## 13. Compilation model

```text
E source (.e) → Lexer → Parser → AST → Semantic analysis → Type checker
             → C17 code generator → GCC/Clang → object code → linker
             → native executable
```

- No mandatory virtual machine, bytecode engine or garbage collector.
- Generated C must be human-readable.
- Native compiler toolchain: GCC or Clang, targeting C17.
- The compiler automatically manages generated C header and linker
  dependencies for ordinary functionality (ADR-018); users do not import
  ordinary C headers manually.
- The compiler binary is `ec` (see `COMPILER_ARCHITECTURE.md`).
- The compiler MUST NOT be implemented as keyword replacement; it performs
  lexical, syntactic and semantic analysis (lexing is implemented; the rest is
  scheduled M03–M05).

## 14. Open questions

Open design decisions are tracked with stable identifiers in
`docs/development/PROJECT_STATUS.md` (`OQ-01` … `OQ-25`). This specification
references them where behavior is not frozen. No implementation may resolve an
`OQ-xx` silently.

## 15. Change control

- Keyword and syntax changes require owner approval and an update to
  `KEYWORDS.md`, the registry (`compiler/lexer/src/keywords.rs`), the grammar
  and the tests — in the same change.
- Approved decisions are recorded as ADRs (`docs/adr/`).
- Rejected designs are documented in the ADR that supersedes them.
