# E Language Specification — v0.6 (draft)

**Primary name:** E Language · **Secondary name:** EC (Easy C) · **Compiler:** `ec`

**Status:** Draft v1.5 — DO023 adds mathematics; DO024 adds approved scalar
native C interoperability (pre-alpha).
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

### 4.3 Identifiers and case sensitivity

All vocabulary is case-sensitive (ADR-034):

- keywords, primitive/type names and intrinsics match exactly;
- identifiers, function names, structure names and fields preserve case;
- `age` and `Age` are different identifiers; `value` and `Value` are different
  fields;
- canonical pointer spellings (`Pointeur`, `Pointer`, `PointeurAdresse`,
  `PointerAddress`, `PointeurValeur`, `PointerValue`) must not be lower-cased.

An identifier that differs from a required keyword only by capitalization gets
localized diagnostic `E-P0112` with a suggestion. Keyword-like identifiers in
identifier positions remain legal (`define integer Define = 1;`).

The complete registry and classification are in `KEYWORDS.md`.

```text
identifier = ident_start, { ident_continue } ;
ident_start = letter | "_" ;
ident_continue = letter | digit | "_" ;
```

- Letters include Unicode alphabetic characters (so `prénom` is a valid
  identifier); this supports French-writing programs.
- Identifiers are case-sensitive.
- Keywords are reserved in the active mode only with their exact specified
  spelling (ADR-034). Most are lower-case; the pointer vocabulary preserves
  `Pointeur`, `PointeurAdresse`, `PointeurValeur`, `Pointer`,
  `PointerAddress` and `PointerValue`.
- The complete reserved-word list is `KEYWORDS.md`; the machine-readable
  registry is `compiler/lexer/src/keywords.rs`.

### 4.4 Literals

| Kind | Syntax | Notes |
|---|---|---|
| Integer | `19`, `0`, `1234` | Decimal digits only. PENDING: hex/binary/separators (`OQ-10`) |
| Floating point | `3.14`, `0.5` | A dot must be followed by a digit; exponent notation PENDING |
| String | `"Ansfidine"` | UTF-8; escapes per ADR-009 |
| Character | `'A'`, `'\n'`, `'😀'` | Exactly one Unicode scalar value (ADR-011/018) |
| Boolean | `vrai` / `true`, `faux` / `false` | Keyword literals |
| Null | `nul` / `null` | Contextually typed pointer literal; implemented in DO012 (ADR-040) |

Escapes per ADR-009: `\n`, `\t`, `\r`, `\\`, `\"`, `\'`, `\0`. An unknown escape
is an error (`E-L0203`) and the literal is kept best-effort for error recovery.

Strings are immutable UTF-8 with explicit byte length (ADR-012). Only literals
and literal-initialized variables are implemented; dynamic string allocation
remains pending.

### 4.5 Directives

| Directive | French | English |
|---|---|---|
| Language mode | `@lang fr;` | `@lang en;` |
| Library inclusion | `#inclure<lib.eh>` | `#include<lib.eh>` |

The include directive names a `.eh` header. Include search rules and path
validation are **PENDING** (`OQ-13`); see
`docs/architecture/INCLUDE_RESOLUTION.md`. For now, `ec check` retains unresolved
includes with warning `E-S0005` and reports a partial semantic check; native
`ec build`/`ec run`/`ec translate` reject unresolved includes (`E-C0001`).
Basic programs require **no include** and `lib.eh` is optional (ADR-018). The
ELib Prelude is automatically available and is not imported.

### 4.6 Operators and punctuation

Approved/tokenized symbols:

```text
{ } ( ) [ ] ; , : .
= == != < <= > >= && || ! & | ^ ~ << >> + - * / %
```

`=` is assignment; `==` is equality. There is no `===`.

Arithmetic `+ - * / %` and unary `+ -` are implemented with C17 precedence
(ADR-015). Comparison, logical, bitwise, shift and member/index operators are
reserved but **not implemented**; the parser rejects them explicitly (`E-P0106`).

