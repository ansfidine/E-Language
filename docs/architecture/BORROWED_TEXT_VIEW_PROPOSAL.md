# Borrowed Text View Proposal

**Status:** Research only. DO021 does not implement a public borrowed-view type.

## Motivation

A bounded non-owning view can expose substrings and file/input chunks without
copying or transferring ownership. It must not weaken the existing immutable or
owned-string contracts.

## Candidate shape

```text
TextRef / RefTexte
    backing identity
    byte offset
    byte length
    backing lifetime/epoch
    UTF-8 boundary metadata (optional)
```

The backing may be immutable string storage, an owned dynamic string, a
caller-provided buffer or a future input buffer.

## Lifetime rules

- A view must not outlive its backing storage.
- Append/reserve/reallocation/free invalidate views into owned storage.
- Clear logically invalidates content views while retaining capacity.
- Scope termination invalidates views of local buffers.
- Physical pointer validity and logical view validity are distinct: storage may
  still be allocated while the view is logically invalid.
- Cross-module views require an approved lifetime contract; no general borrow
  checker is introduced.

## UTF-8 boundaries

Offsets and lengths are bytes. A view may be required to start/end on UTF-8
scalar boundaries; the policy is undecided. Invalid UTF-8 handling for
byte-oriented views must be explicit. No Unicode indexing or grapheme API is
authorized.

## File-reading integration

Future reading may produce caller buffers, owned strings, chunks or whole-file
views. Views must identify their backing source and invalidation epoch. Empty
files, EOF versus zero-byte reads, partial reads, invalid UTF-8, embedded NULs,
allocation failure, large files and cleanup remain open.

## File-writing integration

Owned text could eventually be passed to `write`/`FileWrite` through:
non-owning owned-text access, a borrowed view, or an explicit conversion. The
ratified file signatures must not be silently changed; a separate contract is
required.

## Standard input

Input views could reference a caller-owned line buffer. Terminal/redirected
input, EOF, empty lines, encoding and buffer lifetime require separate design.

## Unresolved decisions

- Public type name and import location.
- Whether views are a distinct type or restricted parameters.
- Backing identity/epoch representation.
- UTF-8 boundary and invalid-byte policy.
- Alias/invalidation rules across modules.
- Whether views can be stored in aggregates (currently no).
- Native ABI/FFI exposure.

---

## DO023 research update

DO023 does not implement public borrowed text views. The writable-pointer
provenance model, owned-string registry, file-read recovery buffer and non-owning
file-writing view confirm that any future borrowed view needs an explicit owner,
lifetime, invalidation, retry and output-pointer contract. Views must not be
smuggled through raw pointer aliases or become implicit writable storage. This
remains research only.
