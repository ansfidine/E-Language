# Project Status

**Version:** 0.0.1 (pre-alpha) · **Date:** 2026-12-10
**Branch of record for this work:** `feature/compiler-semantic` (M04.2 type
system, arithmetic and Prelude integration stacked on `feature/compiler-parser`)
**Reporting cycle:** M00 + M01 + M02 foundation + Order 002 corrections + M03
(parser/AST) + M03.1 (display/file-write separation, identity, math naming) +
M04.1 (semantic infrastructure, ELib/ADR-018) + M04.2 (types, arithmetic,
conversions, calls, Prelude, typed HIR).

## 1. Snapshot

| Area | Status | Evidence |
|---|---|---|
| Repository and governance | Done — pending review | README, LICENSE (GPL-3.0), CONTRIBUTING, CODE_OF_CONDUCT, SECURITY, CHANGELOG, CI |
| Project identity | Updated | **E Language** (primary), **EC (Easy C)** (secondary), compiler `ec` |
| Console output vs file writing | Separated (ADR-016) | `afficher`/`display` implemented; `ecrire`/`write` rejected with `E-P0109` |
| Library architecture | Approved (ADR-018/019) | Four layers, Prelude scope, metadata exports, include/native proposals |
| Rust workspace | Done | `cargo build --workspace` |
| Diagnostics infrastructure | Done, bilingual | `ec-diagnostics`, 10 unit tests |
| Bilingual lexer | Done (M02 scope, 39 keywords) | `ec-lexer`, 71 unit tests + 4 parity tests |
| Bilingual diagnostics | Implemented (lexical + parser + semantic/type stages) | Localized FR/EN messages, stable codes, explicit `--diag-lang` fallback |
| Lexer audit + regressions | Done | Hostile input, UTF-8, CRLF, Unicode, EOF, duplicate directives… |
| CLI (`ec`) | Lexical + syntax + semantic check | `ec --version`, `--help`, `check`; 26 integration tests |
| Parser / AST (M03, M03.1, M04.2) | **Implemented** | `ec-ast` + `ec-parser`; 31 unit tests + 5 bilingual AST parity tests; arithmetic/calls/conversions |
| Types / semantic (M04.1/M04.2) | **Implemented (supported subset)** | `ec-types` (5 tests) + `ec-semantic` (51 tests): semantic types, checked constants, conversions, calls, Prelude, typed HIR |
| Prelude | Integer subset integrated (metadata signatures; E source reference) | Five functions automatic in both modes; canonical bilingual aliases |
| C backend (M05) | Not started; plan ready | `docs/development/M05_CODEGEN_PLAN.md` |
| Specification | Draft v0.1 (implemented subset documented) | `docs/specification/` |
| ADRs | ADR-001 … ADR-020 | `docs/adr/` |
| Arithmetic / Prelude | Operators + named Prelude functions type-check; execution deferred | ADR-010/017/018/019; runtime checks M05 |

Quality gates — all passing locally at the M04.2 commit:

```text
cargo fmt --all -- --check                              PASS
cargo clippy --workspace --all-targets -- -D warnings   PASS
cargo test --workspace                                  203 tests PASS
cargo build --workspace                                 PASS
```

Test detail: 26 CLI integration, 10 diagnostics unit, 71 lexer unit, 4 lexer
parity, 31 parser unit, 5 parser bilingual parity, 51 semantic unit, 5 type-table
unit.

## 2. Delivered in this cycle

### M00 — Project foundation

- GPL-3.0 repository initialized with the official structure.
- Governance documents and conventional commit/branch workflow.
- Rust workspace with three crates and workspace-level lints
  (`unsafe_code = "forbid"`).
- CI workflow: fmt, clippy, test and build on Ubuntu, macOS and Windows.

### M01 — Specification drafts

- `LANGUAGE_SPEC.md` v0.1 draft (approved subset, explicit PENDING markers).
- `KEYWORDS.md` with Approved / Proposed / Deferred vocabulary.
- `GRAMMAR.ebnf` (approved rules; PENDING sections marked).
- `TYPE_SYSTEM.md`, `POINTERS.md`, `BILINGUAL_RULES.md`.
- `COMPILER_ARCHITECTURE.md`, this status document, `ROADMAP.md`.
- ADR-001 … ADR-018 (ADR-009 revised; ADR-010…015 proposed; ADR-016…018
  added later).

