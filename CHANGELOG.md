# Changelog

All notable changes to the E Language project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and the project follows [Semantic Versioning](https://semver.org/) for releases.
Milestone numbers refer to the Master Development Specification v1.0.

## [Unreleased]

### Added

- **M00 — Governance bootstrap**: README, GPL-3.0 license, contributing guide,
  code of conduct, security policy, changelog, `.gitignore`, CI workflow,
  Rust workspace, architecture decision records.
- **M01 — Specification drafts**: language specification v0.1 (draft), bilingual
  keyword blueprint, EBNF grammar, type system notes, pointer specification,
  bilingual parity rules, compiler architecture, roadmap and project status.
- **M02 — Compiler foundation (partial)**: `ec-diagnostics` (spans, source
  files, diagnostic rendering) and `ec-lexer` (bilingual lexer, keyword
  registry, language directive detection, include directives, literal and
  comment handling, lexical diagnostics with stable codes).
- **CLI skeleton**: `ec --version`, `ec --help`, `ec check <file>` with
  documented exit codes.
- **Tests**: French/English token parity fixtures, unit tests for directives,
  comments, literals, includes, error recovery and source positions, and CLI
  integration tests.
- **M03 — Parser and AST**: `ec-ast` shared AST and canonical bilingual
  rendering; `ec-parser` recursive-descent parser with error recovery, localized
  syntax diagnostics (`E-P` codes), pointer types/intrinsics, nested-pointer
  `>>` splitting, and bilingual AST-parity fixtures. `ec check` now validates
  lexical and syntax layers.
- **M03.1 — Language syntax refinement (Order 003)**: console output and file
  writing separated (`afficher`/`display` vs reserved `ecrire`/`write`,
  ADR-016); EC (Easy C) identity synchronized; approved mathematical function
  naming documented (ADR-017); ADR-009…015 revised; parser nesting guard
  (`E-P0110`); future arithmetic reference programs added; M04 semantic plan.

### Changed (M03.1)

- Console output now uses `afficher` / `display`. `ecrire` / `write` are
  reserved for file writing and rejected with `E-P0109` until file I/O is
  specified; they are no longer console aliases.
- Keyword registry updated from 37 to **38** entries (display added; file
  writing retained as a distinct token).
- AST `WriteStmt` / `Stmt::Write` replaced by `DisplayStmt` / `Stmt::Display`;
  canonical AST renders `(display ...)`.
- Examples and fixtures migrated to display; new future-reference arithmetic
  programs live under `examples/reference/` and are explicitly not
  parser-supported.
- README identity updated to **E Language — EC (Easy C)**, reconciling the
  architect's direct `main` commits without history rewrite.

### Fixed (M03.1)

- Parser stack-safety: combined nesting limit of 128 across expressions, types
  and blocks reports localized `E-P0110` instead of risking stack exhaustion;
  deep-nesting and large shallow-program tests added.
- Keyword-collision audit: the new `display` keyword forced renaming a test
  function previously named `display`, demonstrating the reserved-word effect.

### Changed (Development Order 002)

- Project identity: primary name **E Language**, secondary name **EC (Easy C)**,
  compiler command `ec`.
- Official entry-point examples use `argumentC` / `argumentV` (documentation
  conventions, not keywords).
- ADR-009 revised for approval; ADR-010 … ADR-015 proposed for integer widths
  and overflow, floating point, immutable UTF-8 strings, literal typing,
  conversions, and evaluation order/precedence.
- Lexical diagnostics are now bilingual: one engine, stable codes, localized
  French/English messages and suggestions, identical spans and exit codes.
  `ec check --diag-lang fr|en` selects the diagnostic language explicitly when
  the `@lang` directive is missing or invalid.
- Malformed UTF-8 is a source error (`E-L0004`, exit status 1), not an I/O
  error.
- Keyword audit: 37 approved entries registered at the time (38 after M03.1); proposed and deferred
  vocabulary remains unregistered and test-enforced.

### Fixed (lexer audit)

- Regression coverage for hostile inputs, huge integer literals, unterminated
  strings/comments/includes, escape-at-EOF, duplicate directives, keyword case
  and accents, Unicode/CRLF positions, empty files and recovery.
- Documented and tested the `>>` lexer contract for nested pointer types
  (`Pointer<Pointer<integer>>`), to be split by the parser in type position.

### Notes

- Lexical analysis, bilingual diagnostics, parser/AST and the CLI lexical +
  syntax check are implemented; semantic analysis and C generation are planned
  (M04–M05).
- Unsupported syntax is rejected explicitly with `E-P` diagnostics; recognition
  of a keyword does not imply support.
- ADR-009 and the ADR-010…015 type-system proposals await owner approval; no
  proposed semantics are implemented as frozen behaviour.
- Parser and semantic diagnostics reuse the same localization architecture as
  the lexical stage (semantic messages arrive with M04).
