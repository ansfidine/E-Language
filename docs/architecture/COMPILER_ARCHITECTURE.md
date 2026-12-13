# Compiler Architecture — v0.2

**Status:** Describes the implemented compiler through DO021: modular loader,
bilingual front end, typed HIR (including public structures, restricted dynamic
arrays, extended memory, path writing, opaque file resources and owned dynamic
strings), conservative function effects, deterministic C17 backend, checked
runtime, native toolchain invocation and native tests. General user generics,
borrowed views, public file reading, packages and separate object compilation
remain deferred.

## 1. Principles

- Native execution through C17 (ADR-001): no VM, no bytecode engine, no
  mandatory garbage collector.
- One front end, one AST, one semantics for French and English (ADR-003).
- Human-readable generated C so students can compare E and C.
- The front end is platform independent; only the final C toolchain differs per
  platform.
- Static analysis first: lexical, syntactic, semantic and type errors are
  reported before any C is generated.
- Diagnostics are structured, stable-coded and actionable.

## 2. Pipeline

```text
E source (.e)
   │
   ▼
[1] Source reader + language directive          ── implemented
   │
   ▼
[2] Bilingual lexer (shared, two dictionaries)  ── implemented
   │
   ▼
[3] Parser → AST                                 ── implemented (M03)
   │
   ▼
[4] Semantic analysis (symbols, scopes, resolution) ── implemented (M04.1)
   │
   ▼
[5] Type checker + typed HIR + control flow      ── implemented (M04.2/DO006/M06)
   │
   ▼
[6] C17 code generator (`ec-codegen`)            ── implemented (M05)
   │
   ▼
[7] GCC / Clang / MSVC invocation                ── implemented (M05)
   │
   ▼
[8] Linker → native executable                   ── implemented (M05)
```

The compiler must never be a keyword-replacement engine: stages 3–5 perform
real analysis.

## 3. Repository and crates

| Path | Package | Role | Status |
|---|---|---|---|
| `compiler/diagnostics` | `ec-diagnostics` | Spans, source files, diagnostics, rendering | Implemented |
| `compiler/lexer` | `ec-lexer` | Bilingual lexer, keyword registry, literal handling | Implemented |
| `compiler/ast` | `ec-ast` | Shared AST and canonical bilingual rendering | Implemented (M03) |
| `compiler/parser` | `ec-parser` | Recursive-descent parser, syntax diagnostics | Implemented (M03) |
| `compiler/types` | `ec-types` | Semantic primitive/pointer types, type IDs, signatures | Implemented (M04.2) |
| `compiler/semantic` | `ec-semantic` | Symbols, scopes, resolution, type checker, typed HIR, Prelude scope | Implemented (M04.2) |
| `compiler/cli` | `ec-cli` (binary `ec`) | Driver, CLI, toolchain detection, native tests | Implemented (M05) |
| `compiler/codegen` | `ec-codegen` | Deterministic C17 lowering and checked runtime | Implemented (M05) |
| `elib/` | bundled Prelude source | ELib Prelude (`arithmetic.e`) | Implemented subset; native bootstrap M05 |

Directories and crates are added progressively; no empty placeholder crates are
committed.

## 4. Data model (implemented)

| Type | Crate | Meaning |
|---|---|---|
| `Span` | `ec-diagnostics` | Half-open byte range `start..end` in UTF-8 source |
| `SourceFile` | `ec-diagnostics` | Name + text + line index; `line_col` maps bytes to 1-based line/column (columns count characters) |
| `Diagnostic` | `ec-diagnostics` | Severity, stable code, message, optional span, notes |
| `Diagnostics` | `ec-diagnostics` | Ordered bag with `has_errors()` / `error_count()` |
| `LanguageMode` | `ec-lexer` | `French` / `English` |
| `TokenKind` | `ec-lexer` | Mode-independent token universe; keyword variants shared by both modes |
| `Token` | `ec-lexer` | `TokenKind` + `Span` |
| `LexOutput` | `ec-lexer` | Detected mode, tokens, diagnostics |
| `SymbolId` / `ScopeId` / `TypeId` | `ec-semantic` / `ec-types` | Stable identifiers for declarations, scopes and written types |
| `SymbolTable` / `Scope` / `Symbol` | `ec-semantic` | Declarations, categories, scopes, lookup |
| `HirProgram` / `HirFunction` / `HirExpr` | `ec-semantic` | Fully typed HIR: resolved symbols/types, operators, calls, conversions, pointer ops, control-flow statements, spans |
| `GeneratedC` | `ec-codegen` | C17 source, native dependency manifest, entry-point metadata |
| `PreludeProgram` | `ec-codegen` | Validated/analyzed ELib Prelude source used for lowering |

