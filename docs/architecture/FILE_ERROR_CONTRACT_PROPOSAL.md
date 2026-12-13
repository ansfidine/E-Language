# File Error Contract Proposal

**Status:** Proposed only. The implemented `ecrire`/`write` boolean helper uses
false for recoverable expected failures and does not expose causes.

## Alternatives

### A — Boolean plus explicit error output

```c
/* Proposed */
function boolean FileWrite(File file, string text, Pointer<FileError> error);
```

Advantages: preserves simple success test and exposes detail. Risks: output
parameter ownership/nullness, extra syntax, partial progress.

### B — Typed status return

```c
/* Proposed */
function FileStatus FileWrite(File file, string text);
```

Advantages: single stable value, bilingual status constants, easy nesting.
Risks: new restricted status type, callers may ignore status, status-to-boolean
conversion policy.

### C — Resource/context status query

```c
/* Proposed */
define boolean ok = FileWrite(file, text);
define FileStatus status = FileStatus(file);
```

Advantages: retains boolean signatures. Risks: threading/reentrancy, nested
operations and global-last-error confusion. This alternative is not recommended
unless resource-scoped and explicitly documented.

## Evaluation criteria

Error lifetime, threading, nested calls, cleanup failures, partial progress,
EOF vs zero-byte success, missing files, permissions, invalid/native paths,
portability of native codes, bilingual rendering and interaction with path-based
writing.

## Recommended direction (pending)

Prefer a restricted typed status value (B) plus explicit progress/error output
only where partial progress matters. Do not introduce exceptions or general
`Result<T>`. Path helper remains boolean. The decision package must approve the
status type/names and whether wrong-mode operations are recoverable or
diagnostic.

## Classification

Recoverable expected failures: missing file, permission denied, invalid path,
unavailable resource, resource exhaustion, disk full, native read/write/close
failure, unrepresentable size. Controlled diagnostics: invalid identity,
corrupted/reset descriptor misuse, ownership duplication, registry invariant
failure, and wrong mode according to the final contract.

## Cleanup and partial progress

If write fails after partial progress, retain/report the completed byte count or
a status distinguishing partial from total failure. If close also fails, the
overall operation must not become success. No rollback is promised.
