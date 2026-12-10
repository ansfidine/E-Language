# Project Status

**Version:** 0.0.1 (pre-alpha) · **Date:** 2026-12-10
**Branch of record for this work:** `feature/compiler-lexer` (foundation
corrections under Development Order 002)
**Reporting cycle:** M00 (governance) + M01 (specification drafts) + M02
compiler foundation (lexer, diagnostics, CLI skeleton) + Order 002 corrections
(identity, bilingual diagnostics, lexical audit, type-system ADRs).

## 1. Snapshot

| Area | Status | Evidence |
|---|---|---|
| Repository and governance | Done — pending review | README, LICENSE (GPL-3.0), CONTRIBUTING, CODE_OF_CONDUCT, SECURITY, CHANGELOG, CI |
| Project identity | Updated | E Language (primary), EC — Easy C (secondary), compiler `ec` |
| Rust workspace | Done | `cargo build --workspace` |
| Diagnostics infrastructure | Done, bilingual | `ec-diagnostics`, 10 unit tests |
| Bilingual lexer | Done (M02 scope) | `ec-lexer`, 67 unit tests + 3 parity tests |
| Bilingual diagnostics | Implemented (lexical stage) | Localized FR/EN messages, stable codes, explicit `--diag-lang` fallback |
| Lexer audit + regressions | Done | Hostile input, UTF-8, CRLF, Unicode, EOF, duplicate directives… |
| CLI (`ec`) | Skeleton done | `ec --version`, `--help`, `check`; 15 integration tests |
| Type-system decisions | ADR-010 … ADR-015 proposed | Awaiting owner approval |
| Parser / AST (M03) | In progress on `feature/compiler-parser` | See parser branch status |
| Semantics / types (M04) | Not started | — |
| C backend (M05) | Not started | — |
| Specification | Draft v0.1 | `docs/specification/` |
| ADRs | ADR-001 … ADR-015 | `docs/adr/` |

Quality gates — all passing locally at the foundation-corrections commit:

```text
cargo fmt --all -- --check                              PASS
cargo clippy --workspace --all-targets -- -D warnings   PASS
cargo test --workspace                                  95 tests PASS
cargo build --workspace                                 PASS
```

Test detail: 15 CLI integration, 10 diagnostics unit, 67 lexer unit, 3 bilingual
parity.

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
- ADR-001 … ADR-015 (ADR-009 revised; ADR-010…015 proposed).

### M02 — Compiler foundation (lexer portion)

- Language directive detection with bilingual diagnostics and recovery.
- Shared lexer with two keyword dictionaries (37 approved entries, parity
  enforced by tests).
- Tokens with byte spans; `SourceFile` line/column mapping (UTF-16-safe
  rendering for diagnostics; columns count characters).
- Comments, string/character literals with escapes, integers/floats,
  punctuation and the C-family operator symbols.
- Include directives (`#inclure` / `#include`) with malformed-path diagnostics.
- `ec check <file>` performing lexical analysis with exit codes 0/1/2.

### Development Order 002 corrections (foundation)

- **Identity:** primary name E Language, secondary name EC — Easy C, compiler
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
- **Keyword audit:** exactly 37 approved entries registered; proposed/deferred
  vocabulary remains unregistered and is test-enforced.

## 3. Environment (verified)

| Tool | Version / status |
|---|---|
| OS | macOS 27.0.1 (arm64) |
| Rust | rustc/cargo 1.100.1 (stable, installed via rustup during this cycle) |
| C compiler | Apple clang 21.0.0 (available for M05) |
| Git | 2.15.0 |
| GitHub CLI | 2.98.0, authenticated as `ansfidine` |
| Git identity | Ansfidine Youssouf `<ansfidine@hotmail.fr>` |

## 4. Open questions (require owner/architect decision)

No implementation may silently resolve an open question. Each entry names the
affected area.

**Order 002 status update:** OQ-01 → proposed ADR-012 · OQ-02 → proposed
ADR-010/011 · OQ-03/OQ-19 → ADR-009 revised for approval · OQ-09 → proposed
ADR-013/014/015 · OQ-16 → lexer contract + parser strategy · OQ-20 → lexical
stage resolved (parser/semantic stages follow). All remain pending owner
approval.