Design notes:

- Byte offsets always fall on UTF-8 boundaries (the lexer advances whole
  characters).
- Keyword spelling is resolved only in the lexer; downstream stages must never
  branch on language mode.
- `LexOutput.mode` is the directive-selected mode. On a missing/malformed
  directive the lexer reports an error and falls back to English **for recovery
  only**.

## 5. Diagnostics

### 5.1 Code namespaces

| Prefix | Stage | Example |
|---|---|---|
| `E-L` | Lexer | `E-L0001` |
| `E-P` | Parser | `E-P0001` (reserved) |
| `E-S` | Semantic analysis | `E-S0001` (reserved) |
| `E-T` | Type checker | `E-T0001` (reserved) |
| `E-C` | Code generation / backend | `E-C0001` |
| `E-R` | Runtime / linking / native compiler | `E-R0001` |
| `E-I` | Internal compiler | `E-I0001` (reserved) |

Codes are stable public contract. Gaps are allowed; codes are never renumbered
casually.

### 5.2 Implemented lexical codes

| Code | Meaning |
|---|---|
| `E-L0001` | Missing language directive |
| `E-L0002` | Malformed language directive |
| `E-L0003` | Unsupported language tag |
| `E-L0004` | Source file is not valid UTF-8 |
| `E-L0005` | Misplaced/duplicate language directive |
| `E-L0100` | Unexpected character |
| `E-L0101` | Unterminated block comment |
| `E-L0102` | Unexpected `@` |
| `E-L0110` | Wrong include keyword for the active mode |
| `E-L0111` | Missing `<` after include keyword |
| `E-L0112` | Unterminated include path (missing `>`) |
| `E-L0113` | Empty include path |
| `E-L0201` | Unterminated string literal (end of file) |
| `E-L0202` | Unterminated string literal (end of line) |
| `E-L0203` | Unknown escape sequence |
| `E-L0204` | Empty character literal |
| `E-L0205` | Character literal with more than one character |
| `E-L0206` | Unterminated character literal |

### 5.2 Implemented parser codes

| Code | Meaning |
|---|---|
| `E-P0001` | Unexpected token: expected X, found Y |
| `E-P0101` | Control-flow statement not supported yet |
| `E-P0102` | Data-structure declaration not supported yet |
| `E-P0103` | Constant declaration not supported yet |
| `E-P0104` | `lire`/`read` statement not supported yet |
| `E-P0105` | Reserved; null literals are now supported (DO012) |
| `E-P0106` | Binary operator not supported yet (precedence pending) |
| `E-P0107` | Reserved (floating-point literals are now supported) |
| `E-P0108` | Top-level declaration not supported (OQ-12) |
| `E-P0109` | Historical: file writing was unsupported before DO019 (ADR-016); the approved boolean path helper is now implemented |
| `E-P0110` | Nesting too deep (stack-safety guard) |

### 5.2 Implemented semantic codes (M04.1)

| Code | Meaning |
|---|---|
| `E-S0001` | Duplicate declaration in the same scope |
| `E-S0002` | Undefined identifier |
| `E-S0003` | Invalid entry-point parameter count |
| `E-S0004` | Invalid entry-point parameter type |
| `E-S0005` | Unresolved include (warning; semantic check partial) |
| `E-S0006` | Shadowed declaration (optional warning) |

### 5.2 Type-checking codes (M04.2)

