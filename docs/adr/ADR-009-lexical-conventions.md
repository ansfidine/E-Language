# ADR-009: Lexical conventions (comments, literals, identifiers, encoding, recovery)

- **Status:** **Approved** — lexical conventions accepted (Development Order 005;
  revised under Orders 002–004)
- **Date:** 2026-12-10
- **Authority:** Implementation proposal; awaiting owner/architect approval
- **Supersedes:** —

## Context

The Master Development Specification freezes the core syntax but does not
specify comment syntax, escape sequences, character literals, the exact
identifier alphabet, malformed-UTF-8 handling, or error-recovery behaviour when
the language directive is missing or invalid. The lexer needed concrete,
testable defaults. Per governance, missing decisions are documented and
proposed rather than silently invented.

## 1. Encoding

- Source files are **UTF-8**.
- A UTF-8 BOM is tolerated and ignored anywhere it appears.
- **Malformed UTF-8** is rejected explicitly with `E-L0004` (invalid byte
  sequence at a byte offset), a localized note, and exit status `1`. It is a
  source error, not an I/O error.
- Line endings may be LF or CRLF; CRLF does not affect line/column reporting.

## 2. Comments

C-style, familiar to the target audience:

- `//` line comments run to end of line.
- `/* ... */` block comments; they do **not** nest.
- An unterminated block comment is `E-L0101`.

## 3. Keywords and identifiers

- Keywords are **case-sensitive** and reserved in their mode only.
- Console display (`afficher`/`display`) and reserved file writing
  (`ecrire`/`write`) are distinct keyword entries (ADR-016); they are never
  aliases.
- Approved spellings are lower-case, except the pointer vocabulary
  (`Pointeur`, `PointeurAdresse`, `PointeurValeur`, `Pointer`,
  `PointerAddress`, `PointerValue`).
- Identifiers start with a Unicode alphabetic character or `_`; continue with
  Unicode alphanumeric characters or `_`.
- Identifiers and keywords are case-sensitive: `Fonction` is an identifier,
  `fonction` is a keyword.
- Accented identifiers are valid (`prénom`); keyword spellings are accent-free
  per the approved blueprint (`caractere`, `enumeration`, `defaut`).
- Keywords of the inactive mode are ordinary identifiers.

## 4. Literals

- Integer literals: decimal digits only; the lexer preserves raw text (range
  checking is a semantic decision, ADR-013).
- Floating literals: digits, `.`, digits; a dot must be followed by a digit.
- Strings: UTF-8, double-quoted; escapes `\n`, `\t`, `\r`, `\\`, `\"`, `\'`,
  `\0`. Unknown escapes are `E-L0203` with a localized list of supported
  escapes; the literal is kept best-effort for recovery.
- Characters: exactly one character between single quotes with the same escape
  set. Errors: empty (`E-L0204`), more than one character (`E-L0205`),
  unterminated (`E-L0206`).
- Unterminated strings are `E-L0201` (EOF) or `E-L0202` (end of line).

## 5. Directives

- The language directive is **mandatory** and must be the first token:
  `@lang fr;` or `@lang en;`.
- Exact spelling `@lang` (no space between `@` and `lang`); optional horizontal
  whitespace before the tag; tag exactly `fr` or `en`; then `;`.
- A missing directive is `E-L0001`; malformed is `E-L0002`; unsupported tag is
  `E-L0003`; a second/misplaced directive is `E-L0005`.
- An include directive is `#inclure<path>` in French mode and
  `#include<path>` in English mode. The path is the text up to `>` on the same
  line, trimmed; empty paths (`E-L0113`) and missing `>` (`E-L0112`) are errors.
  The inactive-mode keyword is `E-L0110`, never a silent alias.

## 6. Diagnostic language selection

- A valid directive selects the source language for diagnostics: French source
  → French messages; English source → English messages.
- When the directive is **missing or invalid**, the diagnostic language is
  selected **explicitly**: `ec check <file> --diag-lang fr|en` (default
  English for recovery). The compiler does not guess from content.
- **The fallback diagnostic language does not make a missing or invalid
  directive valid.** The source remains rejected (`E-L0001`/`E-L0002`/
  `E-L0003`) and the CLI exits with status 1 regardless of the locale used for
  the message.
- Codes, severities, spans and exit codes are identical across languages; only
  message text and notes are localized (single engine, one message catalog).

## 7. Error recovery and exit status

- Recovery reports the problem, continues locally, and never hides it.
- **No invalid source file may receive a successful exit status.** Any error
  diagnostic makes the CLI exit with `1`, including files that continue to
  tokenize after a recovery.
- Regression tests cover malformed directives, unknown characters, unterminated
  strings/comments/includes, invalid UTF-8, duplicate directives and hostile
  inputs.

## 8. Cross-stage contract: `>>` and nested pointer types

The lexer emits `>>` as one `ShiftRight` token. The parser, in **type
position**, splits it into two closing `>` tokens with adjusted spans so that
`Pointer<Pointer<integer>>` is unambiguous with shift operators. A lexer
regression test locks this contract; the parser tests cover nested pointer
types (M03).

## 9. Approval checklist

| Item | Default proposed | Status |
|---|---|---|
| UTF-8 source, BOM tolerated | Yes | Proposed |
| Malformed UTF-8 → `E-L0004` source error | Yes | Proposed |
| Comments `//` and non-nesting `/* */` | Yes | Proposed |
| Case-sensitive keywords/identifiers | Yes | Proposed |
| Unicode alphabetic identifiers | Yes | Proposed |
| Escape set `\n \t \r \\ \" \' \0` | Yes | Proposed |
| Mandatory `@lang` directive, exact forms | Yes | Proposed |
| Explicit diagnostic locale when directive invalid | `--diag-lang`, default `en` | Proposed |
| Recovery never yields exit status 0 | Enforced by tests | Proposed |
| `>>` split by parser in type position | Yes | Proposed |

**Requested decision:** approve this ADR (possibly with amendments) so the
lexical layer can be frozen before the parser and type system depend on it.

## Consequences

- These behaviours are locked by tests; changing them later requires a
  superseding ADR and test updates.
- If a different comment style is chosen, the change is contained in the lexer.
- If hard-stop recovery is preferred over English fallback, only the fallback
  policy and its tests change.

## Alternatives considered

| Decision | Alternatives |
|---|---|
| Comments | `#` (collides with include directive), `;` (collides with statements) |
| Escapes | Full C set including `\xNN`/octal — deferred until string semantics are approved |
| Identifiers | ASCII-only — rejected: blocks natural French identifiers |
| Malformed UTF-8 | Generic I/O error — rejected: unhelpful, wrong exit status |
| Missing directive | Hard stop — viable; kept as `OQ-04` for owner decision |
