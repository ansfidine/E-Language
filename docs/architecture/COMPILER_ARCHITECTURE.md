# Compiler Architecture — v0.1

**Status:** Describes the implemented foundation (M00–M02 partial) and the
approved architecture for the remaining stages.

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
[5] Type checker + typed HIR                     ── implemented (M04.2)
   │
   ▼
[6] C17 code generator                           ── planned M05
   │
   ▼
[7] GCC / Clang invocation                       ── planned M05
   │
   ▼
[8] Linker → native executable                   ── planned M05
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
| `compiler/cli` | `ec-cli` (binary `ec`) | Command-line interface | Lexical + syntax + symbol resolution |
| `compiler/codegen` | planned | C17 backend | M05 |
| `elib/` | planned | ELib Prelude and standard library | After M05/arithmetic approval |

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
| `HirProgram` / `HirFunction` / `HirExpr` | `ec-semantic` | Fully typed HIR: resolved symbols/types, operators, calls, conversions, pointer ops, spans |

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
| `E-C` | Code generation | `E-C0001` (reserved) |
| `E-R` | Runtime / linking | `E-R0001` (reserved) |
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
| `E-P0105` | Boolean/null literal not supported yet |
| `E-P0106` | Binary operator not supported yet (precedence pending) |
| `E-P0107` | Reserved (floating-point literals are now supported) |
| `E-P0108` | Top-level declaration not supported (OQ-12) |
| `E-P0109` | File writing (`ecrire`/`write`) not supported yet (ADR-016) |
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
lexer/parser catalogs. Runtime overflow checks are M05; M04.2 checks constants.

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
`ecrire`/`write` are reserved for future file writing and are rejected with
`E-P0109`; they must never print to the console. The parser AST has
`DisplayStmt`/`Stmt::Display`; no file-writing AST node exists until the file I/O
grammar is approved.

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

Current commands:

```bash
ec --version        # print version
ec --help           # usage
ec check <file> [--diag-lang fr|en]
                    # lexical, syntax and semantic check (types, arithmetic, calls, pointers)
```

Exit codes:

| Code | Meaning |
|---|---|
| `0` | Success |
| `1` | Source errors (diagnostics with severity `error`) |
| `2` | Usage or I/O error |

Planned commands (Master Specification §15, not yet implemented): `ec build`,
`ec run`, `ec translate --to c|fr|en`, `ec format`, `ec test`, build flags
(`-o`, `--keep-c`, `--release`, `--debug`).

### External tool invocation policy

When the C backend lands:

- Invoke `cc`/`gcc`/`clang` with `std::process::Command` and argument arrays.
- Never build shell command strings; never interpolate user-controlled paths
  into a shell.
- Report the exact command line in verbose mode.
- Treat compiler/toolchain failures as `E-R` diagnostics with captured stderr.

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
| Semantic/codegen tests | planned `tests/` subdirectories | M04.2+ |
| Golden C output + native execution | planned | M05+ |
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
- No credentials in the repository; CI has no secrets for this stage.
