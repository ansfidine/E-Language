# DO022 File-Reading Contract

**Status:** APPROVED by the project owner at the mandatory Gate B checkpoint.
The exact FileRead/FileEnd/read signatures, append/replacement semantics,
delivered/completed byte meanings, pending UTF-8/EOF policy, invalid encoding,
too-small requests, 64 MiB beginner limit and recovery behavior are frozen for
DO022 implementation.

## Module continuity

Read operations extend `elib.file` (`fichier.eh`/`file.eh`). No separate reading
module is introduced. All DO020 resource/mode/status contracts remain ratified.

## Approved vocabulary

| Français | English |
|---|---|
| `FichierLire` | `FileRead` |
| `FichierFin` | `FileEnd` |
| `lire` | `read` |

## Candidate exact signatures

```text
FileRead(
    Pointer<File>,
    Pointer<DynamicString>,
    long,
    Pointer<long>
) -> FileStatus

FileEnd(
    Pointer<File>,
    Pointer<boolean>
) -> FileStatus

read(string, Pointer<DynamicString>) -> boolean
```

French:

```text
FichierLire(
    Pointeur<Fichier>,
    Pointeur<TexteDynamique>,
    long,
    Pointeur<long>
) -> StatutFichier

FichierFin(
    Pointeur<Fichier>,
    Pointeur<booleen>
) -> StatutFichier

lire(texte, Pointeur<TexteDynamique>) -> booleen
```

## Decision points requiring approval

| # | Decision | Recommended candidate |
|---:|---|---|
| 1 | FileRead signature | As above: resource, destination, maximum delivered bytes, completed bytes |
| 2 | FileEnd signature | Typed status + boolean output |
| 3 | Beginner read signature | `read(path, Pointer<DynamicString>) -> boolean` |
| 4 | Advanced destination semantics | Append complete validated UTF-8 units to existing content |
| 5 | Beginner destination semantics | Replace destination only after complete successful read + close |
| 6 | Requested byte meaning | Maximum bytes **delivered/appended**, not native bytes consumed |
| 7 | Completed byte meaning | Bytes committed to destination; native position may be further |
| 8 | Minimum progress | If limit cannot fit next complete scalar, `FileRequestTooSmall`, no destination change, pending bytes retained |
| 9 | Pending UTF-8 | Per-file 1–3 byte pending buffer inside file registry; never leaks across resources; reset on close/reopen |
| 10 | EOF | `FileEnd` reports native EOF reached and no valid pending bytes; does not consume; read at EOF returns success/0 |
| 11 | Zero-byte request | Success, completed 0, no native read, no state change |
| 12 | Invalid encoding | `FileInvalidEncoding`, destination unchanged, resource enters read-error state until close/reopen |
| 13 | Partial progress | Successful native reads commit complete validated units and report delivered bytes |
| 14 | Destination failure preservation | Per-call staging; allocation/invalid/encoding failure leaves destination content/length/capacity/identity unchanged |
| 15 | Native position on failure | May advance; no seek-back promise. Pending bytes are internal state |
| 16 | Status additions | Add `FileInvalidEncoding` and `FileRequestTooSmall`; no other new status |
| 17 | Whole-file maximum | 64 MiB of logical text for beginner complete reading; checked incremental growth |
| 18 | Close failure | Beginner read returns false and preserves destination; advanced read does not close |
| 19 | File kinds | Reading requires an open regular file in ReadMode; directories/special files return `FileInvalidKind` |
| 20 | Retry/recovery | Recoverable native errors permit retry; invalid encoding requires close/reopen; destination stays preserved |

## Advanced read semantics (candidate)

`FileRead`:

- requires a valid open ReadMode regular-file resource;
- validates destination/progress pointers before writing;
- reports `FileSuccess` for successful reads including EOF with 0 bytes;
- appends complete validated UTF-8 units to the destination;
- uses per-file pending bytes to complete sequences across native chunks;
- reports `FileRequestTooSmall` if the requested delivered-byte limit cannot fit
  the next complete scalar, with no destination change;
- reports `FileInvalidEncoding` for invalid/truncated UTF-8 and preserves the
  destination before the call;
- reports existing statuses for native errors/resource/mode misuse;
- does not close the file;
- sets the completed count to bytes committed, initialized to zero.

The requested count limits delivered bytes, not native bytes read. The runtime
may read ahead up to a bounded chunk and retain pending sequence bytes. Native
position may therefore exceed delivered progress.

## Beginner read semantics (candidate)

`read(path, destination)`:

- validates path/destination, opens ReadMode, reads the complete file through
  the shared core, validates all UTF-8 and the 64 MiB limit, closes, then replaces
  the destination;
- empty file succeeds and produces empty content;
- missing file/invalid path/permission/native read failure/invalid encoding/
  limit violation/allocation failure/native close failure return false;
- existing destination content/length/capacity/identity remain unchanged on any
  failure;
- uses transactional staging rather than claiming native-position rollback;
- accepts no dynamic-string source path; paths remain immutable text.

## Failure/progress matrix

