# File Error Contract

**Status:** DO020 adopts the restricted typed-status architecture (alternative
B); implementation follows in Gates C–E. The beginner path helper remains
boolean. This document records the accepted model and the alternatives that
were not adopted.

## Accepted model

Advanced operations return one restricted `FileStatus` value:

```text
FileStatus status = FileOpen(PointerAddress(file), "report.txt", WriteMode);
if (status != FileSuccess) { ... }
```

The status vocabulary is bounded and bilingual. It does not expose `errno` or
`GetLastError()` values. Statuses compare with `==`/`!=` only and are read-only
constants. No exceptions, general `Result<T>`, global last-error or truthy
integer status exists.

## Statuses

| French | English | Meaning |
|---|---|---|
| `FichierSucces` | `FileSuccess` | operation completed |
| `FichierCheminInvalide` | `FileInvalidPath` | invalid/empty/oversized/native-unrepresentable path |
| `FichierIntrouvable` | `FileNotFound` | confirmed missing path |
| `FichierAccesRefuse` | `FileAccessDenied` | permission, sharing or read-only failure |
| `FichierRessourcesInsuffisantes` | `FileResourceExhausted` | registry/memory/handle exhaustion |
| `FichierErreurES` | `FileIOError` | native read/write/query failure or unknown fallback |
| `FichierErreurFermeture` | `FileCloseError` | native close failed |
| `FichierOperationNonSupportee` | `FileUnsupportedOperation` | wrong mode/state, stale/corrupt identity, null output, unsupported operation |
| `FichierTypeInvalide` | `FileInvalidKind` | nonregular object for a size/resource operation |
| `FichierTailleDepassee` | `FileSizeOverflow` | byte count does not fit signed 64-bit `long` |

`FileInvalidPath` is used for malformed user paths; `FileNotFound` is reserved
for a confirmed absent target. A permission failure is not reported as missing.

## Recoverable failures

Missing targets/parents, permissions, invalid user paths, resource exhaustion,
partial writes, disk/write failures and native close failures return a status.
The program remains in control and can retry, report or close.

## Controlled unsupported cases

Null output pointers, null/corrupted/stale resource identities, opening an
already open resource, writing through a read-mode resource and unsupported
resource aliases return `FileUnsupportedOperation` in DO020. They are not fatal
runtime diagnostics. Compile-time diagnostics reject the corresponding invalid E
constructs where possible.

## Partial progress

`FileWrite` initializes the output `long` to zero and updates it only after
confirmed native progress. On partial failure the completed byte count remains
valid and does not exceed the requested byte length. Close failure cannot turn a
failed write into success. No rollback is promised.

## Native mapping

One documented mapping converts native errors into the statuses above. Unknown
native errors fall back to `FileIOError`. POSIX and Windows mappings are listed
in `FILE_API_CONTRACT_DO020.md`; numeric native codes are not public API.

## Alternatives not adopted

- Boolean plus explicit error output: rejected because it adds another output
  parameter and ambiguous ownership for advanced operations.
- Resource-scoped last-error query: rejected because of nested-call and threading
  ambiguity.
- General `Result<T>`/exceptions: rejected as an unapproved language feature.

## Deferred

