# String Ownership Model — Architecture Foundations

**Status:** Architecture direction only (DO020). No owned-string type, borrowed
view, public file reading or standard-input syntax is implemented.

## Current representation

`texte`/`string` is an immutable UTF-8 value:

```c
typedef struct {
    const char *data;
    size_t length;
} ec_string;
```

Length is explicit and may include embedded NUL bytes. Literals have static
lifetime; function parameters and returns carry the same value without an
ownership transfer contract. There is no mutable string, concatenation,
formatting, indexing or automatic release.

## Approved direction

The future model is hybrid:

1. immutable string values (current compatible subset);
2. explicitly owned dynamic UTF-8 storage;
3. bounded borrowed views.

Ownership is always explicit. No automatic garbage collection, reference
counting, implicit move, automatic destruction or general lifetime annotations
are authorized.

## Ownership states

```text
OWNED EMPTY <-> OWNED ALLOCATED -> explicitly released -> RELEASED
BORROWED VALID -> backing storage released/invalidated -> BORROWED INVALID
IMMUTABLE VALUE -> static or borrowed storage; never released by the value
```

An owned buffer has capacity, length, allocation identity and an explicit release
operation. A borrowed view has pointer and byte length plus a source-lifetime
constraint. A view must not outlive its backing storage. Copying a view copies
the borrow, not ownership; copying/assigning an owned buffer must not duplicate
ownership silently.

## Allocation and failure

Allocation, reallocation and release must define:

- zero-length behavior;
- allocation failure without leaking the old buffer;
- reallocation failure preserving the original buffer;
- checked capacity/length arithmetic;
- explicit release exactly once;
- behavior on repeated release or stale owned values;
- maximum sizes and overflow diagnostics.

No allocation API is frozen in DO020. The existing `elib.memory` raw allocation
semantics remain unchanged.

## UTF-8 invariants

- Byte length, Unicode scalar count and grapheme-cluster count are distinct.
- File APIs count bytes; progress and size are bytes, never characters.
- Owned text must define whether invalid UTF-8 can be represented.
- Embedded NUL bytes are valid in the current immutable value; future owned
  text must state whether it preserves them.
- No indexing semantics are frozen in DO020.

## Native interoperability

Native functions may receive immutable `ec_string` values with explicit length.
Owned buffers and views must not be exposed as arbitrary C pointers without an
approved ABI. File-resource descriptors remain opaque and are not string
storage.

## File-reading integration

Future reading must choose between:

- caller-provided bounded buffers;
- explicit owned strings;
- borrowed views backed by a live buffer;
- chunk-based reading;
- whole-file reading.

The design must cover empty files, EOF versus zero-byte reads, invalid UTF-8,
partial reads, allocation failure, large files, embedded NULs, maximum sizes and
explicit release. DO020 deliberately implements no public reading operation.
Byte-oriented reading into a caller buffer is the lowest-risk first subset
because it avoids returning newly allocated memory disguised as an immutable
string.

## Standard-input integration

Console input remains separate from file reading. Future line/bounded/numeric
input must define EOF, empty input, invalid UTF-8, conversion failure, terminal
versus redirected input and Windows/POSIX encoding. `lire`/`read` are not
authorized for console input.

## Unresolved decisions

- Owned-string type name and public spelling.
- Copy/move/reference syntax and release spelling.
- Whether views are a distinct type or a restricted parameter form.
- Allocation failure reporting and maximum sizes.
- UTF-8 validity policy for owned buffers.
- Indexing and substring boundary semantics.
- Whether owned values may cross module boundaries and how ownership transfers.
- Interaction with structures, arrays, collections and function returns.
- Native ABI and FFI exposure.

## Recommended DO021 scope

Start with a research prototype for caller-provided bounded reading, then design
one owned UTF-8 buffer with explicit allocation/release and a read-only view
conversion. Do not introduce public reading or string indexing until ownership,
failure and lifetime rules are approved and executable references exist.