| Code | Meaning |
|---|---|
| `E-T0001` | Invalid variable type (void / pointer-to-void) |
| `E-T0002` | Incompatible types (initializer/assignment/argument/return) |
| `E-T0005` | Incorrect function argument count |
| `E-T0006` | Invalid arithmetic operand(s) |
| `E-T0007` | Constant integer overflow |
| `E-T0008` | Division/remainder by zero |
| `E-T0009` | Invalid conversion |
| `E-T0010` | Invalid pointer operation |
| `E-T0011` | Invalid display type |
| `E-T0012` | Return value in a void function |
| `E-T0013` | Missing return value |
| `E-T0014` | Missing return statement |
| `E-T0015` | Invalid/out-of-range literal |
| `E-T0016` | Callee is not a function |
| `E-T0017` | Function used as a value |
| `E-T0018` | Invalid assignment target |
| `E-T0019` | Invalid character value |

Semantic messages and notes are localized through
`compiler/semantic/src/messages.rs` using the same architecture as the
lexer/parser catalogs. M04.2 checks constants; M05 enforces runtime behavior.

### 5.2 Backend codes (M05)

| Code | Meaning |
|---|---|
| `E-C0001` | Unresolved include cannot be lowered |
| `E-C0002` | Native executable build has no entry point |
| `E-C0003` | Entry-point command-line arguments not supported yet |
| `E-C0004` | Array parameter not supported by the backend |
| `E-C0005` | Error/unsupported type reached code generation |
| `E-C0006` | Missing resolved symbol or callee |
| `E-C0007` | Prelude metadata/source initialization failure |
| `E-C0008` | Multiple entry points cannot be lowered |

### 5.2 Runtime codes (M05)

| Code | Meaning |
|---|---|
| `E-R0001` | Integer addition overflow |
| `E-R0002` | Integer subtraction overflow |
| `E-R0003` | Integer multiplication overflow |
| `E-R0004` | Integer division by zero |
| `E-R0005` | Integer remainder by zero |
| `E-R0006` | Signed minimum divided by `-1` |
| `E-R0007` | Signed minimum remainder by `-1` |
| `E-R0008` | Unary integer negation overflow |
| `E-R0009` | Out-of-range or non-finite explicit conversion |
| `E-R0010` | Array index out of bounds |
| `E-R0011` | Invalid simplified-loop step |
| `E-R0012` | Null pointer dereference |

Runtime messages are localized from the source language (`@lang fr/en`), carry
the original EC file/line, and terminate with status `1`. Null guards are
emitted for every dereference in debug and release builds; they are ordinary
runtime calls, not removable debug assertions. Native compiler
failures use the `E-R` namespace in the report/CLI but are not program traps.

### 5.3 Rendering

Plain text, no colors, CI friendly:

```text
error[E-L0001]: missing language directive: every source file must begin with `@lang fr;` or `@lang en;`
 --> examples/invalid.e:2:1
  |
2 | fonction principal() {
  | ^
```

Severities: `error`, `warning`, `note`. Notes are rendered as `= note:` lines.

Messages and notes are **localized** through a single message catalog
(`compiler/lexer/src/messages.rs` for the lexical stage):

- `@lang fr;` sources receive French messages and suggestions.
- `@lang en;` sources receive English messages and suggestions.
- Codes, severities and spans are identical in both modes.
- When the directive is missing or invalid, the diagnostic language is selected
  explicitly via `ec check <file> --diag-lang fr|en` (default English).

The diagnostic engine is never duplicated per language: only the message
catalog has translations. The parser and semantic catalogs follow the same
pattern.

### 5.4 Source decoding

Source files are decoded as UTF-8 before lexing. Invalid UTF-8 is a **source
error** (`E-L0004`), not an I/O error: the compiler explains the problem with a
byte offset, the CLI exits with status `1`, and the message follows the
explicit diagnostic locale (there is no directive to select a mode).

### 5.5 Recovery philosophy

- Report the problem, recover locally, continue.
- Never silently ignore invalid characters, unknown keywords or unsupported
  syntax.
- Recovery must not turn an invalid program into an accepted program: the
  compiler exits with a source-error status if any error diagnostic exists.
