# File Library Proposal — Preparation for DO019

**Status:** Superseded for the implemented path-writing subset by
`FILE_LIBRARY.md` and ADR-077/078. Advanced resource, mode and error contracts
remain proposals in `FILE_RESOURCE_MODEL.md`,
`FILE_ERROR_CONTRACT_PROPOSAL.md` and ADR-079/080.

## 1. Console versus files

The approved distinction remains mandatory: `afficher`/`display` are console
output; `ecrire`/`write` are reserved for file output and are not aliases.

## 2. Proposed module

| Item | Proposal |
|---|---|
| canonical | `elib.file` |
| French header | `fichier.eh` |
| English header | `file.eh` |
| runtime | native POSIX/Win32 filesystem implementation |
| module metadata | validated ELib schema, proposed status |

## 3. Interface alternatives

### A. Simple path-based operations

```c
@lang fr;
ecrire("rapport.txt", "Bonjour");
```

```c
@lang en;
write("report.txt", "Hello");
```

Advantages: beginner-friendly. Risks: implicit truncation, encoding, partial
writes and error ambiguity.

### B. Explicit typed handles

```c
@lang en;
/* Proposed, unimplemented */
define File file = FileOpen("report.txt", FileWrite);
if (file == null) { return 1; }
FileWriteText(file, "Hello");
FileClose(file);
```

Advantages: clear lifetime, streaming, append/read control. Requires a handle
type, close semantics and ownership rules.

The two interfaces may coexist: path helpers for whole-file convenience, handles
for controlled I/O. Responsibilities must be explicit.

## 4. Operations to specify in DO019

Create/truncate, open existing, read, write, append, overwrite, close, exists,
size, text/binary mode, UTF-8 validation, partial writes, EOF, permissions,
invalid paths, missing files, repeated close, handle lifetime, leaks, large
files and platform differences.

## 5. Error model alternatives

| Model | Example | Tradeoff |
|---|---|---|
| Boolean | `FileWrite(...) -> boolean` | simple; loses cause |
| Error code | `FileWrite(...) -> integer` | explicit; easy to ignore |
| Typed result | `Result<..., FileError>` | expressive; new type system feature |
| Runtime diagnostic | fatal `E-R...` | unsuitable for expected missing files |
| Error query | `FileError()` after failure | compact; order/threading hazards |

Recommendation for investigation: handle operations return a bounded integer
error/status; path helpers return boolean plus a query or explicit error output.
No exceptions or general `Result<T>` without approval.

## 6. Lifetime and resource rules

- Handles are explicit resources; close exactly once is recommended.
- Repeated close should be a controlled no-op or diagnostic, not undefined.
- Closing does not delete the file.
- No automatic destructor/GC in the initial design.
- Handle copying is restricted like collection descriptors.
- Path strings are immutable E strings; encoding is UTF-8; invalid bytes fail.

## 7. Native mapping

- POSIX: `open/read/write/lseek/close`, `stat`.
- Windows: `CreateFileW/ReadFile/WriteFile/SetFilePointerEx/CloseHandle`.
- Text mode must not silently translate bytes differently across platforms
  unless an explicit text contract says so.
- Partial writes are retried with progress accounting.
- `fsync`/flush policy requires approval.
- Large files use 64-bit offsets; public counts use `long` only if range is
  validated.

## 8. Security and portability

Path traversal policy, symlink behavior, permissions, TOCTOU, concurrent access,
Windows drive/UNC paths, case sensitivity, reserved names and sandbox roots must
be specified. No implicit current-directory assumptions beyond an approved
project/application policy.

## 9. Testing required for DO019

Bilingual complete references, missing/permission-denied paths, create/append/
overwrite, UTF-8 and binary data, partial writes, EOF, close/reclose, large-file
boundaries, leaks, Windows CRLF policy, strict C17 equivalents and failure
injection.

## 10. Decisions requiring owner approval

Module/header names, syntax, handle type, error model, encoding, text/binary
mode, close semantics, path policy, flushing, large-file type, sandboxing,
metadata status and reference examples.