### M02 — Compiler foundation (lexer portion)

- Language directive detection with bilingual diagnostics and recovery.
- Shared lexer with two keyword dictionaries (38 at M03.1, 39 after the M04.2
  conversion keyword; parity enforced by tests).
- Tokens with byte spans; `SourceFile` line/column mapping (UTF-16-safe
  rendering for diagnostics; columns count characters).
- Comments, string/character literals with escapes, integers/floats,
  punctuation and the C-family operator symbols.
- Include directives (`#inclure` / `#include`) with malformed-path diagnostics.
- `ec check <file>` performing lexical analysis with exit codes 0/1/2.

### Development Order 002 corrections (foundation)

- **Identity:** primary name E Language, secondary name EC (Easy C), compiler
  command `ec`; README, docs and repository description updated.
- **Entry-point convention:** official examples use `argumentC` / `argumentV`
  (documentation conventions, not keywords).
- **Bilingual diagnostics:** one engine, stable codes, localized FR/EN messages
  and suggestions; source mode selects the locale; `--diag-lang fr|en` selects
  it explicitly when the directive is missing/invalid. Identical spans,
  severities and exit codes in both modes.
- **UTF-8 handling:** malformed input is a source error (`E-L0004`, exit 1),
  not an I/O error.
- **Lexer audit:** regression coverage for panics, hostile input, numeric
  literal size, unterminated strings/comments/includes, duplicate directives,
  keyword case/accents, Unicode positions, CRLF, EOF, recovery, nested pointer
  closers (`>>` contract) and memory-linear behaviour.
- **ADR-009 revised** for approval; **ADR-010…015** added as proposed
  type-system defaults (integers/overflow, floats, strings, literal typing,
  conversions, evaluation order/precedence).
- **Keyword audit:** 37 approved entries registered at the time (38 after
  M03.1); proposed/deferred vocabulary remains unregistered and test-enforced.

### M03 — Parser and AST

- **`ec-ast`:** shared AST for programs, includes, functions/entry points,
  parameters (including arrays), types (including nested pointers), blocks,
  definitions, assignments, output/return statements and expressions; every
  node carries source spans; `Program::canonical` renders a span-free,
  language-free form for parity tests.
- **`ec-parser`:** recursive-descent parser with syntax error recovery,
  localized FR/EN diagnostics under stable `E-P` codes, explicit rejection of
  every unsupported feature, and the `>>` type-close split for nested pointer
  types.
- **Bilingual AST parity:** French and English fixtures produce identical
  canonical ASTs; invalid pairs produce equivalent diagnostic codes.
- **CLI:** `ec check` now performs lexical **and syntax** validation; it still
  does not claim semantic validation (M04 not implemented).

### M03.1 — Language syntax refinement and architectural consolidation

- **Repository synchronization:** merged the architect's direct `main` README
  commits (`42b811d`, `a72e5c5`) into the lexer and parser branches without
  rewriting history; the merged README keeps the latest identity and examples.
- **Identity:** primary name **E Language**, secondary name **EC (Easy C)**,
  compiler `ec`; README heading and repository description synchronized.
- **Console output vs file writing (ADR-016):** `afficher`/`display` now own
  console output; `ecrire`/`write` are reserved for future file writing and are
  rejected explicitly with `E-P0109`. Token kinds, registry, AST
  (`DisplayStmt`/`Stmt::Display`), canonical AST (`(display ...)`), parser,
  examples and fixtures updated. No silent console fallback.
- **Mathematical naming (ADR-017):** approved `addition`, `soustraction`/
  `subtraction`, `multiplication`, `division`, `modulo`; superseded verb names
  are not registered. Traditional operators remain specified. No arithmetic
  implementation yet; reference programs stored under `examples/reference/`.
- **ADR revisions:** ADR-009 clarified (fallback locale never validates a
  directive); ADR-010 overflow model reopened (checked arithmetic recommended);
  ADR-011 special values/division by zero defined; ADR-012 ownership/lifetime
  clarifications; ADR-013 defaults and integer-boundary rules; ADR-014 proposed
  `convertir`/`convert` syntax (not approved); ADR-015 C-lowering requirements.
