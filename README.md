# E Language — EC (Easy C)

**Easy to learn. Ready for C.**

E Language (*E* for *Easy*), also known as **EC (Easy C)**, is an open-source,
compiled, bilingual programming language inspired by C. It lets students learn
real programming fundamentals — static typing, memory, pointers, compilation and
linking — in French or in English, and then move to C with almost no new
concepts to learn.

| Designation | Official identity |
|---|---|
| Primary name | **E Language** |
| Secondary name | **EC (Easy C)** |
| Compiler command | `ec` |
| Repository | `E-Language` |
| Source extension | `.e` |
| Slogan | Easy to learn. Ready for C. |

> **Status: pre-alpha native compiler.** `ec` now performs bilingual lexing,
> parsing, semantic/type checking, deterministic C17 generation, checked runtime
> enforcement and native compilation for the approved subset: primitives,
> typed pointers, arithmetic, comparisons, short-circuit logical operators,
> conditionals, while/for/do loops, break/continue, recursion, conversions,
> function calls, fixed-size arrays, nominal structures, nested aggregates,
> checked array bounds, aggregate by-value parameters/returns and copying,
> named structure initialization, addressable fields/elements, typed pointer
> fields, self-referencing and mutually recursive structures, shallow aggregate
> copies, fixed-size arrays of typed pointers, checked zero-based heap-pointer
> indexing, checked simplified range iteration (`boucle`/`loop`), contextual null
> pointers (`nul`/`null`) with mandatory dereference checks, explicit dynamic
> memory (`memoire.eh`/`memory.eh`: allocate, release, typed reallocate),
> multi-file project modules with typed headers and public nominal structures,
> restricted dynamic arrays via `collection.eh`, typed extended memory operations,
> path-based UTF-8 file writing and explicit native file resources via
> `fichier.eh`/`file.eh`, UTF-8 file reading and EOF via the same module,
> standard-input lines via `saisie.eh`/`input.eh`, explicitly owned dynamic UTF-8
> text via `texte.eh`/`string.eh`, binary32 mathematics via
> `maths.eh`/`math.eh`, mixed French/English sources, and the integer ELib
> Prelude.
> Vocabulary is fully case-sensitive. Header-free programs require no imports.
>
> Switch statements, unions/enums, borrowed text views, runtime string
> concatenation, pointer-form writer sources, package management,
> floating-point ranges and unrestricted pointer operations (arithmetic,
> ordering, subtraction, casts, array decay) remain future milestones. Project-local and standard ELib module imports are
> implemented. The built-in `elib.memory`, `elib.collection`, `elib.file` and
> `elib.string` modules and their bilingual headers are implemented for their
> approved subsets.
> The project is not production-ready. The `v0.1.0-alpha.1` release is prepared
> but not tagged or published.

## Modular programming

A root `.e` file may import project-local `.eh` headers and standard ELib
headers. Headers declare typed functions; sibling `.e` files provide their
implementations.

```c
@lang en;

// calculation.eh
function integer square(integer value);

// main.e
#include "calculation.eh"
function main() {
    display square(5);
    return 0;
}
```

```bash
ec run main.e
```

The implementation file `calculation.e` is discovered from the header stem.
Duplicate imports are idempotent, unsupported cycles are diagnosed, and French
and English modules can be mixed without translating user-defined identifiers.
Complete projects live under `examples/modular/`.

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

```c
typedef struct Point { int32_t x; int32_t y; } Point;
Point createPoint(int32_t x, int32_t y);
```

The defining module owns the nominal type identity. Importers share it, while
same-name structures in different modules remain distinct.

### Dynamic arrays

```c
@lang fr;
#inclure<collection.eh>
fonction principal() {
    definir TableauDynamique<entier> nombres = TableauCreer<entier>(0);
    si (non TableauAjouter(PointeurAdresse(nombres), 10)) {
        TableauLiberer(PointeurAdresse(nombres));
        returner 1;
    }
    afficher nombres[0];
    TableauLiberer(PointeurAdresse(nombres));
    returner 0;
}
```

```c
@lang en;
#include<collection.eh>
function main() {
    define DynamicArray<integer> numbers = ArrayCreate<integer>(0);
    if (not ArrayAppend(PointerAddress(numbers), 10)) {
        ArrayFree(PointerAddress(numbers));
        return 1;
    }
    display numbers[0];
    ArrayFree(PointerAddress(numbers));
    return 0;
}
```

