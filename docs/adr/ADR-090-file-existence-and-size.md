# ADR-090: File existence and size contracts

- **Status:** Accepted (DO020); implementation follows in Gates C–E
- **Date:** 2026-12-13
- **Related:** ADR-087, ADR-088

## Decision

`FileExists(path, Pointer<boolean>)` returns success/true for an existing object,
success/false for a confirmed absent target, and an error status for invalid,
inaccessible or unclassifiable paths. Directories count as existing; symlinks
follow their target; a dangling symlink is absent on POSIX. Existence is not a
reservation.

`FileSize(Pointer<File>, Pointer<long>)` uses native metadata (`fstat` or
`GetFileSizeEx`), preserves file position, rejects nonregular objects with
`FileInvalidKind` and returns `FileSizeOverflow` when the size does not fit
signed 64-bit `long`. Output is initialized on failure.