## 5. Variable declarations

Approved grammar (ADR-004):

```text
declaration = DEFINE type identifier { "[" constant "]" }
              [ "=" ( expression | initializer_list ) ] ";" ;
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
2. Scalar declarations require an initializer (`E-T0033`). Aggregate
   declarations (arrays and structures) may omit it and receive recursive
   default initialization (zero, false, empty string, recursively).
3. Fixed-size array dimensions are written after the name and must be positive
   compile-time integer constants (`E-T0024`). There are no VLAs.
4. Positional initializer lists require exactly one value per array element or
   structure field (`E-T0025`, `E-T0037`); nested aggregates use nested braces.
   Structures also support named initialization
   (`Point { x: 1, y: 2 }`), where every field appears exactly once
   (`E-T0045`, `E-T0046`). Named fields are materialized in source order.
   Positional initialization remains valid.
5. Statements end with `;`.
6. Blocks use braces `{ }`.

Named structure initialization:

```c
definir Point point = Point { x: 1, y: 2 };   /* French */
define Point point = Point { x: 1, y: 2 };    /* English */
```

Traditional C17 equivalent (pedagogical, not generated code):

```c
Point point = { .x = 1, .y = 2 };
```

Structures are top-level declarations:

```c
structure Etudiant { entier identifiant; entier notes[3]; }
struct Student { integer id; integer scores[3]; }
```

Fields may be primitive types, strings, fixed arrays or previously declared
structures. Pointer fields remain rejected (`E-T0031`) because pointer-field
default initialization is not approved, even though null pointers themselves
are implemented. Structures and fixed arrays are by-value types and may be
passed and returned by value (ADR-036).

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
   represents the command-line arguments (C-style `argc`, `argv`). The M05
   native backend **rejects** this form with `E-C0003` until a documented
   argument adapter exists; arguments are never silently discarded.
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

Rules (implemented in M04.2 for the supported subset):

1. Explicit return type and explicit parameter types.
2. A non-`vide`/`void` function must return a value; returns are type-checked.
   Missing-return analysis currently covers the supported straight-line/nested
   block subset (no control flow yet).
3. Recursion and forward references are allowed and type-checked.
4. Function calls are supported: argument count and types are validated against
   the signature; no overloading or generics.
5. Prototypes and header declarations are **PENDING** (`OQ-24`).

## 8. Statements

Approved for the initial compiler line:

| Statement | Form | Status |
|---|---|---|
| Declaration | `definir entier x = 1;` / `define integer x = 1;` | Approved; typed in M04.2 |
| Aggregate declaration | `define integer a[3] = {1, 2, 3};` / `define Point p;` | **Implemented (M07)**; ADR-031/032 |
| Assignment | `x = 2;`, `p.x = 2;`, `a[i] = 2;`, `p = q;`, `a = b;` | Approved; field/index/aggregate copy |
| Return | `returner expr;` / `return expr;` | Approved; type-checked |
| Output | `afficher expr;` / `display expr;` | Approved (ADR-016); display-type checked; M05 native formatting implemented |
| File writing | `ecrire(chemin, contenu)` / `write(path, content)` | **Implemented (DO019/DO022)**; explicit `fichier.eh`/`file.eh`; `(string, text_source) -> boolean`; owned-text identifier accepted non-owningly |
| File resources | `FichierInitialiser`/`FileInit`, `FichierOuvrir`/`FileOpen`, `FichierFermer`/`FileClose`, `FichierEcrire`/`FileWrite`, `FichierExiste`/`FileExists`, `FichierTaille`/`FileSize` | **Implemented (DO020)**; opaque resources, typed modes/statuses, explicit close |
| File reading | `FichierLire`/`FileRead`, `FichierFin`/`FileEnd`, `lire`/`read` | **Implemented (DO022)**; owned destination, UTF-8 boundaries, EOF, partial progress |
| Standard input | `saisir`/`input` | **Implemented (DO022)**; one logical line, owned destination, UTF-8 validation, CRLF/CR policy, 1 MiB limit |
| Mathematics | `elib.math`, fourteen `Math*` operations, `MathPi`/`MathE` | **Implemented (DO023)**; restricted same-type numeric dispatch, binary32 decimal, five statuses, seven advanced recoverable operations |
| Native C declarations | `extern "C"` / `externe "C"` top-level declaration blocks | **Implemented (DO024)**; scalar ABI, optional `symbol`/`symbole` aliases, trusted headers, explicit native linking |
| Owned text | `TexteDynamique`/`DynamicString`, `TexteCreer`/`StringCreate`, `TexteAjouter`/`StringAppend`, `TexteLongueur`/`StringLength`, `TexteCapacite`/`StringCapacity`, `TexteReserver`/`StringReserve`, `TexteVider`/`StringClear`, `TexteLiberer`/`StringFree`, `TexteComparer`/`StringCompare` | **Implemented (DO021)**; explicit import, ownership, byte lengths, embedded NUL, direct display |
| Block | `{ ... }` | Approved |
| Conditionals | `si`/`if`, `sinon`/`else`, `sinon si`/`else if` | **Implemented (M06)**; `choisir`/`switch` deferred |
| Loops | `pour`/`for`, `tantque`/`while`, `faire`/`do`, `arreter`/`break`, `suivant`/`continue` | **Implemented (M06)** |
| Simplified iteration | `boucle (de 0 a 4)` / `loop (from 0 to 4)`, optional explicit counter and `pas`/`step` | **Implemented (DO009)** |

**M06 implementation status:** conditionals, else-if, while/for/do loops,
break/continue, comparisons and logical operators are parsed, type-checked and
lowered to native C17. Conditions require `boolean`; numeric truthiness is
rejected. Curly braces are mandatory. `switch`/`case` remain deferred.

**M07 implementation status:** fixed-size arrays, nominal structures, nested
aggregates, positional initializer lists, aggregate default initialization,
field/index access and checked bounds are parsed, typed and lowered to C17.
Array assignment/copy, array parameters/returns, structure parameters/returns
and addressable fields/elements are implemented (DO010). Null pointers are
implemented (DO012); pointer fields, pointer arithmetic, dynamic arrays,
pointer comparison beyond null and floating-point ranges remain deferred.

**DO009 simplified iteration:** `boucle`/`loop` is a native range construct,
not a library function or textual substitution. Endpoints are inclusive; the
default step magnitude is one; direction is chosen from start/end; custom steps
are strictly positive magnitudes. Range expressions are evaluated once in
source order, counters are read-only with lexical loop scope, and advancement
is overflow-safe at integer boundaries. Traditional `pour`/`for`,
`tantque`/`while` and `faire`/`do` loops remain unchanged.

```c
boucle (de 0 a 4) { afficher compter; }
boucle (definir entier i de 0 a 10 pas 2) { afficher i; }