```c
DynamicArray numbers = {0};
if (!array_append(&numbers, 10)) {
    array_free(&numbers);
    return 1;
}
printf("%" PRId32 "\n", numbers.data[0]);
array_free(&numbers);
```

Descriptors use logical length versus capacity, checked growth, explicit
release and logical bounds checks. Descriptor copying is rejected. Recoverable
allocation/metadata failures return `false` without changing descriptor state.
Full rules: [dynamic arrays](docs/specification/DYNAMIC_ARRAYS.md).

### Extended memory

```c
MemoryFill(buffer, 0, count, 5);
MemoryCopy(destination, 0, source, 0, count);
MemoryMove(destination, 1, destination, 0, count - 1);
display MemorySize(destination);
```

```c
MemoireRemplir(tampon, 0, nombre, 5);
MemoireCopier(destination, 0, source, 0, nombre);
MemoireDeplacer(destination, 1, destination, 0, nombre - 1);
afficher MemoireTaille(destination);
```

Typed size/copy/move/fill require explicit `memory.eh`/`memoire.eh` and use
registered allocation bases, checked ranges and controlled runtime diagnostics.
`MemoryFree(null)` is a no-op; null size/copy/move/fill and zero-count ranges
follow the stable DO018 contracts.

### File writing

`ecrire`/`write` are file operations, never console-output aliases. They require
an explicit `fichier.eh`/`file.eh` import and return `boolean`.

```c
@lang en;
#include<file.eh>

function main() {
    define string content = "Hello, World!\n";
    if (not write("report.txt", content)) {
        display "Unable to write the file.";
        return 1;
    }
    display "File saved.";
    return 0;
}
```

The operation creates or truncates the file, writes the exact UTF-8 byte
length, never appends an implicit newline, closes the file and returns true only
when writing and closing succeed. Empty content is valid. Relative paths use the
application working directory.

Explicit resources, modes, typed statuses, append, existence and size queries
are available through the advanced API:

```c
@lang en;
#include<file.eh>

function main() {
    define File file = FileInit();
    define long bytes = 0;
    define FileStatus status =
        FileOpen(PointerAddress(file), "report.txt", WriteMode);
    if (status != FileSuccess) {
        return 1;
    }
    status = FileWrite(
        PointerAddress(file), "Hello", PointerAddress(bytes));
    if (FileClose(PointerAddress(file)) != FileSuccess or status != FileSuccess) {
        return 2;
    }
    display bytes;
    return 0;
}
```

Resources are opaque, non-copyable and explicitly closed. Read mode opens an
existing file; write mode creates/truncates on open; append uses native append.
Public reading (`FileRead`/`FichierLire`) and `FileEnd` remain deferred. See
[file library](docs/architecture/FILE_LIBRARY.md) and the
[DO020 API contract](docs/architecture/FILE_API_CONTRACT_DO020.md).

### Dynamic strings

`elib.string` adds an explicitly owned UTF-8 text type. It is distinct from
immutable `texte`/`string`; creation is allocation-free, mutation is explicit
and release is required.

```c
@lang en;
#include<string.eh>

function main() {
    define DynamicString message = StringCreate();
    if (not StringAppend(PointerAddress(message), "Bonjour") or
        not StringAppend(PointerAddress(message), " Easy C")) {
        StringFree(PointerAddress(message));
        return 1;
    }
    display message;
    display StringLength(message);
    StringFree(PointerAddress(message));
    return 0;
}
```

Supported operations are create, append, length, capacity, reserve, clear,
free and compare. Length/capacity are bytes; embedded NUL is content; append
validates UTF-8. Allocation failure preserves existing content. Borrowed views,
automatic conversion and runtime concatenation remain deferred; file reading and
standard input are separate approved modules. See the [string library](docs/architecture/STRING_LIBRARY.md)
and [approved contract](docs/architecture/STRING_API_CONTRACT_DO021.md).

## Philosophy

**Keep what is simple in C. Simplify what is difficult.**

- One language, two equal first-class modes: French and English.
- Descriptive vocabulary: `integer` instead of `int`, `afficher` / `display`
  instead of `printf`.
- Real compilation: E source is translated to readable C17, then compiled to a
  native executable with GCC or Clang. No virtual machine, no bytecode engine,
  no mandatory garbage collector.