- Tests assert this invariant for malformed directives, unknown characters,
  invalid UTF-8 and unterminated literals/comments.

### 5.6 Lexer/parser contract for generic pointer types

The lexer emits `>>` as a single `ShiftRight` token. Nested pointer types such
as `Pointer<Pointer<integer>>` therefore require the **parser**, in type
position, to split a `ShiftRight` into two closing `>` tokens (adjusting spans).
This prevents ambiguity with shift operators and is part of the M03 parser
design (`OQ-16`). A lexer regression test locks the token contract.

### 5.7 Console output vs file writing

Per ADR-016, `afficher`/`display` is the only console-output statement.
`ecrire`/`write` are file operations and never print to the console. DO019
implements the approved boolean path helper; the parser parses it as a call and
the semantic HIR uses `FileWritePath`. Advanced file resources/reading remain
proposals. The parser AST still has `DisplayStmt`/`Stmt::Display` with no
dedicated file-write statement node.

The ELib Prelude is injected by the semantic analyzer into a dedicated prelude
scope (parent of the program scope), per ADR-018/019/020. User declarations
shadow Prelude names; both language names resolve to one canonical symbol.
Unresolved include directives produce warning `E-S0005` and `ec check` reports
the semantic result as partial.

### 5.8 Parser resource-safety guard

The recursive-descent parser enforces a combined nesting limit of **128**
levels across expressions, types and blocks. Exceeding it reports the localized
`E-P0110` diagnostic instead of exhausting the stack. Large shallow programs are
exercised separately; token and AST storage remain linear in input size.

## 6. Command-line interface (`ec`)

Implemented commands:

```bash
ec --version
ec --help
ec check <file> [--diag-lang fr|en]
ec build <file> [-o <output>] [--keep-c] [--debug|--release] [--diag-lang fr|en]
ec run <file> [--debug|--release] [--diag-lang fr|en]
ec translate <file> --to c [-o <output>] [--diag-lang fr|en]
```

Exit codes:

| Code | Meaning |
|---|---|
| `0` | Success |
| `1` | Source/backend/native-compiler error, or the executed program status |
| `2` | Usage, I/O, initialization or toolchain error |

`ec check` does not require an entry point. `ec build`/`ec run` require exactly
one no-argument entry point. `ec translate --to c` emits C17 and does not claim
French↔English source translation.

### Native tool invocation (implemented)

- `EC_CC`, then `CC`, may select a compiler executable; otherwise `cc`, `gcc`,
  `clang` (Unix) or `cl`, `clang`, `gcc`, `cc` (Windows) are probed.
- GCC/Clang use `-std=c17 -Wall -Wextra -Werror -pedantic -ffp-contract=off`
  plus `-O0 -g` or `-O2`.
- Microsoft `cl` uses `/std:c17 /W4 /WX /fp:precise` plus `/Od /Zi` or `/O2`.
- `std::process::Command` and argument arrays are used exclusively; no shell
  string is constructed and paths with spaces are passed as single arguments.
- Compiler stdout/stderr is captured and printed on failure.
- Native builds compile into a private `0700` staging directory beside the
  destination, verify a fresh non-empty executable (and executable bit on Unix),
  then publish with a backup/rollback rename. Existing destinations survive
  failed builds; success without a new artifact is rejected.
- Source protection rejects canonical/symlink/Unix-hard-link aliases of the
  input, directory destinations and generated-C/executable collisions.
- Generated C comments never contain user-controlled paths. String and `#line`
  encoding neutralizes all C17 trigraphs with fixed octal escapes and preserves
  embedded NUL, UTF-8, quotes, backslashes and control bytes.
- Toolchains are never downloaded or installed automatically. Auto-detected
  compilers must compile and run a small C17 probe; explicit `EC_CC`/`CC`
  overrides are trusted after the version probe.

## 7. Dependency policy

- The compiler uses only the Rust standard library through M02.
- New crates require an ADR, owner approval, licence review and security
  review.
- Rationale: supply-chain safety, reproducible educational builds, and code
  that students can read.

## 8. Build, test and CI

