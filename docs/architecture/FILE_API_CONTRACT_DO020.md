# DO020 Focused File API Contract

**Status:** Ratified by the project owner in Development Order 021. The six
English and six French advanced signatures, restricted resource/mode/status
types, status equality/inequality and output-address rules are approved.
Independent implementation review remains mandatory.

**Historical note:** DO020 implemented this contract before explicit focused
ratification. DO021 records the ratification without rewriting that history.

## Canonical identities

| Item | Canonical identity |
|---|---|
| module | `elib.file` |
| resource type | `elib.file.file-resource` |
| mode type | `elib.file.file-mode` |
| status type | `elib.file.file-status` |

French and English spellings resolve to the same semantic type identities and
the same native representation. These identities are not a stable external ABI.

## Resource initializer

```text
FichierInitialiser() -> Fichier        FileInit() -> File
```

The returned resource is valid, closed and unassociated with a native handle.
It is the only resource constructor. A resource declaration must be initialized
with this operation; copying or assigning resources is rejected.

## Exact advanced signatures

```text
FichierOuvrir(Pointeur<Fichier>, texte, ModeFichier) -> StatutFichier
FileOpen(Pointer<File>, string, FileMode) -> FileStatus

FichierFermer(Pointeur<Fichier>) -> StatutFichier
FileClose(Pointer<File>) -> FileStatus

FichierEcrire(Pointeur<Fichier>, texte, Pointeur<long>) -> StatutFichier
FileWrite(Pointer<File>, string, Pointer<long>) -> FileStatus

FichierExiste(texte, Pointeur<booleen>) -> StatutFichier
FileExists(string, Pointer<boolean>) -> FileStatus

FichierTaille(Pointeur<Fichier>, Pointeur<long>) -> StatutFichier
FileSize(Pointer<File>, Pointer<long>) -> FileStatus
```

The beginner `ecrire`/`write(path, content) -> boolean` is unchanged.

## Resource rules

- `File` is opaque, non-copyable and not serializable.
- `FileInit()` is the only direct construction.
- `Pointer<File>` is the only authorized non-owning access form.
- By-value `File` parameters and returns are rejected.
- Resource-containing structures, fixed arrays, dynamic arrays and nested
  aggregates are rejected.
- `Pointer<File>` fields, fixed-array elements, dynamic-array elements and
  nested pointers are rejected.
- Resource constants are read-only; status/mode constants are read-only.
- No integer/pointer conversion, raw memory operation or arbitrary byte
  construction of a resource is allowed.

## Mode constants

```text
ModeLecture = 1    ReadMode = 1
ModeEcriture = 2   WriteMode = 2
ModeAjout = 3      AppendMode = 3
```

Only a direct approved mode constant is accepted by `FileOpen` in DO020. Mode
variables, arithmetic, bitwise combination, integer conversion and user-created
values are rejected. The native runtime independently validates the value.

## Status constants

```text
FichierSucces / FileSuccess                       = 0
FichierCheminInvalide / FileInvalidPath           = 1
FichierIntrouvable / FileNotFound                 = 2
FichierAccesRefuse / FileAccessDenied             = 3
FichierRessourcesInsuffisantes / FileResourceExhausted = 4
FichierErreurES / FileIOError                     = 5
FichierErreurFermeture / FileCloseError           = 6
FichierOperationNonSupportee / FileUnsupportedOperation = 7
FichierTypeInvalide / FileInvalidKind             = 8
FichierTailleDepassee / FileSizeOverflow          = 9
```

Statuses compare with `==` and `!=` only. They are not integers, cannot be
constructed from integers, and are not truthy. A status returned by an operation
may be stored in a `FileStatus` variable and returned from an ordinary function.
No global last-error state exists.

## Output parameters

`FileWrite`, `FileExists` and `FileSize` write through caller-provided pointers.

- The pointer must be non-null at runtime.
- `FileWrite` sets the progress value to 0 before validation.
- `FileExists` sets the result to `false` before validation.
- `FileSize` sets the result to 0 before validation.
- A failure leaves a documented initialized output (0/false) unless native
  progress was confirmed for `FileWrite`.
- The compiler accepts `PointerAddress(variable)` or an approved output pointer
  parameter of the exact pointee type. DO023 validates forwarding
  interprocedurally; null literals, indirect pointer variables, heap pointers,
  member/index addresses, dereferenced pointers, incompatible pointees and
  unknown provenance are rejected (`E-T0097`).
