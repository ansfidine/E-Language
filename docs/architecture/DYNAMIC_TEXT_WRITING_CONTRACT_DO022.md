# DO022 Dynamic-Text Writing Contract

**Status:** APPROVED by the project owner at the mandatory Gate F checkpoint.
The identifier-only non-owning source forms, `text_source` metadata token,
deferred pointer support, evaluation/invalidation ordering, error behavior and
immutable compatibility are frozen for DO022 implementation.

## Existing writing APIs

Preserve unchanged:

```text
ecrire(path, content: string) -> boolean
write(path, content: string) -> boolean
FichierEcrire(Pointer<File>, string, Pointer<long>) -> FileStatus
FileWrite(Pointer<File>, string, Pointer<long>) -> FileStatus
```

## Candidate extension

Allow an existing owned `TexteDynamique`/`DynamicString` identifier as the text
source:

```c
write("report.txt", report)
ecrire("rapport.txt", rapport)

FileWrite(PointerAddress(file), report, PointerAddress(bytes))
FichierEcrire(PointeurAdresse(fichier), rapport, PointeurAdresse(octets))
```

The boolean/status and completed-byte contracts do not change.

## Decision points requiring approval

| # | Decision | Recommended candidate |
|---:|---|---|
| 1 | Beginner accepted source | Existing dynamic-string identifier only (parenthesized equivalent) |
| 2 | Advanced accepted source | Existing dynamic-string identifier only |
| 3 | Pointer parameters | Defer support; no pointer/dereference source form in DO022 |
| 4 | Evaluation order | Preserve left-to-right argument evaluation; identifier lookup has no side effects |
| 5 | Invalidation safety | Capture source address/length only after evaluating other arguments that could mutate/free it |
| 6 | Internal access | Validated non-owning descriptor view; no copy/allocation/ownership transfer |
| 7 | Metadata representation | Restricted `text_source` contract token meaning immutable `string` or owned `DynamicString` identifier |
| 8 | Runtime validation | Owner/length/capacity/allocation identity valid; write exact logical bytes; source unchanged |

## Metadata representation

The existing `write`/`FileWrite` metadata exports should accept a new restricted
argument contract `text_source` rather than duplicate public names or introduce a
second registry. Semantic enforcement permits:

- immutable `string`/`texte` values as before;
- a `DynamicString` identifier for the owned form;
- no arbitrary descriptor expression, pointer, temporary or aggregate.

The exact token spelling (`text_source` recommended) is part of this approval.
`elib_metadata::valid_contract_type` and semantic operation contracts must be
updated consistently.

## Non-owning access lifetime

The runtime receives descriptor pointer + logical length. It validates the
string's owner, allocation identity, length/capacity consistency and UTF-8
invariant (already guaranteed) and writes exact bytes. It never frees, copies or
reallocates the source. Embedded NUL, LF/CRLF, empty content and multibyte text
are preserved; unused capacity/terminator are not written.

## Evaluation and invalidation

Arguments are evaluated left-to-right once. The dynamic-string source is an
identifier with no lookup/allocation side effects, but later arguments may call
functions that mutate/free the same string. Therefore the implementation must
defer capturing its storage address/length until all later arguments are
evaluated, or prove that later arguments cannot mutate it. Recommended: lower
source lvalue access last within the call while preserving side-effect order of
non-source expressions. Do not retain a source pointer across a potentially
mutating call.

## Error behavior

- Beginner: `false` on missing/invalid/reallocation/close failure; existing
  behavior unchanged. Source remains valid/usable.
- Advanced: existing `FileStatus`; completed progress unchanged. Source remains
  valid/usable after recoverable failure.
- Invalid/corrupted source descriptor is a controlled fatal invariant, as with
  other string operations.

## Immutable compatibility

Literal and immutable-string writing remains supported without requiring a
DynamicString. Existing examples/tests remain unchanged. There is no implicit
conversion or automatic release.

## Acceptance criteria after approval

- Existing literal/immutable writing examples and tests remain unchanged.
- Beginner and advanced calls accept an existing `DynamicString` identifier
  without copying or transferring ownership.
- Exact logical bytes are written, including embedded NUL, LF/CRLF and
  multibyte UTF-8; capacity, terminator and unused bytes are never written.
- The source remains valid and usable after success and recoverable failure.
- Metadata/semantic contracts accept exactly immutable text or an owned-text
  identifier and reject arbitrary expressions, pointers and temporaries.
- Tests cover bilingual/mixed use, NUL/multibyte bytes, missing output paths,
  close/write failure preservation, and a later argument that mutates or frees
  the source (the captured source must not be stale).
- No new public operation name, resource type, implicit conversion or automatic
  release is introduced.

## Approval record

- [x] Owner approves identifier-only beginner/advanced source forms.
- [x] Owner approves deferred pointer-parameter support.
- [x] Owner approves `text_source` metadata representation.
- [x] Owner approves non-owning lifetime/evaluation/invalidation rules.
- [x] Owner approves error behavior and immutable compatibility.

Approval basis: DO022 Gate F owner answer. Later contract changes require a new
explicit checkpoint.