- **Reliability:** parser nesting guard (`E-P0110`, limit 128 across
  expressions/types/blocks) with deep-nesting and large shallow-program tests.
- **Keyword audit:** registry 38 at M03.1 (39 after the M04.2 conversion
  keyword); proposed/deferred vocabulary remains unregistered and test-enforced.

### M04.1 — Semantic infrastructure

- **`ec-types`:** stable `TypeId`, `TypeTable`, `TypeSlot::PendingSyntax`; every
  written type occurrence receives an ID while semantic type kinds stay gated.
- **`ec-semantic`:** symbol table with stable `SymbolId`/`ScopeId`, program /
  function / block scopes, symbol categories, declaration spans and type IDs;
  duplicate declaration detection per scope; identifier resolution through
  parent scopes; undefined identifier diagnostics; entry-point and function
  signature validation; resolved HIR with symbol/scope/type IDs and expression
  categories; localized semantic diagnostics (`E-S0001`–`E-S0004`).
- **CLI:** `ec check` runs lexer → parser → semantic analysis and reports
  "no lexical, syntax or symbol-resolution errors" (it does not claim type
  checking).
- **Entry-point validation:** zero parameters, `vide`/`void`, or exactly two
  parameters with `entier`/`integer` and `texte`/`string[]` types; invalid counts
  and types produce localized diagnostics. `argumentC`/`argumentV` remain
  conventions, not keywords.
- **Preserved:** pointer syntax, nested pointers, display, file-writing
  rejection, parser nesting guard and all existing tests.
- **Deferred (documented):** shadowing policy (currently allowed), missing-entry
  requirement for library-style files (currently allowed), include/module
  resolution, type checking (M04.2), ELib Prelude and arithmetic.
- **Architecture:** ADR-017 revised (Prelude primary, no intrinsic-first
  arithmetic); ADR-018 created; ELib, include-resolution and approval-package
  documents added; Hello World and arithmetic references are header-free.
- **Reliability:** deterministic symbol/type IDs, large symbol-table test,
  parser nesting guard retained; fuzz/limits remain future work.

### M04.2 — Type system, arithmetic and compiler integration

- **Primitive types:** byte/short/integer/long (fixed widths), decimal/double
  (IEEE-754), boolean, Unicode-scalar character, immutable UTF-8 string with
  explicit length, void, typed pointers; canonical type IDs and interned pointer
  structural identity.
- **Typed HIR:** resolved symbols, semantic types, literal values, binary/unary
  operations, calls, explicit/implicit conversions, pointer operations,
  assignment targets, display/return expressions and spans.
- **Arithmetic:** C17 precedence for `+ - * / %` with unary `+ -`; checked
  constant overflow, division/remainder by zero, `INT_MIN / -1`, unary overflow;
  integer division truncates toward zero; runtime checks deferred to M05.
- **Literals:** context-sensitive typing, range validation, minimum-value unary
  folding; floats default to double, integer literals default to integer.
- **Conversions:** value-preserving implicit widening only; explicit
  `convertir<T>`/`convert<T>` with truncation and range/NaN/infinity checks;
  boolean/pointer conversions rejected.
- **Functions:** calls with argument count/type validation, return-type checks,
  forward references, recursion, duplicate detection; missing-return checks for
  the supported subset.
- **Prelude:** integer arithmetic functions injected into a dedicated prelude
  scope through metadata (ADR-019); both language names map to one canonical
  symbol; local declarations shadow Prelude names; source reference validated.
- **Pointers:** address-of variable/parameter, typed pointer construction,
  writable dereference, nested pointers, incompatible assignment and temporary
  address rejection.
- **Diagnostics:** localized `E-S`/`E-T` codes for types, literals, arithmetic,
  conversions, calls, returns, pointers and display; unresolved includes are
  explicit warnings with a partial-check CLI message.
- **Tests:** 203 total; new suites cover boundaries, constant overflow,
  conversions, functions, Prelude, pointers, display, strings/characters,
  localization and determinism.
- **M05 preparation:** C17 backend plan documented (lowering, checked runtime,
  dependencies, toolchain, bootstrap, testing, non-goals).

