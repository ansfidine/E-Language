# ELib File Library — `elib.file`

**Status:** DO022 implements advanced UTF-8 file reading, `FileEnd`, beginner
path-based reading and non-owning dynamic-text writing sources after explicit
owner approvals. Standard input is implemented as the separate `elib.input`
module.

## Module

| Item | Value |
|---|---|
| canonical | `elib.file` |
| French header | `fichier.eh` |
| English header | `file.eh` |
| resource type | `Fichier` / `File` |
| mode type | `ModeFichier` / `FileMode` |
| status type | `StatutFichier` / `FileStatus` |
| runtime capability | `file`, one shared native implementation |

Metadata lives in `elib/file/module.toml` and is validated by the ELib schema-v2
registry. `ecrire`/`write` are ELib names, not console output.

## Beginner API

| Français | English | Contract |
|---|---|---|
| `ecrire(chemin, contenu)` | `write(path, content)` | `(string, text_source) -> boolean` |
| `lire(chemin, destination)` | `read(path, destination)` | `(string, Pointer<DynamicString>) -> boolean` |

`text_source` is either an immutable `texte`/`string` value or an existing
owned `TexteDynamique`/`DynamicString` identifier. Creates or truncates the
file, writes exact length-aware bytes, closes, and returns true only if write
and close succeed. Recoverable filesystem failures
return false. No implicit newline; empty content is valid. Relative paths use
the application working directory. The beginner helper uses an internal
temporary resource and never exposes it to E source.

## Advanced API

| Français | English | Contract |
|---|---|---|
| `FichierInitialiser()` | `FileInit()` | `() -> Fichier/File` |
| `FichierOuvrir(adresse, chemin, mode)` | `FileOpen(address, path, mode)` | `(Pointer<File>, string, FileMode) -> FileStatus` |
| `FichierFermer(adresse)` | `FileClose(address)` | `(Pointer<File>) -> FileStatus` |
| `FichierEcrire(adresse, contenu, octets)` | `FileWrite(address, content, bytes)` | `(Pointer<File>, text_source, Pointer<long>) -> FileStatus` |
| `FichierExiste(chemin, existe)` | `FileExists(path, exists)` | `(string, Pointer<boolean>) -> FileStatus` |
| `FichierTaille(adresse, taille)` | `FileSize(address, size)` | `(Pointer<File>, Pointer<long>) -> FileStatus` |
| `FichierLire(adresse, destination, maximum, octets)` | `FileRead(address, destination, maximum, bytes)` | `(Pointer<File>, Pointer<DynamicString>, long, Pointer<long>) -> FileStatus` |
| `FichierFin(adresse, fin)` | `FileEnd(address, end)` | `(Pointer<File>, Pointer<boolean>) -> FileStatus` |

Exact signatures, output initialization and alias rules are frozen in
[FILE_API_CONTRACT_DO020.md](FILE_API_CONTRACT_DO020.md).

### Dynamic text sources

The existing writer names accept an existing owned dynamic-string identifier
without copying, transferring ownership or exposing storage:

```text
write("report.txt", report)
FileWrite(PointerAddress(file), report, PointerAddress(bytes))
```

Only the logical UTF-8 bytes are written; capacity, terminator and unused
storage are never included. Embedded NUL, LF/CRLF, empty content and multibyte
text are preserved. The source remains valid and usable after success and
recoverable failure. The source is captured after path/resource evaluation, so
a path expression that mutates the same dynamic string cannot leave a stale
pointer. Pointer parameters, temporaries, arbitrary descriptor expressions and
automatic release are not accepted. Immutable-string and literal writing remain
unchanged.

### Resource lifecycle

```text
UNINITIALIZED -> FileInit -> CLOSED/RESET
CLOSED/RESET -> FileOpen -> OPEN
OPEN -> FileClose -> CLOSED/RESET
```

`FileInit` is the only constructor. A declaration `File file;` is rejected.
Copying/assigning a `File`, by-value parameters/returns, resource-containing
aggregates and resource-pointer aggregates are rejected. `Pointer<File>` is the
authorized non-owning access form.

