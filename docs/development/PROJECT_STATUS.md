# Project Status

**Version:** 0.0.1 (pre-alpha) · **Date:** 2026-12-10
**Branch of record for this work:** `feature/compiler-lexer`
**Reporting cycle:** M00 (governance) + M01 (specification drafts) + initial
M02 compiler foundation (lexer, diagnostics, CLI skeleton).

## 1. Snapshot

| Area | Status | Evidence |
|---|---|---|
| Repository and governance | Done — pending review | README, LICENSE (GPL-3.0), CONTRIBUTING, CODE_OF_CONDUCT, SECURITY, CHANGELOG, CI |
| Rust workspace | Done | `cargo build --workspace` |
| Diagnostics infrastructure | Done | `ec-diagnostics`, 8 unit tests |
| Bilingual lexer | Done (M02 scope) | `ec-lexer`, 40 unit tests + 3 parity tests |
| CLI (`ec`) | Skeleton done | `ec --version`, `--help`, `check`; 8 integration tests |
| Parser / AST (M03) | Not started | — |
| Semantics / types (M04) | Not started | — |
| C backend (M05) | Not started | — |
| Specification | Draft v0.1 | `docs/specification/` |
| ADRs | ADR-001 … ADR-009 | `docs/adr/` |

Quality gates — all passing locally:

```text
cargo fmt --all -- --check                              PASS
cargo clippy --workspace --all-targets -- -D warnings   PASS
cargo test --workspace                                  59 tests PASS
cargo build --workspace                                 PASS
```

Test detail: 8 CLI integration, 8 diagnostics unit, 40 lexer unit, 3 bilingual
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
- ADR-001 … ADR-009.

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

- `ec check` performs lexical analysis only; parse errors are not reported yet.
- No parser, semantic analyzer, type checker or C backend exists.
- Diagnostics messages are English-only (`OQ-20`).
- The lexer recognises keyword tokens for later milestones (control flow,
  structures); the parser will reject them until their grammar is approved and
  implemented. Recognition does not imply support.
- The string type, numeric widths and operator precedence are explicitly not
  implemented (PENDING decisions).
- No standard library exists; `#inclure<lib.eh>` is lexed but not resolved.
- `.eo`/`.elib`/`.epkg` formats are documented as intended extensions only.

## 6. Recommended next actions

1. Owner/architect review of the draft specification and the open questions
   (especially OQ-01, OQ-02, OQ-09 — they gate code generation).
2. Approve/amend ADR-009 so the lexical layer can be frozen before the parser
   depends on it.
3. Approve the M00–M02 foundation and merge `feature/compiler-lexer` into
   `develop`.
4. Start M03 (parser + AST) with French/English parity fixtures reused from the
   lexer milestone.