Local quality gates:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace
```

CI (`.github/workflows/ci.yml`) runs the same gates on Ubuntu, macOS and
Windows for pushes and pull requests to `main` and `develop`.

Workspace lints: `unsafe_code = "forbid"`, `missing_debug_implementations`,
`clippy::all` (denied in CI).

## 9. Testing strategy

| Level | Location | Status |
|---|---|---|
| Unit tests (lexer internals) | `compiler/lexer/src/lexer.rs` | Implemented |
| Keyword registry invariants | `compiler/lexer/src/keywords.rs` | Implemented |
| Diagnostics rendering / source mapping | `compiler/diagnostics/src/` | Implemented |
| Bilingual fixtures (token parity) | `compiler/lexer/tests/bilingual_parity.rs` | Implemented |
| CLI integration | `compiler/cli/tests/cli.rs` | Implemented |
| Parser unit tests + canonical AST checks | `compiler/parser/src/parser.rs` | Implemented |
| Parser bilingual fixtures (AST parity) | `compiler/parser/tests/bilingual_parity.rs` | Implemented |
| Nesting-depth and large-program parser stress tests | `compiler/parser/src/parser.rs` | Implemented |
| Semantic unit tests (symbols, scopes, resolution, signatures, types, arithmetic, conversions, calls, pointers, Prelude) | `compiler/semantic/src/tests.rs` | Implemented (M04.2) |
| Type-table tests | `compiler/types/src/lib.rs` | Implemented (M04.2) |
| Semantic CLI tests | `compiler/cli/tests/cli.rs` + `tests/semantic/fixtures/` | Implemented |
| Codegen unit tests (C output, types, strings, pointers, control flow, short-circuit guards, determinism, backend errors) | `compiler/codegen/src/tests.rs` | Implemented (M05/M06) |
| Native execution tests (FR/EN hello, arithmetic/Prelude, functions, pointers, UTF-8, conversions, runtime traps, spaces, failures, control flow, recursion, short-circuiting) | `compiler/cli/tests/native.rs` | Implemented (M05/M06) |
| ASan/UBSan script (builtin + portable arithmetic fallback, control flow) | `scripts/sanitizers.sh` + `tests/native/` | Implemented (M05/M06, Unix) |
| Fuzzing / regression suites | planned | M26 |

AST parity is asserted on the **canonical AST** (`Program::canonical`): source
spans and language mode are excluded, keywords become node kinds, and the entry
point is rendered as `main`. Parity fixtures must use the same identifiers in
both modes; translated variable names (`nom`/`name`) are a documentation
choice, not a structural difference.

Every compiler feature must have French and English positive and negative tests
plus expected diagnostics (Master Specification §17).

## 10. Security architecture notes

- No shell interpolation anywhere.
- Generated C must escape string literals and identifiers; never paste raw
  source into C identifiers or comments unescaped.
- Include paths and project paths are validated before file operations.
- Generated C escapes string bytes (octal for non-printable/non-ASCII), quotes,
  backslashes and source paths; user strings are never used as format strings.
- Generated identifiers are sanitized and symbol-ID-suffixed to avoid C
  keywords, library symbols and runtime-helper collisions.
- No credentials in the repository; CI has no secrets for this stage.


## DO018 reliability and metadata extensions

Collection allocation/reallocation now use recoverable internal cores with
failure classification; public memory wrappers retain their fatal registry
contracts. A transitive logical-range mutation effect extends the HIR validator
for indexed collection assignment. Memory and collection contracts are loaded
from validated `elib/*/module.toml` metadata at build time, and standard-module
resolution, bilingual names, descriptor type names and runtime capability
selection derive from the generated registry. See ADR-068–070.

## DO017 pipeline extensions

The pipeline remains one semantic project and one C17 translation unit. New
stages include centralized project-source validation, explicit module cycle and
depth states, separate header/implementation dependency graphs, public header
structure linking, restricted collection typing, extended memory operations and
a conservative transitive function-effect fixed point. The effect pass runs on
typed HIR after all function bodies and rechecks invalidation-sensitive
evaluation positions. Collection descriptors use per-element canonical
`DynamicArray<T>` type IDs but one native descriptor/runtime representation.