`FileOpen` succeeds only from a valid closed/reset resource. Opening an open
resource returns `FileUnsupportedOperation` and does not replace the handle.
A failed open leaves the resource closed. `FileClose` on a valid closed resource
is a successful no-op. A close failure resets the resource and returns
`FileCloseError`; the handle is never retried or left available as an ordinary
resource.

### Modes

| Français | English | Value |
|---|---|---:|
| `ModeLecture` | `ReadMode` | 1 |
| `ModeEcriture` | `WriteMode` | 2 |
| `ModeAjout` | `AppendMode` | 3 |

Read opens an existing file without create/truncate. Write creates or truncates
on open and permits subsequent writes at the current position. Append creates
when permitted and uses native append behavior. Modes are typed constants; no
integer conversion, arithmetic or bitwise combination is allowed. `FileOpen`
accepts only a direct approved mode constant in DO020; a mode variable is
rejected conservatively.

### Statuses

| Français | English |
|---|---|
| `FichierSucces` | `FileSuccess` |
| `FichierCheminInvalide` | `FileInvalidPath` |
| `FichierIntrouvable` | `FileNotFound` |
| `FichierAccesRefuse` | `FileAccessDenied` |
| `FichierRessourcesInsuffisantes` | `FileResourceExhausted` |
| `FichierErreurES` | `FileIOError` |
| `FichierErreurFermeture` | `FileCloseError` |
| `FichierOperationNonSupportee` | `FileUnsupportedOperation` |
| `FichierTypeInvalide` | `FileInvalidKind` |
| `FichierTailleDepassee` | `FileSizeOverflow` |
| `FichierEncodageInvalide` | `FileInvalidEncoding` |
| `FichierRequeteTropPetite` | `FileRequestTooSmall` |

Expected filesystem failures are recoverable statuses. Stale/corrupted resource
identities and impossible registry states are controlled fatal diagnostics
(`E-R0026`–`E-R0028`); ordinary mode/state misuse remains recoverable. Status constants are read-only and compare
with `==`/`!=`. Status values cannot be constructed from integers.

### Partial progress

`FileWrite` sets the output `long` to zero, then reports the number of bytes
confirmed written. On a recoverable partial write the status is an error and the
completed byte count remains available. The count never exceeds the requested
content length. Bytes are counted, not Unicode scalar values. Success does not
imply durable storage.

### Reading and EOF

`FileRead` requires an open ReadMode regular file and appends complete validated
UTF-8 units to an owned destination. The requested `long` limits delivered bytes;
the completed `long` reports committed destination bytes. Native read-ahead may
advance the file position beyond delivered bytes. Each open read resource owns a
bounded 64 KiB recovery buffer holding complete undelivered text and incomplete
UTF-8 scalars across recoverable failures. Advanced reading has no arbitrary
64 MiB destination limit; checked lengths, capacity arithmetic and memory bound
it.

`FileEnd` is non-consuming: it reports true only after native EOF is observed and
no complete pending text remains. Empty file and zero-byte request are not
errors. Zero request is a no-op success. Invalid/truncated UTF-8 returns
`FileInvalidEncoding`, preserves destination content, and marks the resource as
read-failed until close/reopen. A limit too small for the next complete scalar
returns `FileRequestTooSmall` without destination mutation. Recoverable native or
destination-allocation failure preserves destination content and all buffered
bytes; retry delivers them exactly once. `read`/`lire` validates the destination
before opening, enforces a 64 MiB logical limit before substantial staging growth,
checks close, and replaces the destination only on success. Exactly 64 MiB is
accepted; one byte or a multibyte scalar beyond it fails without replacement.

### Existence and size

`FileExists` returns success and `true` for an existing object, success and
`false` for a confirmed absent target, and an error status for invalid,
inaccessible or unclassifiable paths. Directories count as existing objects;
symlinks follow their target; dangling symlinks are absent. Windows uses a
wide-character target-open with `FILE_FLAG_BACKUP_SEMANTICS`, so reparse points
are resolved consistently with POSIX instead of reporting the link object
itself. Existence is a point-in-time answer, not a reservation.

`FileSize` accepts an open resource and returns a checked signed 64-bit byte
count. It uses native metadata (`fstat` or `GetFileSizeEx`), does not move the
file position and rejects nonregular objects with `FileInvalidKind`. Sizes that
do not fit `long` return `FileSizeOverflow`.

