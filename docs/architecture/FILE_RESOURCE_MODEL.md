# Native File Resource Model

**Status:** Implemented subset (DO020). Opaque resources, generation identities,
restricted pointers, explicit initialization and closure, and debug leak
reporting are implemented. Exact public signatures are in
`FILE_API_CONTRACT_DO020.md`.

## Descriptor

The internal C descriptor is intentionally opaque and not an external ABI:

```c
typedef struct {
    uint32_t magic;
    uint32_t state;
    uint32_t identity;
    uint32_t mode;
    int64_t slot;
} ec_file;
```

Native handles live only in the runtime registry. E source cannot read, write or
construct descriptor fields. `FileInit()` returns a valid closed/reset resource;
zero-initialized or corrupted descriptors are rejected at runtime.

## Identity and generation

Each registry slot has a generation counter. A successful reservation increments
the generation and the resource stores the new identity. Closing releases the
slot but preserves its generation, so a stale copy cannot become valid when the
slot is reused. A slot whose generation reaches `UINT32_MAX` is retired instead
of wrapping to an identity that could alias an older live resource.

The supported lifecycle is:

```text
UNINITIALIZED -> FileInit -> CLOSED/RESET
CLOSED/RESET -> FileOpen -> OPEN
OPEN -> FileClose -> CLOSED/RESET
```

Failed opens leave the resource valid and closed. Opening an already open
resource returns `FileUnsupportedOperation` without replacing its handle.

## Ownership

The resource is not copyable. DO020 rejects:

- resource assignment and declaration copies;
- by-value resource parameters and returns;
- structures, fixed arrays and dynamic arrays containing resources;
- structures, fixed arrays and dynamic arrays containing `Pointer<File>`;
- nested `Pointer<Pointer<File>>` and arbitrary resource-pointer aliases;
- raw memory operations over resource storage;
- integer/pointer conversions and arbitrary construction.

`Pointer<File>` is the approved non-owning access form for local calls and
cross-module function parameters. A function cannot return a resource pointer;
lifetime escape is rejected. Closing through a valid pointer resets the same
resource variable, so later operations return `FileUnsupportedOperation`.

## Modes and state

Implemented mode values are `ReadMode`/`ModeLecture` (1),
`WriteMode`/`ModeEcriture` (2) and `AppendMode`/`ModeAjout` (3). Read opens an
existing file; write creates/truncates on open; append uses native append.
`FileWrite` rejects a read-mode resource. The native runtime validates the mode
independently of the compiler.

## Registry

The registry stores generation, state, mode, native handle, opening source
location and DO022 read state (EOF, read-failure, bounded pending UTF-8 bytes).
Read state is reset on close/reopen and never shared between resources. It grows geometrically, reuses empty slots, retires exhausted
generations and rejects stale identities. Registration is reserved before a
destructive native open; a registry failure therefore avoids avoidable file
creation/truncation. If commit fails after native acquisition, the handle is
closed and the reservation released, but an operating-system truncation that
already happened cannot be rolled back.

Debug builds register an `atexit` leak report with resource identity, source
location, mode and state. Native handles are never printed. Release builds do
not emit leak diagnostics. Process termination is not explicit closure.

## Close failure

On close failure the registry entry is released and the E resource reset. The
failed native handle is not retried or left available for ordinary use. The
caller receives `FileCloseError`; repeated close of the now-reset resource is a
successful no-op.

Debug accounting distinguishes a close error reported after the native handle
was actually released from an unresolved-ownership failure where the native
close was not safely completed. The latter increments an internal unresolved
counter reported at debug exit; it never reactivates the E resource.

## Invariant classification

One authoritative descriptor validator checks magic, state, identity, mode,
slot and registry generation/mode consistency for every operation. Corrupted
descriptors, stale identities, invalid generation/slot values and impossible
registry states are controlled fatal diagnostics (`E-R0026`–`E-R0028`). Valid
closed-resource misuse, open-already-open, read-only writes and other ordinary
state errors remain recoverable `FileUnsupportedOperation`/status results.
Null resource addresses are controlled null dereference diagnostics (`E-R0012`).
Malformed reset descriptors are never accepted as successful repeated close.

## Security boundary

Resources are not a sandbox. Runtime paths follow OS permissions; no project-root
confinement, allow-list, symlink protection, TOCTOU protection or atomic
replacement is claimed. See `FILE_LIBRARY.md` for path, mode and query semantics.

## Deferred

Public reading, `FileEnd`, dynamic string results, binary APIs, seeking, locking,
durability, deletion/renaming, directory management, FFI exposure and a stable
external resource ABI remain deferred.
