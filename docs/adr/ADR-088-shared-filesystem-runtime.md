# ADR-088: Shared native filesystem runtime

- **Status:** Accepted (DO020); implementation follows in Gates C–E
- **Date:** 2026-12-13
- **Related:** ADR-078, ADR-083, ADR-087

## Decision

The beginner and advanced APIs share one native runtime for path validation,
native conversion, open/write/close, existence/size queries, error mapping and
the resource registry. POSIX uses `open/write/close/fstat/stat`; Windows uses
wide-character `CreateFileW/WriteFile/CloseHandle/GetFileSizeEx/
GetFileAttributesW`.

The file runtime is emitted only when `elib.file` is imported and exactly once
when combined with memory/collection runtimes. Relative paths resolve against
the application working directory. No sandbox, atomic replacement, durability
sync or TOCTOU protection is claimed.