## 3. Environment (verified)

| Tool | Version / status |
|---|---|
| OS | macOS 27.0.1 (arm64) |
| Rust | rustc/cargo 1.100.1 (stable, installed via rustup during this cycle) |
| C compiler | Apple clang 21.0.0 (available for M05) |
| Git | 2.15.0 — **outdated**; upgrade recommended, no system changes made |
| GitHub CLI | 2.98.0, authenticated as `ansfidine` |
| Git identity | Ansfidine Youssouf `<ansfidine@hotmail.fr>` |

**Git upgrade path (recommendation only, not executed):** install a current Git
via Homebrew (`brew install git` and ensure it precedes `/usr/bin` on `PATH`) or
update Xcode Command Line Tools. A modern Git provides `git switch`,
`git restore`, `init -b`, `branch --show-current`, worktrees and safer branch
protection workflows. No system-wide change was made under this order.

## 4. Open questions (require owner/architect decision)

No implementation may silently resolve an open question. Each entry names the
affected area.

**Order 005 status update:** OQ-01 → ADR-012 approved (literal-only scope;
dynamic ownership pending) · OQ-02 → ADR-010/011 approved and implemented
(fixed widths, checked constants; runtime M05) · OQ-03/OQ-19 → ADR-009 approved ·
OQ-09/OQ-18 → ADR-013/014/015 approved and implemented (Unicode scalar
characters) · OQ-20 → lexical/parser/semantic localized diagnostics resolved ·
OQ-28 → integer Prelude/type checking implemented; overloads/C lowering pending ·
OQ-29 → minimal metadata + Prelude scope implemented; bootstrap pending.
Remaining OQs stay open.

| ID | Question | Blocks |
|---|---|---|
| OQ-01 | `string`/`texte` representation: approved immutable UTF-8 with explicit length; dynamic ownership/lifetime pending. | Dynamic strings, codegen |
| OQ-02 | Numeric widths/overflow: approved fixed widths + checked constants; runtime checks pending M05. | Runtime codegen |
| OQ-03 | Approve or amend ADR-009 lexical defaults (comments, escapes, char literals). | Lexical stability |
| OQ-04 | Missing-directive recovery: is English fallback acceptable for diagnostics, or should compilation stop at the directive? | Error recovery policy |
| OQ-05 | Textual logical operators `et/ou/non`, `and/or/not`: approve, or symbols only (`&&`, `\|\|`, `!`)? | Keywords, parser |
| OQ-06 | Untyped entry-point parameters `principal(argc, argv)`: approve the special case? | Parser, entry-point analysis |
| OQ-07 | `fixe`/`const` declaration grammar; const-correctness and const pointers. | Declarations, M06 |
| OQ-08 | `lire`/`read` statement syntax and semantics. | I/O statements |
| OQ-09 | Operator precedence/literal typing/conversions: approved and implemented for arithmetic; comparison/logical operators remain unsupported. | Future operators |
| OQ-10 | Integer literal formats (hex/binary/digit separators) and float exponent notation. | Lexer extensions |
| OQ-11 | `afficher`/`display` output format: trailing newline, string vs numeric formatting, multiple operands? | Display semantics |
| OQ-12 | Are top-level `definir` declarations allowed? (The §9 pointer example shows them; §6 wraps declarations in `principal`.) | Parser, semantic scopes |
| OQ-13 | Include path validation and search rules; angle vs quoted forms, cycles, visibility, path traversal (`docs/architecture/INCLUDE_RESOLUTION.md`). | Include resolution, security |
| OQ-14 | Grammar for `structure`, `enumeration`, `union`, `alias`. | M09 |
| OQ-15 | Grammar for conditionals and loops. | M06–M07 |
| OQ-16 | Pointer details: arithmetic, comparisons, casts, void pointers, nested `Pointer<Pointer<T>>` parsing strategy (`<` disambiguation). | Parser, M10 |
| OQ-17 | `nul`/`null` typing and null-pointer rules. | Type checker |
| OQ-18 | Character semantics: approved Unicode scalar value; implemented for literals/conversions. | Pending string indexing only |
| OQ-19 | Confirm identifier rules: Unicode letters, case sensitivity, accent handling in French identifiers. | Lexer |
| OQ-20 | Bilingual diagnostics: when must messages be available in French and English? | UX, tooling |
| OQ-21 | Documentation language policy: English-only drafts now, bilingual later? | Docs workflow |
| OQ-22 | Approve memory intrinsic vocabulary (`MemoireAllouer`/`MemoryAllocate`, …) for Phase 4. | M10 |
| OQ-23 | **E Language** and **EC (Easy C)** are confirmed; component names (ELib, ELS, EDB, EPM, EF, E Studio, E Academy) remain proposals. | Branding, docs |
| OQ-24 | Header (`.eh`) semantics: prototypes, include guards, separate compilation model. | M11 |
| OQ-25 | License expression: `GPL-3.0-only` (current) vs `GPL-3.0-or-later`. | Licensing metadata |
| OQ-26 | May declarations omit the initializer (`definir entier x;`)? Default initialization rules? | Parser, semantic |
| OQ-27 | File writing semantics for `ecrire`/`write`: creation, overwrite/append, handles, encoding, resource management, errors, closing, return values. | File I/O milestone |
| OQ-28 | Arithmetic semantics: integer Prelude and type checking implemented; overloads, division/modulo details and C lowering pending. | M05/overloads |
| OQ-29 | ELib Prelude bootstrap procedure and bilingual export metadata format: minimal signatures/aliases implemented; source bootstrap pending M05. | Prelude/codegen |
| OQ-30 | Include/module resolution, build-file selection, path security, native dependency manifest and FFI boundary. | Library/build milestone |

