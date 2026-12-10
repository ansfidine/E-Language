# ADR-009: Lexical conventions (comments, literals, identifiers, recovery)

- **Status:** **Proposed** — implementation defaults awaiting owner/architect
  approval
- **Date:** 2026-12-10
- **Authority:** Implementation proposal; not frozen by the Master
  Specification v1.0
- **Supersedes:** —

## Context

The Master Specification freezes the core syntax but does not specify comment
syntax, escape sequences, character literals, the exact identifier alphabet, or
error-recovery behaviour for a missing language directive. The lexer needed
concrete, testable defaults to exist at all. Per governance, missing decisions
must be documented and proposed rather than silently invented.

## Decision (proposed defaults, implemented)

1. **Comments** — C-style, familiar to the target audience:
   - `//` line comments to end of line.
   - `/* ... */` block comments; they do **not** nest.
   - Unterminated block comment: error `E-L0101`.
2. **String escapes** — `\n`, `\t`, `\r`, `\\`, `\"`, `\'`, `\0`.
   Unknown escapes are errors (`E-L0203`) and are kept best-effort in the
   literal for recovery.
3. **Character literals** — exactly one character between single quotes, same
   escape set. Errors: empty (`E-L0204`), more than one character (`E-L0205`),
   unterminated (`E-L0206`).
4. **Identifiers** — start with a Unicode alphabetic character or `_`;
   continue with alphanumeric characters or `_`. Identifiers are case-sensitive.
   Keywords are reserved per mode, lower-case except the approved capitalized
   pointer vocabulary.
5. **Encoding** — UTF-8; a leading BOM is ignored anywhere it appears.
6. **Directive** — exact spelling `@lang` (no space between `@` and `lang`),
   optional horizontal whitespace before the tag, tag `fr` or `en`, then `;`.
7. **Directive recovery** — a missing/malformed directive is an error. For
   recovery only, the lexer continues with the English dictionary so later
   diagnostics remain useful. A file without a valid directive is never
   accepted.
8. **Include path** — characters after `<` up to `>` on the same line, trimmed;
   empty paths are errors (`E-L0113`); missing `>` is `E-L0112`.
9. **Numbers (lexer level)** — decimal integer literals; floats require a digit
   after the dot. No hex/binary/separators/exponents yet (`OQ-10`).

## Consequences

- These behaviours are locked by tests; changing them later requires a
  superseding ADR and test updates.
- If the owner chooses a different comment style (e.g. `#` or `;`), the change
  is lexical-only and contained in the lexer.
- The English-fallback recovery policy must be confirmed (`OQ-04`); if rejected,
  the lexer should stop after the directive error.

## Alternatives considered

| Decision | Alternatives |
|---|---|
| Comments | `#` (Python-like) — rejected: collides with include directive; `;` — rejected: collides with statement terminator |
| Escapes | Full C set including `\xNN`/octal — deferred: unnecessary before string semantics are approved |
| Identifiers | ASCII-only — rejected: blocks natural French identifiers |
| Missing directive | Hard stop at first line — viable; kept as open question `OQ-04` |