## Native mapping

One runtime (`file_runtime`) provides path validation, native path conversion,
open/write/close, existence/size queries, error mapping and the resource
registry. POSIX uses `open/write/close/fstat/stat`; Windows uses
`CreateFileW/WriteFile/CloseHandle/GetFileSizeEx/GetFileAttributesW` and
`MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS)`. The two platforms share
the E-visible status contract.

Windows opens use `FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE` to
approximate POSIX permissiveness. Sharing violations map to
`FileAccessDenied`. Windows append uses `FILE_APPEND_DATA`; POSIX append uses
`O_APPEND`. A multi-chunk append is not atomic against concurrent writers.

## Fatal file invariants

| Code | Meaning |
|---|---|
| `E-R0012` | null resource address |
| `E-R0026` | invalid/corrupted file resource descriptor |
| `E-R0027` | stale or inconsistent resource identity |
| `E-R0028` | impossible file registry invariant |
| `E-R0029` | impossible native write progress |

These are controlled fatal diagnostics, not ordinary filesystem statuses. Valid
closed-resource misuse, already-open resources, read-only writes and expected
filesystem failures remain recoverable.

## Registry and diagnostics

The native registry stores generation identities, state, mode, native handle
and opening source location. A descriptor contains an opaque magic/state/
identity/mode/slot only; native handles are never exposed to E. Slot reuse
increments the generation, and a slot whose generation would wrap is retired
instead of resurrecting a stale identity.

Debug builds register an `atexit` leak report that lists open resource
identities, source locations and modes. Release builds do not print leak
diagnostics. Process termination still closes native handles, but is not a
substitute for explicit `FileClose`.

## Security boundary

Runtime file access follows operating-system permissions. Compile-time project
root containment applies only to source/header imports, not runtime paths. No
sandbox is claimed. Existence checks do not guarantee a path is unchanged before
open; concurrency/races/symlinks remain filesystem concerns. Durability sync,
locking, atomic replacement, deletion, renaming and directory management are
deferred.

## Deferred vocabulary

Public file reading and EOF are implemented. Binary file APIs, general enums,
integer conversions, resource serialization, arbitrary native handle exposure
and a stable file-descriptor ABI remain unavailable.

Future owned-text integration is not part of the ratified file signatures.
`ecrire`/`write` and `FileWrite` continue to accept immutable `texte`/`string`
until a separate contract approves non-owning owned-text access or conversion.

## Verified reference programs

Beginner:

- French: `examples/fr/lecture_fichier.e`, `examples/fr/ecriture_fichier.e`
- English: `examples/en/file_reading.e`, `examples/en/file_writing.e`
- Traditional C17: `examples/reference/c17/file_writing.c`

Advanced:

- French: `examples/fr/lecture_avancee.e`, `examples/fr/fichiers_ressources.e`,
  `examples/fr/ajout_fichier.e`, `examples/fr/interrogations_fichier.e`
- English: `examples/en/advanced_file_reading.e`, `examples/en/file_resources.e`,
  `examples/en/file_append.e`, `examples/en/file_queries.e`
- Traditional C17: `examples/reference/c17/file_resources/`

Mixed-language modular references are documented in
`docs/development/MODULAR_PROGRAMMING.md`.

<!-- verified-example: file-fr -->
<!-- verified-example: file-en -->
<!-- verified-example: resources-fr -->
<!-- verified-example: resources-en -->
<!-- verified-example: append-fr -->
<!-- verified-example: append-en -->
<!-- verified-example: queries-fr -->
<!-- verified-example: queries-en -->

<!-- verified-example: read-en -->
<!-- verified-example: read-fr -->
<!-- verified-example: advanced-read-en -->
<!-- verified-example: advanced-read-fr -->


## Dynamic-text writing examples

- `examples/en/dynamic_file_write.e` — English beginner and advanced owned-text writing.
- `examples/fr/ecriture_texte_dynamique.e` — French equivalent.

Both write exact `café\0ok` bytes using a non-owning `DynamicString` source.

<!-- verified-example: dynamic-write-en -->
<!-- verified-example: dynamic-write-fr -->