## 5. Known limitations

- `ec check` performs lexical, syntax and semantic/type checking for the
  supported subset. Runtime overflow checks and C code generation are **not
  implemented** (M05).
- Type checking covers primitives, pointers, arithmetic, conversions, literals,
  function calls, returns, display and the integer Prelude. Unsupported features
  are explicit parser rejections: control flow (`E-P0101`), structures
  (`E-P0102`), constants (`E-P0103`), read (`E-P0104`), null (`E-P0105`),
  comparison/logical/bitwise operators (`E-P0106`), top-level declarations
  (`E-P0108`), file writing (`E-P0109`) and nesting beyond the guard (`E-P0110`).
- Arithmetic is type-checked and constant-checked, but not executed. Runtime
  overflow/division checks belong to M05. The Prelude is integrated as metadata
  signatures and a validated E source reference; no native Prelude code exists.
- Strings support literals, initialization, assignment compatibility and display
  validation; dynamic allocation/ownership/lifetime rules remain pending
  (ADR-012). No concatenation, indexing or mutation.
- Shadowing is allowed; the optional warning is available but off by default.
  `ec check` does not require an entry point; executable/build policy is M05.
- Unresolved includes are warnings (`E-S0005`) and `ec check` reports a partial
  semantic result. Include/module resolution is not implemented; `lib.eh` is not
  required for basic programs.
- Pointer arithmetic, comparisons, casts, void pointers, null pointers and
  dynamic allocation are not approved/implemented.
- The parser has a 128-level nesting guard; semantic tests cover large tables and
  deterministic analysis. Resource-exhaustion safety is not formally proven;
  fuzzing and memory-limit harnesses remain future work.
- ELib is a reference Prelude source plus architecture/metadata proposals; no
  standard library modules, packages or FFI exist yet.
- `.eo`/`.elib`/`.epkg` formats are documented as intended extensions only.

## 6. Recommended next actions

1. Owner/architect review and approval of the M04.2 evidence, ADR-019/020 and the
   finalized ADR-009…018 statuses.
2. Review and merge the three stacked PRs (lexer foundation, parser/M03.1,
   semantic/M04.2) in order; no merge without approval.
3. Review `docs/development/M05_CODEGEN_PLAN.md` and issue the M05 development
   order; no code generation before that approval.
4. Resolve remaining gated items: dynamic strings (OQ-01), null (OQ-17), include
   resolution (OQ-13/30), file I/O (OQ-27), Prelude bootstrap/FFI (OQ-29/30),
   arithmetic overloads (OQ-28), and remaining grammar decisions.
5. Recommend upgrading the local Git (2.15) via Homebrew or Xcode CLT; no
   unauthorized system change was made.