| ID | Question | Blocks |
|---|---|---|
| OQ-01 | `string`/`texte` representation: NUL-terminated `char*`, `{ptr,len}` struct, or hybrid? Ownership and literal mutability? | String type, codegen, ELib |
| OQ-02 | Numeric widths/signedness and overflow semantics for `entier`, `court`, `long`, `octet`; define or inherit C? | Codegen, constant folding |
| OQ-03 | Approve or amend ADR-009 lexical defaults (comments, escapes, char literals). | Lexical stability |
| OQ-04 | Missing-directive recovery: is English fallback acceptable for diagnostics, or should compilation stop at the directive? | Error recovery policy |
| OQ-05 | Textual logical operators `et/ou/non`, `and/or/not`: approve, or symbols only (`&&`, `\|\|`, `!`)? | Keywords, parser |
| OQ-06 | Untyped entry-point parameters `principal(argc, argv)`: approve the special case? | Parser, entry-point analysis |
| OQ-07 | `fixe`/`const` declaration grammar; const-correctness and const pointers. | Declarations, M06 |
| OQ-08 | `lire`/`read` statement syntax and semantics. | I/O statements |
| OQ-09 | Operator precedence table (C-like proposal) and literal typing/implicit conversions. | Expressions, M06 |
| OQ-10 | Integer literal formats (hex/binary/digit separators) and float exponent notation. | Lexer extensions |
| OQ-11 | `ecrire`/`write` output format: trailing newline, string vs numeric formatting, multiple operands? | I/O semantics |
| OQ-12 | Are top-level `definir` declarations allowed? (The §9 pointer example shows them; §6 wraps declarations in `principal`.) | Parser, semantic scopes |
| OQ-13 | Include path validation and search rules (relative to source? project roots? sandboxing?). | Include resolution, security |
| OQ-14 | Grammar for `structure`, `enumeration`, `union`, `alias`. | M09 |
| OQ-15 | Grammar for conditionals and loops. | M06–M07 |
| OQ-16 | Pointer details: arithmetic, comparisons, casts, void pointers, nested `Pointer<Pointer<T>>` parsing strategy (`<` disambiguation). | Parser, M10 |
| OQ-17 | `nul`/`null` typing and null-pointer rules. | Type checker |
| OQ-18 | Character semantics: byte, Unicode scalar, or UTF-8 code unit? | Literals, strings, strings indexing |
| OQ-19 | Confirm identifier rules: Unicode letters, case sensitivity, accent handling in French identifiers. | Lexer |
| OQ-20 | Bilingual diagnostics: when must messages be available in French and English? | UX, tooling |
| OQ-21 | Documentation language policy: English-only drafts now, bilingual later? | Docs workflow |
| OQ-22 | Approve memory intrinsic vocabulary (`MemoireAllouer`/`MemoryAllocate`, …) for Phase 4. | M10 |
| OQ-23 | Ecosystem names (EC, ELib, ELS, EDB, EPM, EF, E Studio, E Academy) are proposals; only "E Language" is confirmed. | Branding, docs |
| OQ-24 | Header (`.eh`) semantics: prototypes, include guards, separate compilation model. | M11 |
| OQ-25 | License expression: `GPL-3.0-only` (current) vs `GPL-3.0-or-later`. | Licensing metadata |
| OQ-26 | May declarations omit the initializer (`definir entier x;`)? Default initialization rules? | Parser, semantic |

## 5. Known limitations

- `ec check` performs lexical analysis only on this branch; parser output is
  developed on `feature/compiler-parser`.
- No semantic analyzer, type checker or C backend exists yet.
- Parser and semantic diagnostics will use the same localization architecture as
  the lexical stage, but only the lexical catalog exists today.
- The lexer recognises keyword tokens for later milestones (control flow,
  structures); the parser rejects them until their grammar is approved and
  implemented. Recognition does not imply support.
- Type widths, string representation, literal typing, conversions and operator
  precedence are **proposed** (ADR-010…015), not implemented.
- No standard library exists; `#inclure<lib.eh>` is lexed but not resolved.
- `.eo`/`.elib`/`.epkg` formats are documented as intended extensions only.

## 6. Recommended next actions

1. Owner/architect approval of the Order 002 corrections, ADR-009 and the
   proposal set ADR-010…015.
2. Review and merge `feature/compiler-lexer` into `develop` (PR open, no merge
   without approval).
3. Review M03 parser/AST work on `feature/compiler-parser` (stacked on the
   corrected foundation).
4. Decide the gating type questions (OQ-01, OQ-02, OQ-09) before M04/M05.
