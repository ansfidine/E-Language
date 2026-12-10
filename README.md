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

> **Status: pre-alpha.** The compiler front end includes a bilingual lexer,
> localized diagnostics, parser/AST, M04.1 symbol resolution and M04.2 type
> checking for the supported subset: primitive/pointer types, checked constant
> arithmetic, conversions, function calls and the integer ELib Prelude.
> Runtime checks, include resolution and C generation are next. Nothing here is
> usable for real programs yet.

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

Basic programs require **no include**. `lib.eh` is optional. The ELib Prelude
(`addition`, `soustraction`/`subtraction`, `multiplication`, `division`,
`modulo`) is planned as automatically available E functions — not keywords —
once arithmetic is implemented (ADR-017/018).

The approved design reserves `afficher` / `display` for screen output and
`ecrire` / `write` for file writing. File I/O syntax and implementation are
pending; the compiler rejects file writing explicitly until its specification is
approved. `ecrire` / `write` must never silently print to the console.

### Type system and ELib Prelude

The supported subset includes fixed-width integers (`byte`, `short`, `integer`,
`long`), IEEE-754 `decimal`/`double`, `boolean`, Unicode-scalar `character`,
immutable UTF-8 `string`, `void` and typed pointers. Constant integer overflow,
division/remainder by zero and invalid conversions are diagnosed; runtime checks
and C generation are M05.

The five approved arithmetic functions (`addition`, `soustraction`/
`subtraction`, `multiplication`, `division`, `modulo`) are ordinary E Language
functions from the automatically available ELib Prelude — not keywords and not
requiring `lib.eh`. Function calls, arithmetic operators and explicit
`convertir<T>` / `convert<T>` conversions are type-checked. Execution is still
deferred to the native backend.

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
| [M05 codegen plan](docs/development/M05_CODEGEN_PLAN.md) | Planned C17 backend architecture |
| [ADR approval package](docs/adr/APPROVAL_PACKAGE_009_015.md) | Resolution record for ADR-009 through ADR-015 |
| [ADRs](docs/adr/) | Architecture decision records (ADR-001…020) |

## Repository layout

```text
compiler/
├── diagnostics/   # Spans, source files, diagnostics rendering   (implemented)
├── lexer/         # Bilingual lexer and keyword registry          (implemented)
├── ast/           # Shared AST and canonical rendering            (implemented)
├── parser/        # Recursive-descent parser                      (implemented)
├── types/         # Semantic types, IDs and signatures            (M04.2)
├── semantic/      # Symbols, scopes, type checker and typed HIR     (M04.2)
├── cli/           # `ec` CLI: lexical + syntax + semantic check
└── codegen/       # (planned, M05)
elib/              # Prelude reference + library architecture (M05 implementation)
docs/              # Specification, architecture, ADRs, roadmap
examples/          # Reference programs (fr/ en/); future references marked
tests/             # Shared fixtures (bilingual parity, invalid programs)
```

Directories are added progressively — no empty placeholder crates.

`examples/reference/` contains **future reference programs**. Arithmetic
references now pass `ec check` (lexical, syntax and semantic validation) but are
not executable until M05. Other future references (student management) still use
unapproved structures/loops/imports and are explicitly marked. Current executable
front-end examples live in `examples/fr/` and `examples/en/`.

## Building

Prerequisites: a Rust stable toolchain. A C compiler (GCC or Clang) will be
required from the code-generation milestone onward.

```bash
cargo build --workspace
cargo test --workspace
cargo run -p ec-cli -- --version
cargo run -p ec-cli -- check examples/fr/hello.e
```

Quality gates (also enforced by CI):

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace
```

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
