# DO019 Focused File Contract Decision Package

**Status:** Pending owner approval for advanced operations. All advanced rows
below are proposals; `ecrire`/`write` is approved for implementation by the
DO019 file-operations gate.

| # | Decision | Proposed contract | Status |
|---:|---|---|---|
| 1 | FileOpen | `FileOpen(string path, FileMode mode) -> File` | PENDING |
| 2 | FileClose | `FileClose(Pointer<File>) -> boolean` | PENDING |
| 3 | FileWrite | `FileWrite(File, string) -> boolean` or status | PENDING |
| 4 | FileExists | `FileExists(string) -> boolean` or status | PENDING |
| 5 | FileSize | path/handle variant -> `long`, failure contract | PENDING |
| 6 | FileRead | destination buffer/view/owned result; count/limit | PENDING |
| 7 | FileEnd | EOF vs zero-byte success/invalid mode | PENDING |
| 8 | Error/status | typed status names, bilingual mapping, partial progress | PENDING |
| 9 | Partial progress | completed byte count/out-param/status | PENDING |
| 10 | Empty/null | failed open representation; null comparison rules | PENDING |
| 11 | Close failure | reset vs retain identity; close result; repeated close | PENDING |
| 12 | Reopen/reset | empty descriptor reuse, stale identity | PENDING |
| 13 | User-defined resource refs | non-owning `Pointer<File>` parameters? | PENDING |
| 14 | Registry limits/leaks | capacity, identity width, debug reporting | PENDING |

## Approved independently

`ecrire(path, content) -> boolean` / `write(path, content) -> boolean` with
create-or-truncate, length-aware UTF-8 writing, no implicit newline, checked
partial writes/close and recoverable false failures is approved for
implementation in DO019.

## Recommendation

Approve typed status returns and a caller-provided bounded read destination
before enabling advanced operations. Approve or reject typed file-mode constants
and opaque resource null semantics separately. Do not expose any pending row as
implemented in the meantime.