- C concepts are preserved: pointers remain pointers, memory remains memory.
  Their *syntax* is simplified, never hidden.
- Null is a normal pointer value. Every dereference is checked in debug and
  release builds; allocation and release are explicit `elib.memory` calls.
- Every feature ships with automated tests in both language modes.

## Bilingual by design

Every French and English program is the same program. Only the vocabulary
changes:

```c
@lang fr;

fonction principal() {
    definir entier age = 19;
    afficher age;
    returner 0;
}
```

```c
@lang en;

function main() {
    define integer age = 19;
    display age;
    return 0;
}
```

Both compile to the same internal token stream, the same AST, and semantically
equivalent C. A feature that exists in only one mode is not a finished feature.

### Hello World

French:

```c
@lang fr;

fonction principal() {
    afficher "Bonjour le monde !";
    returner 0;
}
```

English:

```c
@lang en;

function main() {
    display "Hello, World!";
    return 0;
}
```

Basic programs require **no include**. The ELib Prelude (`addition`,
`soustraction`/`subtraction`, `multiplication`, `division`, `modulo`) is
automatically available as ordinary E functions — not keywords — and is
compiled from `elib/prelude/arithmetic.e`.

Build and run:

```bash
cargo run -p ec-cli -- run examples/en/hello.e
cargo run -p ec-cli -- run examples/fr/hello.e
```

Native output:

```text
Hello, World!
```

```text
Bonjour le monde !
```

The approved design reserves `afficher` / `display` for screen output and
`ecrire` / `write` for file writing. DO019 implements the boolean path helper
`ecrire(path, contenu)` / `write(path, content) -> boolean` when
`fichier.eh`/`file.eh` is imported. Advanced handles, reading, modes and typed
error statuses are still pending. `ecrire` / `write` never silently print to the
console.

### Type system and ELib Prelude

The supported subset includes fixed-width integers (`byte`, `short`, `integer`,
`long`), IEEE-754 `decimal`/`double`, `boolean`, Unicode-scalar `character`,
immutable UTF-8 `string`, `void` and typed pointers. Integer overflow,
division/remainder by zero, signed-minimum `/-1`/`%-1`, invalid negation and
unsafe conversions are checked at compile time for constants and at runtime for
dynamic values. Floating-point-to-integer conversions validate the truncated
value against exclusive bounds and never cast an out-of-range value.

The five approved arithmetic functions are ordinary E Language functions from
the automatically available ELib Prelude. Function calls, arithmetic operators
and explicit `convertir<T>` / `convert<T>` conversions are type-checked and
lowered from typed HIR. Display supports integers, floats, booleans, characters
and UTF-8 strings with explicit byte lengths, including embedded NUL.

## Documentation

