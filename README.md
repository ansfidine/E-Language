# E Language — EC (Easy C)

**Easy to learn. Ready for C.**

E Language (*E* for *Easy*), also known as **EC (Easy C)**, is an open-source, compiled, bilingual programming
language inspired by C. It lets students learn real programming fundamentals —
static typing, memory, pointers, compilation and linking — in French or in
English, and then move to C with almost no new concepts to learn.

> **Status: pre-alpha.** Only the bilingual lexer front end exists today.
> The language specification is a draft under review. Nothing here is usable
> for real programs yet.

## Philosophy

**Keep what is simple in C. Simplify what is difficult.**

- One language, two equal first-class modes: French and English.
- Descriptive vocabulary: `integer` instead of `int`, `afficher` / `display` instead of
  `printf`.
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
#inclure<lib.eh>

fonction principal() {
    definir entier age = 19;
    afficher age;
    returner 0;
}
```

```c
@lang en;
#include<lib.eh>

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
#inclure<lib.eh>

fonction principal() {
    afficher "Bonjour le monde !";
    returner 0;
}
```

English:

```c
@lang en;
#include<lib.eh>

function main() {
    display "Hello, World!";
    return 0;
}
```

The approved design reserves `afficher` / `display` for screen output and `ecrire` / `write` for file writing. File I/O syntax and implementation are pending.

## Documentation

| Document | Description |
|---|---|
| [Language specification](docs/specification/LANGUAGE_SPEC.md) | Draft v0.1 language specification |
| [Keyword blueprint](docs/specification/KEYWORDS.md) | Approved and proposed bilingual vocabulary |
| [Grammar](docs/specification/GRAMMAR.ebnf) | EBNF grammar (draft) |
| [Type system](docs/specification/TYPE_SYSTEM.md) | Types and open type decisions |
| [Pointers](docs/specification/POINTERS.md) | Pointer types and intrinsics |
| [Bilingual rules](docs/specification/BILINGUAL_RULES.md) | Parity rules and invariants |
| [Compiler architecture](docs/architecture/COMPILER_ARCHITECTURE.md) | Pipeline, crates, diagnostics, CLI |
| [Roadmap](docs/development/ROADMAP.md) | Phases, milestones and releases |
| [Project status](docs/development/PROJECT_STATUS.md) | Current state and open questions |
| [ADRs](docs/adr/) | Architecture decision records |

## Repository layout

```text
compiler/
├── diagnostics/   # Spans, source files, diagnostics rendering   (implemented)
├── lexer/         # Bilingual lexer and keyword registry          (implemented)
├── cli/           # `ec` command-line interface                   (implemented)
├── parser/        # (planned, M03)
├── ast/           # (planned, M03)
├── semantic/      # (planned, M04)
├── types/         # (planned, M04)
└── codegen/       # (planned, M05)
docs/              # Specification, architecture, ADRs, roadmap
examples/          # Reference programs (fr/ en/)
tests/             # Shared fixtures (bilingual parity, invalid programs)
```

Directories are added progressively — no empty placeholder crates.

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