loop (from 0 to 4) { display counter; }
loop (define integer i from 0 to 10 step 2) { display i; }
```

The automatic counter is `compter`/`counter`. The header words `de`/`from`,
`a`/`to` and `pas`/`step` are contextual and remain ordinary identifiers
elsewhere; `a` explicitly remains usable as a variable. Zero/negative constant
steps are compile-time errors (`E-T0040`); non-constant non-positive steps abort
at runtime with `E-R0011`. Counter assignment/address-taking is rejected
(`E-T0041`/`E-T0042`).

**M05 implementation status:** declarations, assignment, return, display and
blocks are parsed, type-checked and lowered to native C17. File writing was
explicitly rejected at M05 (`E-P0109`) and is implemented in DO019. Pending rows
(input) and `fixe`/`const` remain explicit `E-P` rejections.

Display policy in M05: one newline per statement; booleans are `vrai`/`faux` in
French and `true`/`false` in English; integers use portable `inttypes.h`
formats; `decimal` uses `%.9g`, `double` uses `%.17g`; strings are written by
explicit byte length; characters are encoded as UTF-8. No user string is used
as a format string.

## 9. Expressions (implemented subset)

The following expression forms are implemented and type-checked in both modes:

- integer, floating-point, boolean, character and string literals;
- identifiers and parenthesized expressions;
- unary `+` and `-`;
- binary arithmetic `+ - * / %` with C17 precedence and left associativity;
- comparisons `== != < <= > >=` yielding `boolean` (numeric, boolean equality
  and character code-point comparisons);
- logical `et`/`and`/`&&`, `ou`/`or`/`||`, `non`/`not`/`!` with short-circuit
  evaluation; operands must be boolean;
- ordinary function calls with argument count/type validation;
- explicit conversions `convertir<T>(expr)` / `convert<T>(expr)`;
- pointer intrinsics (`PointeurAdresse`/`PointerAddress`,
  `PointeurValeur`/`PointerValue`) including writable dereference targets;
- array indexing `array[index]` with element type resolution and checked
  bounds (`E-T0026`, `E-T0027`, runtime `E-R0010`);
- structure member access `value.field` with nominal field resolution
  (`E-T0030`, `E-T0034`);
- initializer lists `{...}` in aggregate declarations only.

Assignment target grammar supports variables, pointer dereferences and lvalue
field/index chains:

```c
PointeurValeur(ptr) = 20;
point.x = 3;
values[1] = point.x;
```

Structure and array values copy on initialization/assignment; the copies are
independent. Arrays do not decay to pointers. Aggregate parameters/returns use
generated by-value C wrappers and preserve copy semantics.

Integer arithmetic is checked: constant expressions producing overflow,
division/remainder by zero, `INT_MIN / -1`, `INT_MIN % -1` and invalid unary
negation are rejected at compile time; M05 enforces the same checks at runtime
through C17 helpers and terminates with a localized `E-R` diagnostic.
Integer division truncates toward zero; the remainder sign follows the dividend.
Floating-point division by zero follows IEEE-754 (ADR-011), not the integer rule.

Bitwise operators, shifts, pointer arithmetic, pointer ordering, unions, enums
and assignment expressions are **not implemented**; they are rejected
explicitly. Null pointers and null equality/inequality are implemented.
`switch`/`case` remain deferred. Chained comparison intent is not supported;
`a < b < c` is rejected by type checking. Array indexing and structure member
access are implemented (M07); aggregate function boundaries remain deferred.

**Null pointers (DO012, ADR-040):** `nul`/`null` is one canonical literal, typed
only by a surrounding pointer context. `Pointer<T> p = null`, pointer
assignment, `p == null`, `null != p`, null arguments and null returns are
implemented. Null-to-null comparison, null ordering, null arithmetic, integer
zero as a pointer and implicit pointer/boolean conversion are rejected. Every
dereference carries a mandatory runtime check (`E-R0012`) in debug and release;
statically definite null dereferences are rejected (`E-T0049`).

**Conversion policy (ADR-014):** value-preserving implicit widening only; explicit
conversion for narrowing, float→integer (truncates toward zero, validates the
truncated value against exclusive upper bounds, rejects NaN/infinity/out-of-range)
and other
supported pairs. Out-of-range constants, NaN/infinity→integer, boolean→numeric
and pointer conversions are rejected.

**Mathematical functions (ADR-017/018/019):** `addition`,
`soustraction`/`subtraction`, `multiplication`, `division`, `modulo` are
ordinary integer functions from ELib Prelude, automatically available in both
modes, resolved through the prelude symbol scope and type-checked against their
signatures. They are not keywords. Operator and named-function arithmetic share
one semantic model.

## 10. Pointers

Pointers are approved and specified in `POINTERS.md`:

- Type: `Pointeur<T>` / `Pointer<T>`
- Address-of intrinsic: `PointeurAdresse(x)` / `PointerAddress(x)`
- Dereference intrinsic: `PointeurValeur(p)` / `PointerValue(p)` (readable and
  writable)

`PointerAddress` accepts whole variables, structure fields and array elements
(including nested lvalues). Address-of a temporary is rejected. Traditional C
`*` / `&` notation is outside the approved initial syntax.

## 11. Types (implemented subset)

Primitive type names and representations are implemented per ADR-010/011/012/018
and detailed in `TYPE_SYSTEM.md`:

| French | English | Representation |
|---|---|---|
| `octet` | `byte` | unsigned 8-bit |
| `court` | `short` | signed 16-bit |
| `entier` | `integer` | signed 32-bit |
| `long` | `long` | signed 64-bit |
| `decimal` | `decimal` | IEEE-754 binary32 |
| `double` | `double` | IEEE-754 binary64 |
| `booleen` | `boolean` | logical |
| `caractere` | `character` | Unicode scalar value |
| `texte` | `string` | immutable UTF-8 + explicit byte length |
| `vide` | `void` | absence of a value |
| `Pointeur<T>` | `Pointer<T>` | typed pointer |
| `T[N]` | `T[N]` | fixed-size nested array; a value type copied by assignment |
| `structure` / `struct` | nominal structure | `struct`; value type |

M07 implements fixed-size arrays, nominal structures, nested aggregates,
positional initialization, default aggregate initialization, checked indexing
and member access. Still pending: dynamic string ownership/allocation, unions,
enums, aliases, pointer arithmetic, general pointer comparisons, dynamic
arrays, arrays of pointers and pointer fields. Array/structure function
boundaries and aggregate ABI are implemented.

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
- Native compiler toolchain: GCC or Clang targeting C17 on Unix; Microsoft `cl`
  targeting C17 on Windows. Compilers are detected and auto-detected compilers
  must compile/run a C17 probe; they are never downloaded.
- Structured control flow lowers to C17 with re-evaluated loop conditions,
  explicit continue labels for `for`/`do`, and guarded short-circuit blocks.
- Simplified range loops lower to a checked `for (;;)` with a scoped counter,
  a runtime direction flag, a continue label before advancement, and an
  overflow-free step-fits check at the boundary.
- The compiler automatically manages generated C header and linker
  dependencies for ordinary functionality (ADR-018); users do not import
  ordinary C headers manually.
- The compiler binary is `ec` (see `COMPILER_ARCHITECTURE.md`).
- The compiler MUST NOT be implemented as keyword replacement; it performs
  lexical, syntactic, semantic and type analysis before emitting C17.
- Backend entry points are `ec build`, `ec run` and `ec translate --to c`.
  French↔English source translation is not implemented in M05.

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


## DO017 additions — modules, public structures, dynamic arrays and memory

### Project-local modules

Quoted imports (`#inclure "x.eh"` / `#include "x.eh"`) load semantic module
contracts. Every source is canonicalized, contained in the root source
directory and classified before loading. Automatic sibling `.eh` → `.e`
discovery is approved. Headers declare typed functions and public nominal
structures; implementation-only functions and structures remain private.

