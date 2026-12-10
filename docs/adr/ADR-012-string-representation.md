# ADR-012: String representation — immutable UTF-8 for the initial release

- **Status:** **Approved** — immutable UTF-8 with explicit length (Development
  Order 005); dynamic ownership details remain deferred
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

## Clarifications recorded at approval

### Ownership and lifetime

- `EString` is an immutable value type: assignment copies the `{data, length}`
  struct, not the bytes. Sharing the bytes is safe because strings are
  immutable.
- String **literals** are stored statically for the lifetime of the program.
- Strings produced at runtime (concatenation, conversion) are allocated by the
  future ELib/runtime; the allocation and deallocation strategy is **not yet
  specified** and must not be invented by the implementation.
- No garbage collector is introduced. Any automatic reclamation strategy
  requires a separate approved ADR.
- `data` may contain embedded U+0000; `length` is the authoritative byte count.
- `length` is a **byte** count. Character counts and indexing depend on the
  unresolved character semantics (OQ-18).
- C interoperability requires explicit conversion functions (for example, a
  NUL-terminated copy); implicit conversion to `char *` is forbidden.
- Future mutable strings, builders or owned buffers are deferred to a separate
  ADR; the initial type stays immutable.
- Lifetime and ownership of runtime-allocated strings (when to free, who frees)
  are open questions blocking the runtime milestone, not the type name itself.

## Consequences

- No buffer-overflow class from string length handling; length is O(1).
- A runtime struct must exist in generated C and in headers; ELib APIs use it.
- Embedded NUL is representable, unlike C strings.
- Explicit conversion is required when interoperating with C libraries.
- String formatting in `afficher`/`display` remains `OQ-11`.

## Trade-offs and alternatives

| Alternative | Trade-off |
|---|---|
| NUL-terminated `char *` | Closest to C, but unsafe and cannot carry embedded NUL |
| Mutable `{ptr,len}` | Familiar builder-style APIs, but mutation complicates ownership |
| Owned/GC string | Hides memory management, contradicts the C-transition mission |
| String interning by default | Fast equality, but memory-lifetime complexity |

## Implementation status

The immutable UTF-8 `{data, length}` type is approved and implemented for
literals, initialization, assignment compatibility and display validation in
M04.2. M05 lowers it to `ec_string { const char *data; size_t length; }`, emits
static literal storage with explicit byte lengths, preserves embedded NUL and
UTF-8 bytes, and displays with `fwrite` using the length (never a user-controlled
format string). Dynamic allocation/ownership/lifetime rules remain pending; no
GC is introduced and no dynamic string API is claimed.
