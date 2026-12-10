# ADR-022: Generated C string, comment and source-mapping escaping

- **Status:** **Approved and implemented** — Development Order 007 §2–§3
- **Date:** 2026-12-11
- **Related:** ADR-012, ADR-021

## Context

The M05 C emitter preserved printable ASCII directly. C17 still recognizes
trigraph sequences (`??=`, `??/`, `??'`, `??(`, `??)`, `??!`, `??<`, `??>`,
`??-`) when enabled, so a user string containing `??=` could change meaning
after C preprocessing. User-controlled source paths were also embedded in
generated comments, where a path containing `*/` could terminate a comment.

## Decision

### String bytes and source-location strings

- Every question mark is emitted as the fixed three-digit octal escape `\077`.
  This preserves the original byte and makes all nine trigraph sequences inert.
- `"` and `\` are escaped; common control characters use standard escapes;
  other control bytes and non-ASCII UTF-8 bytes use fixed three-digit octal
  escapes.
- Octal escapes are always exactly three digits, so a following digit can never
  extend the escape.
- Embedded NUL is emitted as `\000` and the explicit `ec_string.length` remains
  authoritative.
- The same encoder is used for string literals, `#line` filenames and runtime
  source-location strings.

### Comments

- User-controlled paths are not placed in generated C comments.
  Source mapping is retained through escaped `#line` directives and runtime
  source-location strings.
- Function-name comments use a conservative ASCII comment charset
  (`A-Z`, `a-z`, `0-9`, `_`, space); every other character becomes `_`.
- Generated C remains ASCII-clean for compilers using non-UTF-8 host code pages
  (for example MSVC C4819).

## Consequences

- String output preserves original UTF-8 bytes, quotes, backslashes, question
  marks, control characters and embedded NUL.
- Trigraph interpretation cannot alter program semantics.
- A path can no longer terminate or reopen a generated comment.
- `#line` filenames remain fully escaped and usable for diagnostics.
- Unit tests cover all nine trigraphs, embedded NUL, quotes, backslashes,
  non-ASCII text, and unusual paths; native tests execute the same bytes.
