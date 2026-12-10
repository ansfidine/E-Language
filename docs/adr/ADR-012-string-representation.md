# ADR-012: String representation — immutable UTF-8 for the initial release

- **Status:** **Proposed** — requires owner approval
- **Date:** 2026-12-10
- **Authority:** Development Order 002, §7
- **Supersedes:** —

## Context

`texte` / `string` is the biggest open type decision (`OQ-01`). C-style
NUL-terminated `char *` is familiar but invites overflow and cannot represent
embedded NUL; a length-carrying struct is safer but diverges from plain C
idioms. The initial release must freeze one representation before code
generation.

## Decision (proposed)

- Strings are **immutable UTF-8** in the initial release.
- Representation:

```c
typedef struct {
    const char *data;   /* UTF-8 bytes, not required to be NUL-terminated */
    size_t length;      /* number of bytes */
} EString;
```

- String literals are static and immutable.
- The byte sequence may contain U+0000 because length is explicit.
- Equality compares bytes and length.
- Concatenation and other operations return **new** values (ELib, later
  milestone); no in-place mutation of strings.
- C interoperability (e.g. producing NUL-terminated copies) is provided by
  explicit conversion functions in ELib later; the compiler does not implicitly
  pass `EString` to `char *` APIs.
- Indexing yields a byte or a character only after a dedicated decision
  (`OQ-18` character semantics); not part of the initial release.

## Consequences

- No buffer-overflow class from string length handling; length is O(1).
- A runtime struct must exist in generated C and in headers; ELib APIs use it.
- Embedded NUL is representable, unlike C strings.
- Explicit conversion is required when interoperating with C libraries.
- String formatting in `ecrire` remains `OQ-11`.

## Trade-offs and alternatives

| Alternative | Trade-off |
|---|---|
| NUL-terminated `char *` | Closest to C, but unsafe and cannot carry embedded NUL |
| Mutable `{ptr,len}` | Familiar builder-style APIs, but mutation complicates ownership |
| Owned/GC string | Hides memory management, contradicts the C-transition mission |
| String interning by default | Fast equality, but memory-lifetime complexity |

## Approval required

Approve immutable UTF-8 plus the `{data, length}` struct, or select a different
representation. Until approved, no `string` code generation or ELib string API
may be implemented.