Dependencies are deduplicated, cycle-checked, depth-checked and processed
dependency-first. Header dependencies and implementation-only dependencies are
tracked separately; implementation imports do not silently satisfy public
header contracts.

### Public structures

```c
@lang fr;
structure Point { entier x; entier y; }
fonction Point creerPoint(entier x, entier y);
```

```c
@lang en;
struct Point { integer x; integer y; }
function Point createPoint(integer x, integer y);
```

The defining module owns the nominal identity. Importers reuse the exact
`TypeId`; same-name structures in different modules remain distinct. Recursive
relationships through typed pointers are supported. Duplicate definitions,
ambiguous imported type names, inaccessible public types and recursive by-value
layouts are rejected. Header constants, aliases, re-exports and cross-module
forward declarations remain pending.

### Dynamic arrays

`DynamicArray<T>` / `TableauDynamique<T>` is a restricted ELib collection
abstraction imported through `collection.eh`. It is not a general user generic.
The approved operations are create, append, length, capacity, resize and free.
See `DYNAMIC_ARRAYS.md` for the complete contract, descriptor restrictions,
bounds, growth and pending decisions.

### Extended memory operations

`elib.memory` adds typed `MemorySize`, `MemoryCopy`, `MemoryMove` and
`MemoryFill`. They operate on exact registered allocation bases with typed
element offsets/counts, checked ranges and controlled diagnostics. Null and
zero-count behavior, return conventions and pointer-containing element support
remain pending. See `MEMORY_SAFETY.md` and `MEMORY_LIBRARY.md`.


