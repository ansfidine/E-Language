# ELib File Library — `elib.file`

**Status:** Path-based writing implemented (DO019). Advanced resource operations
are architecture/contract proposals only.

## Module

| Item | Value |
|---|---|
| canonical | `elib.file` |
| French header | `fichier.eh` |
| English header | `file.eh` |
| type proposal | `Fichier` / `File` |
| runtime capability | `file`, one shared native implementation |

Metadata lives in `elib/file/module.toml` and is validated by the ELib schema-v2
registry. `ecrire`/`write` are ELib names, not console output.

## Implemented API

| Français | English | Contract |
|---|---|---|
| `ecrire(chemin, contenu)` | `write(path, content)` | `(string, string) -> boolean` |

Creates or truncates the file, writes exact length-aware bytes, closes, and
returns true only if write and close succeed. Recoverable filesystem failures
return false. No implicit newline; empty content is valid. Relative paths use
the application working directory. No rollback/atomic-replacement guarantee.

## Separated console output

`afficher`/`display` remain console statements. `ecrire`/`write` are not aliases
and do not redirect console output.

## Vocabulary status matrix

| Français | English | Status |
|---|---|---|
| `ecrire` | `write` | Implemented |
| `lire` | `read` | Deferred path-reading contract |
| `Fichier` | `File` | Architecture; pending opaque-resource approval |
| `FichierOuvrir` | `FileOpen` | Pending signature/error approval |
| `FichierFermer` | `FileClose` | Pending signature/error approval |
| `FichierLire` | `FileRead` | Deferred destination/ownership contract |
| `FichierEcrire` | `FileWrite` | Pending signature/error approval |
| `FichierExiste` | `FileExists` | Pending existence/error semantics |
| `FichierTaille` | `FileSize` | Pending path/handle and failure semantics |
| `FichierFin` | `FileEnd` | Deferred EOF/read-state contract |
| `ModeLecture` | `ReadMode` | Pending typed-mode approval |
| `ModeEcriture` | `WriteMode` | Pending typed-mode approval |
| `ModeAjout` | `AppendMode` | Pending typed-mode approval |

Do not expose a pending row as implemented.

## Native mapping

One runtime (`file_runtime`) uses POSIX `open/write/close` or Windows
`CreateFileW/WriteFile/CloseHandle`. UTF-8 paths are validated; Windows uses
`MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS)`. Embedded NUL paths are
rejected. Writing loops track partial progress and stop on zero progress or
unrecoverable errors. Empty content still creates/truncates via open.

## Security boundary

Runtime file access follows operating-system permissions. Compile-time project
root containment applies only to source/header imports, not runtime paths. No
sandbox is claimed. Existence checks do not guarantee a path is unchanged before
open; concurrency/races/symlinks remain filesystem concerns. Durability sync,
locking, atomic replacement, deletion, renaming and directory management are
deferred.


## Verified reference programs

- French: `examples/fr/ecriture_fichier.e`
- English: `examples/en/file_writing.e`
- Traditional C17: `examples/reference/c17/file_writing.c`

The E programs write `rapport.txt` / `report.txt` in the application working
directory and print a single success line.

<!-- verified-example: file-fr -->
<!-- verified-example: file-en -->