- Runtime initialization is null-guarded. Destination descriptors and output
  pointers are validated before writes; expected null/invalid pointers return a
  controlled status where the contract permits.
- One operation has at most one output pointer; overlapping output storage is
  therefore not expressible in a single approved call.

## State and failure rules

| Operation | Valid input | Failure result |
|---|---|---|
| `FileOpen` | initialized closed/reset resource, valid mode/path | resource stays closed/reset |
| `FileClose` | open resource | handle released/reset; `FileCloseError` if native close failed |
| `FileClose` | valid closed/reset resource | `FileSuccess` no-op |
| `FileWrite` | open write/append resource, non-null progress | status error; progress initialized/updated |
| `FileWrite` | open read resource | `FileUnsupportedOperation` |
| `FileExists` | valid path, non-null output | status error; output initialized |
| `FileSize` | open regular file, non-null output | status error; output initialized |
| any operation | null/corrupted/stale resource pointer | `FileUnsupportedOperation` |

Opening an already open resource returns `FileUnsupportedOperation` and does not
close or replace the existing handle. Close failure does not leave the failed
native handle available as a normal open resource.

## Examples

French:

```c
@lang fr;
#inclure<fichier.eh>

fonction principal() {
    definir Fichier fichier = FichierInitialiser();
    definir long octets = 0;
    definir StatutFichier statut = FichierOuvrir(
        PointeurAdresse(fichier), "rapport.txt", ModeEcriture);
    si (statut != FichierSucces) { returner 1; }
    statut = FichierEcrire(
        PointeurAdresse(fichier), "Bonjour", PointeurAdresse(octets));
    si (FichierFermer(PointeurAdresse(fichier)) != FichierSucces) { returner 2; }
    si (statut != FichierSucces) { returner 3; }
    afficher octets;
    returner 0;
}
```

English:

```c
@lang en;
#include<file.eh>

function main() {
    define File file = FileInit();
    define long bytes = 0;
    define FileStatus status = FileOpen(
        PointerAddress(file), "report.txt", WriteMode);
    if (status != FileSuccess) { return 1; }
    status = FileWrite(
        PointerAddress(file), "Bonjour", PointerAddress(bytes));
    if (FileClose(PointerAddress(file)) != FileSuccess) { return 2; }
    if (status != FileSuccess) { return 3; }
    display bytes;
    return 0;
}
```

Traditional C17 equivalents are in
`examples/reference/c17/file_resources/` and the modular C17 reference is in
`examples/reference/c17/modular/file_resources/`.

## Native error mapping

POSIX maps `ENOENT`/`ENOTDIR` to not found, permission/read-only errors to access
denied, descriptor/memory exhaustion to resource exhaustion, invalid/oversized
names to invalid path, `EISDIR` to invalid kind, and other errors to I/O error.
Windows maps `ERROR_FILE_NOT_FOUND`/`ERROR_PATH_NOT_FOUND`, access/sharing
errors, memory/handle exhaustion, invalid path names, disk/media errors and
unknown failures analogously. Native numeric codes are not exposed.

## Deferred

This DO020 contract does not define reading, `FileEnd`, `lire`/`read`, dynamic
strings or standard input; DO022 adds the approved file-reading and standard-
input contracts separately. Binary APIs, seeking, locking, atomic replacement,
deletion, renaming, directory management and FFI remain outside this contract.


## DO021 ratification record

The project owner ratified the exact signatures above in Development Order 021,
including the restricted `File`/`Fichier` resource, `FileMode`/`ModeFichier`
and `FileStatus`/`StatutFichier` types, the ten status constants, status
`==`/`!=` comparisons, typed output addresses and verified non-owning pointer
parameters. Integer conversion, implicit truthiness and arbitrary construction
remain prohibited.

DO021 also corrects the DO020 resource-invariant classification: corrupted
descriptors, stale identities, invalid generations and impossible registry
states now produce controlled fatal diagnostics (`E-R0026`–`E-R0028`), while
ordinary state misuse remains recoverable. Invalid native write progress is a
controlled invariant failure (`E-R0029`).


## DO022 status extension

DO022 adds `FileInvalidEncoding`/`FichierEncodageInvalide` (invalid/truncated
UTF-8 during read) and `FileRequestTooSmall`/`FichierRequeteTropPetite` (delivery
limit cannot fit the next complete scalar). They are approved under the Gate B
file-reading contract and do not change the existing ten status meanings.