### Path-based file writing

`elib.file` provides `ecrire(chemin, contenu)` / `write(path, content) ->
boolean`. The function requires an explicit `fichier.eh`/`file.eh` import,
creates or truncates the target, writes the exact UTF-8 byte length without an
implicit newline, closes the file and returns true only when writing and closing
succeed. Empty content is valid; recoverable filesystem failures return false.
Relative paths resolve against the application working directory. The content
argument is either immutable text or an existing owned `DynamicString`
identifier. Owned sources are accessed non-owningly; capacity and terminator
bytes are never written, and the source remains valid after success or
recoverable failure.

### Explicit file resources and advanced operations

`elib.file` also provides opaque `Fichier`/`File` resources:

```text
FichierInitialiser() -> Fichier                 FileInit() -> File
FichierOuvrir(Pointeur<Fichier>, texte, ModeFichier) -> StatutFichier
FileOpen(Pointer<File>, string, FileMode) -> FileStatus
FichierFermer(Pointeur<Fichier>) -> StatutFichier
FileClose(Pointer<File>) -> FileStatus
FichierEcrire(Pointeur<Fichier>, text_source, Pointeur<long>) -> StatutFichier
FileWrite(Pointer<File>, text_source, Pointer<long>) -> FileStatus
FichierExiste(texte, Pointeur<booleen>) -> StatutFichier
FileExists(string, Pointer<boolean>) -> FileStatus
FichierTaille(Pointeur<Fichier>, Pointeur<long>) -> StatutFichier
FileSize(Pointer<File>, Pointer<long>) -> FileStatus
```