| Document | Description |
|---|---|
| [Language specification](docs/specification/LANGUAGE_SPEC.md) | Draft v0.1 language specification |
| [Keyword blueprint](docs/specification/KEYWORDS.md) | Approved and proposed bilingual vocabulary |
| [Grammar](docs/specification/GRAMMAR.ebnf) | EBNF grammar (draft) |
| [Type system](docs/specification/TYPE_SYSTEM.md) | Implemented primitive/pointer types, literals, conversions |
| [Pointers](docs/specification/POINTERS.md) | Pointer types, intrinsics and checking |
| [Bilingual rules](docs/specification/BILINGUAL_RULES.md) | Parity rules and invariants |
| [Compiler architecture](docs/architecture/COMPILER_ARCHITECTURE.md) | Pipeline, crates, diagnostics, CLI |
| [ELib architecture](docs/architecture/ELIB_ARCHITECTURE.md) | Prelude, libraries, bilingual exports, bootstrap |
| [Include resolution](docs/architecture/INCLUDE_RESOLUTION.md) | Proposed include/module search and security rules |
| [Roadmap](docs/development/ROADMAP.md) | Phases, milestones and releases |
| [Project status](docs/development/PROJECT_STATUS.md) | Current state and open questions |
| [M04 semantic plan](docs/development/M04_SEMANTIC_PLAN.md) | Implemented semantic/type analysis and pending items |
| [M05 codegen record](docs/development/M05_CODEGEN_PLAN.md) | Implemented C17 backend architecture and evidence |
| [M06 control-flow record](docs/development/M06_CONTROL_FLOW.md) | Implemented conditions, comparisons, logical operators, loops and returns |
| [DO008 integration plan](docs/development/INTEGRATION_PLAN_DO008.md) | M06 corrections and M07 aggregate implementation map |
| [M07 aggregates record](docs/development/M07_AGGREGATES.md) | Fixed arrays, checked bounds, structures and student-management example |
| [DO009 integration plan](docs/development/INTEGRATION_PLAN_DO009.md) | Case-sensitive vocabulary, registry and simplified-loop implementation map |
| [M08 simplified iteration record](docs/development/M08_SIMPLIFIED_LOOPS.md) | `boucle`/`loop` grammar, scope, overflow safety and evidence |
| [DO010 integration plan](docs/development/INTEGRATION_PLAN_DO010.md) | Correctness recovery, aggregate completion and milestone reconciliation |
| [Aggregate ABI](docs/development/AGGREGATE_ABI.md) | Native array/struct value representation, by-value ABI and layout checks |
| [Memory model](docs/architecture/MEMORY_MODEL.md) | Storage durations, ordinary pointers, null, aliasing, allocation and release |
| [Memory safety policy](docs/specification/MEMORY_SAFETY.md) | Implemented compile-time, runtime and registry boundaries |
| [Memory library](docs/architecture/MEMORY_LIBRARY.md) | Implemented `memoire.eh`/`memory.eh` allocation, release and reallocation |
| [DO012 technical report](docs/development/DO012_TECHNICAL_REPORT.md) | Null semantics, ABI corrections, resource bounds and evidence |
| [DO013 technical report](docs/development/DO013_TECHNICAL_REPORT.md) | Dynamic memory, nullness hardening, registry, evidence and limitations |
| [DO014 technical report](docs/development/DO014_TECHNICAL_REPORT.md) | Recursive structures, pointer fields, canonical identities, hash registry and evidence |
| [DO015 technical report](docs/development/DO015_TECHNICAL_REPORT.md) | Registry corrections, checked heap indexing, pointer arrays and evidence |
| [DO016 technical report](docs/development/DO016_TECHNICAL_REPORT.md) | Modular compilation, headers, cross-module identities, effects and evidence |
| [DO017 technical report](docs/development/DO017_TECHNICAL_REPORT.md) | Audit corrections, public structures, dynamic arrays, extended memory and evidence |
| [DO018 technical report](docs/development/DO018_TECHNICAL_REPORT.md) | Recoverable collections, stable contracts, ELib metadata, initialization research and evidence |
| [Dynamic array and memory guide](docs/specification/DYNAMIC_ARRAYS.md) | Collection contract, descriptor rules, bounds, growth and extended memory |
| [ELib module metadata](docs/architecture/ELIB_MODULE_METADATA.md) | Authoritative schema, validation and runtime capability selection |
| [Executable documentation](docs/development/EXECUTABLE_DOCUMENTATION.md) | Verification manifest and example classifications |
| [Modular programming guide](docs/development/MODULAR_PROGRAMMING.md) | Creating headers, implementations, mixed-language projects and troubleshooting |
| [DO013 allocation proposal](docs/development/DO013_ALLOCATION_PROPOSAL.md) | Original typed allocation, release and owner-gate proposal (historical) |
| [ADR approval package](docs/adr/APPROVAL_PACKAGE_009_015.md) | Resolution record for ADR-009 through ADR-015 |
| [ADRs](docs/adr/) | Architecture decision records (ADR-001…073; mixed accepted/pending status is recorded per ADR) |
| [Release notes v0.1.0-alpha.1](docs/releases/v0.1.0-alpha.1.md) | Prepared release scope, prerequisites and limitations |

## Repository layout

```text
compiler/
├── diagnostics/   # Spans, source files, diagnostics rendering   (implemented)
├── lexer/         # Bilingual lexer and keyword registry          (implemented)
├── ast/           # Shared AST and canonical rendering            (implemented)
├── parser/        # Recursive-descent parser                      (implemented)
├── types/         # Semantic types, IDs, arrays and structures     (M04.2/M07)
├── semantic/      # Symbols, scopes, type checker and typed HIR     (M04.2/DO006/M07)
├── codegen/       # Deterministic C17 backend and checked runtime   (M05/M07)
└── cli/           # `ec` check/build/run/translate + toolchain      (M05)
elib/              # Prelude source compiled from E               (M05)
docs/              # Specification, architecture, ADRs, releases
examples/          # Executable FR/EN programs; future references marked
tests/             # Shared fixtures, native sanitizer programs
```