| Event | Status | Completed | Destination | Native position | Pending | EOF |
|---|---|---:|---|---|---|---|
| Full read | Success | delivered | append complete units | advanced | empty | as reached |
| Short success | Success | delivered | append complete units | advanced | possible | as reached |
| Empty file | Success | 0 | unchanged | EOF | empty | true |
| Zero request | Success | 0 | unchanged | unchanged | unchanged | unchanged |
| Native read error | mapped status | prior delivered | prior committed content | may advance | preserved/cleared per policy | false |
| Invalid UTF-8 | InvalidEncoding | 0 for call | unchanged | may advance | cleared/marked failed | false |
| Truncated final | InvalidEncoding | 0 for call | unchanged | EOF | pending retained until close | false/error |
| Allocation failure | ResourceExhausted/IOError | 0 for call | unchanged | may advance | retained | unchanged |
| Write/append mode | UnsupportedOperation | 0 | unchanged | unchanged | unchanged | false |
| Closed resource | UnsupportedOperation | 0 | unchanged | unchanged | unchanged | false |
| Invalid destination | UnsupportedOperation/compile diagnostic | 0 | unchanged | unchanged | unchanged | false |
| Corrupted resource | Fatal invariant | n/a | n/a | n/a | n/a | n/a |

## EOF model

`FileEnd` validates an open ReadMode resource and output pointer. It returns true
only when native EOF has been observed and no complete pending continuation can
still produce a valid scalar. It never consumes data. Reading at EOF returns
success with zero delivered bytes. `FileEnd` on write/append/closed resources is
recoverable `FileUnsupportedOperation`.

## UTF-8 pending buffer

Each file registry slot may store up to three pending bytes plus pending length.
Native chunks are validated incrementally; incomplete suffixes stay pending and
are not appended to destination. Pending state is reset on close/reopen and is
never shared across resources. A truncated final sequence is invalid encoding.
Pending allocation is fixed-size, not dynamic.

## Status additions

Existing ten statuses are insufficient for explicit invalid encoding and
too-small requests. Recommended additions:

| French | English | Meaning |
|---|---|---|
| `FichierEncodageInvalide` | `FileInvalidEncoding` | invalid/truncated UTF-8 during read |
| `FichierRequeteTropPetite` | `FileRequestTooSmall` | delivered-byte limit cannot fit next complete scalar |

No other permanent status is proposed. EOF is not an error.

## Alternatives considered

- Advanced append vs replace: append supports incremental reads and destination
  reuse; beginner replace provides complete-file atomicity.
- Returned immutable string: rejected (ownership/GC/escape ambiguity).
- Caller byte buffer: deferred; public binary buffers out of scope.
- Whole-file read-only advanced function: beginner operation covers it.
- Native position rollback: rejected; not guaranteed on all resources.
- Replacement characters/lossy decoding: rejected.
- Returning borrowed view: deferred.

## Limits and platform behavior

64 MiB logical text limit for beginner complete-file reading; advanced
incremental calls may build up to the same text limit. Files can change during
reading; no snapshot promise. Paths/Windows conversion/follow-target semantics
remain DO020/DO021. Regular files only. POSIX `read`/Windows `ReadFile` share the
same UTF-8/EOF/error policy; interrupted POSIX reads may retry only when no
progress was made.

## Approval record

- [x] Owner approves exact FileRead signature and append semantics.
- [x] Owner approves exact FileEnd signature.
- [x] Owner approves beginner read replacement semantics.
- [x] Owner approves requested/completed byte meanings.
- [x] Owner approves pending UTF-8/EOF/invalid encoding policy.
- [x] Owner approves status additions and 64 MiB limit.
- [x] Owner approves retry/recovery and native-position behavior.

Approval basis: DO022 Gate B owner answer. Later contract changes require a new
explicit checkpoint.

---

## DO023 correction record (2026-12-14)

The DO022 approval record above remains historical. DO023 owner-approved runtime
decisions D03–D09 ratify the following corrections without rewriting the DO022
record:

| Topic | DO023 ratified behavior |
|---|---|
| Advanced destination limit | No arbitrary 64 MiB limit; bounded by signed 64-bit lengths, checked capacity arithmetic, `size_t` representability, available memory and per-call requests |
| Beginner destination limit | 64 MiB logical UTF-8 bytes, enforced before substantial staging growth; exact 64 MiB succeeds |
| Recovery storage | One bounded 64 KiB per-resource read buffer; complete undelivered text and incomplete UTF-8 scalars are retained |
| Native read failure | Destination unchanged; buffer retained; retry delivers bytes exactly once |
| Destination allocation failure | Content/length and buffered bytes preserved; retry commits exactly once; capacity may grow only after successful reserve |
| Native position | No rollback promise; lossless recovery uses internal buffering |
| EOF | `FileEnd` false while retained bytes exist; true only after native EOF and buffer drain |
| Destination validation | Before open, staging allocation and native consumption for beginner reading; output scalars are null-guarded and provenance-checked |
| Close/reopen | Buffer freed; read-failed state reset; no recovery across close |

The detailed state model and tests are in `FILE_READ_RECOVERY_MODEL.md`,
`DO023_AUDIT_DISPOSITIONS.md` and `DO023_RUNTIME_STABILIZATION.md`.