Resources are non-copyable, explicitly initialized and explicitly closed.
`Pointer<File>` is the only non-owning access form; by-value resources, resource
aggregates, nested resource pointers and resource-pointer returns are rejected.
Modes are restricted typed constants (`ModeLecture`/`ReadMode`,
`ModeEcriture`/`WriteMode`, `ModeAjout`/`AppendMode`). Advanced operations
return a restricted `StatutFichier`/`FileStatus`; expected filesystem failures
are recoverable and statuses compare only with `==`/`!=`. `FileWrite` reports
completed bytes through a `long` output pointer.

Writable output pointers must be direct addresses of writable variables or
parameters with an approved forwarding chain. DO023 rejects null literals,
indirect pointer variables, freed/reallocated heap pointers, member/index
addresses, dereferenced pointers and unknown provenance with `E-T0097`; direct
and nested modular forwarding remain supported. Output initialization is
null-guarded and destinations are validated before filesystem or native
operations.

### Owned dynamic text

`elib.file` provides advanced `FileRead(Pointer<File>, Pointer<DynamicString>,
long, Pointer<long>) -> FileStatus` and `FileEnd(Pointer<File>,
Pointer<boolean>) -> FileStatus`, plus beginner `lire`/`read(path,
Pointer<DynamicString>) -> boolean`. Advanced reads append complete validated
UTF-8 units; requested bytes limit delivered bytes; completed bytes count
committed destination bytes. Each open read resource retains a bounded 64 KiB
recovery buffer for complete undelivered text and incomplete scalars. Recoverable
native or destination-allocation failures preserve destination content and
buffered bytes; retry delivers exactly once. Advanced reading has no arbitrary
64 MiB destination limit. Beginner reads validate the destination before open,
replace it only after successful complete reading/closure and enforce a 64 MiB
logical limit before substantial staging growth; exactly 64 MiB succeeds. EOF
and empty/zero-request states are distinct; invalid encoding and too-small
delivery limits have recoverable statuses. The exact approved contract is in
`FILE_READING_CONTRACT_DO022.md` with the DO023 correction record.