Directories are added progressively — no empty placeholder crates.

`examples/fr/` and `examples/en/` contain executable programs, including Hello
World, types, functions, arithmetic/Prelude, traditional loops, simplified
iteration, aggregate by-value examples, null pointers and bilingual
student-management programs. `examples/reference/` keeps only future programs that still
require unapproved features or imports.

## Building and using `ec`

Prerequisites:

- Rust stable (rustup).
- A C17 compiler: GCC or Clang on Linux/macOS; Microsoft `cl` (Visual Studio
  developer environment) on Windows. LLVM/Clang or MinGW may also be used. The
  compiler is detected with `EC_CC`/`CC` overrides; it is never downloaded.

```bash
cargo build --workspace
cargo test --workspace
cargo run -p ec-cli -- --version

cargo run -p ec-cli -- check examples/en/hello.e
cargo run -p ec-cli -- build examples/en/hello.e -o hello --release
cargo run -p ec-cli -- run examples/en/arithmetic.e
cargo run -p ec-cli -- run examples/en/factorial.e
cargo run -p ec-cli -- run examples/en/fibonacci.e
cargo run -p ec-cli -- run examples/en/control_flow.e
cargo run -p ec-cli -- run examples/en/null_pointers.e
cargo run -p ec-cli -- translate examples/en/hello.e --to c
```

`ec build` flags: `-o <path>`, `--keep-c`, `--debug`, `--release`.
`ec check` does not require an entry point; native builds require exactly one
no-argument `principal()`/`main()`. Entry-point argument forms are explicitly
rejected until an argument adapter exists. Unresolved includes are rejected for
native builds and reported as partial checks by `ec check`.

Quality gates (also enforced by CI):

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace
./scripts/sanitizers.sh   # Linux/macOS: ASan + UBSan
```

CI runs native compilation on Ubuntu, macOS and Windows. Generated C is built
with strict warnings-as-errors settings. Windows sanitizer coverage is a
documented platform limitation; ASan/UBSan are exercised on Linux and macOS.

## Current limitations

Not yet implemented: switch statements, bitwise/shift operators, VLAs,
unions/enums/aliases, borrowed text views, runtime string concatenation,
public separate-compilation CLI/object/library formats, native
pointers/strings/callbacks/variadics and general FFI, pointer-form
writer sources, package management and dependency
downloading, unrestricted pointer
arithmetic/ordering/subtraction/casts, array decay, general interior-pointer
indexing, general pointer-to-pointer equality, floating-point ranges, general
pointer-lifetime analysis, overloads, general user generics, debugger and
package manager. Project-local `.eh` modules, public header structures,
restricted `DynamicArray<T>` collections, extended typed memory operations and
validated ELib module metadata **are** implemented. Scalar native C
interoperability (`extern "C"`/`externe "C"`, fixed-width ABI, aliases,
trusted headers and explicit native linking) **is** implemented under the
approved DO024 contract; pointers, strings, callbacks, variadics, aggregates
and ownership transfer remain deferred. An internal separate-compilation
backend is available only through `EC_SEPARATE_COMPILATION=1`; the single-unit
backend remains the default and no public object/library format is frozen. Path-based file writing, explicit native file resources,
public file reading, standard input, owned dynamic strings and non-owning
dynamic-text writing sources and the mathematical standard library are
implemented. Borrowed views, pointer-form writer sources, numeric text
conversion and runtime concatenation remain deferred. Null
pointers, mandatory null dereference checks, typed pointer fields,
recursive structures, fixed-size pointer arrays, checked exact-base heap-pointer
indexing, `elib.memory` allocation/release and typed reallocation **are**
implemented. Direct and block-scoped local-address escapes are
rejected; indirect pointer escape and dangling/freed pointers are not covered
by a complete memory-safety claim. See the [project status](docs/development/PROJECT_STATUS.md) and the
[release notes](docs/releases/v0.1.0-alpha.1.md).

## Governance

| Role | Person | Responsibility |
|---|---|---|
| Project owner | Ansfidine Youssouf | Vision, final approval, releases |
| Chief architect | ChatGPT | Specification, architecture, review |
| Implementation engineer | DeepSeek | Implementation, testing, docs, reporting |

No milestone is complete without implementation evidence, automated tests,
documentation and technical review. See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

GNU General Public License v3.0 — see [LICENSE](LICENSE).