`elib.input` provides beginner `saisir(Pointeur<TexteDynamique>) -> booleen` and
`input(Pointer<DynamicString>) -> boolean`. A successful call replaces the
destination with one logical line; failures preserve it. LF and CRLF delimiters
are stripped, standalone CR and embedded NUL are content, empty lines succeed,
EOF returns false, invalid UTF-8 or a line over 1 MiB is consumed and returns
false, and a fixed read-ahead buffer preserves following lines. Interactive
Windows consoles use validated wide-character input; redirected Windows input
uses native byte handles (`ReadFile`) so `0x1A`, NUL, CRLF and UTF-8 bytes are
not CRT text-translated. The exact approved contract is in
`STANDARD_INPUT_CONTRACT_DO022.md`.

`elib.math` provides fourteen bilingual beginner operations, `MathPi`/`MathE`
binary32 constants, five restricted statuses and seven advanced `MathTry*`
operations. `MathAbs`/`MathMin`/`MathMax` use same-type `integer`/`long`/
`decimal` dispatch; other operations are decimal-only. Mixed numeric types are
rejected without implicit widening. Beginner domain/overflow/pole/invalid/
signed-minimum-absolute failures are controlled E-R0034–E-R0038 diagnostics;
advanced operations return `MathStatus` and preserve output on failure.
Underflow is a successful IEEE-compatible subnormal/zero result. The exact
approved contract is in `MATH_API_CONTRACT_DO023.md`.

`extern "C"` / `externe "C"` blocks declare native C functions without bodies.
The initial ABI maps `integer` to `int32_t`, `long` to `int64_t`, `decimal` to
`float`, `boolean` to C17 `bool`, and `void` to `void`. Pointers, strings,
arrays, structures, callbacks, variadics, function pointers and ownership
transfer are deferred. External calls are impure, evaluate arguments
left-to-right exactly once and are not folded, eliminated or reordered across
observable effects. Native code has full process privileges and is not
sandboxed. The approved contract is in `C_INTEROPERABILITY_CONTRACT_DO024.md`.

`elib.string` provides `TexteDynamique`/`DynamicString`, an opaque explicitly
owned UTF-8 text resource distinct from immutable `texte`/`string`.
`StringCreate` is allocation-free; append/reserve perform checked growth;
length/capacity are byte counts; clear retains capacity; free resets to valid
empty; comparison is unsigned-byte, case-sensitive and length-aware; direct
display of a dynamic-string identifier is non-owning. Invalid UTF-8 append and
allocation failure return false without mutation. Embedded NUL is content.

The exact approved contract is in `STRING_API_CONTRACT_DO021.md`. Automatic
conversion, runtime concatenation and borrowed views remain deferred.

## DO020 implemented boundary and deferred proposals

Path writing, explicit file resources, file reading, standard input, owned
dynamic strings, dynamic-text writing sources and the mathematical standard
library are implemented. Native C
interoperability remains a proposal. Advanced typed-status input, pointer-form
writer sources, seeking, locking, atomic replacement, deletion, renaming and
directory management remain deferred. `ecrire`/`write` are never console-output aliases. File type identities
are not a stable external ABI.
