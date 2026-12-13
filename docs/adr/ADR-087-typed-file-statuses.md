# ADR-087: Typed file-operation statuses

- **Status:** Accepted (DO020); implementation follows in Gates C–E
- **Date:** 2026-12-13
- **Related:** ADR-080, ADR-086, ADR-089

## Decision

Advanced operations return a restricted `FileStatus` value with ten bilingual
constants: success, invalid path, not found, access denied, resource exhausted,
I/O error, close error, unsupported operation, invalid kind and size overflow.
Statuses compare only with `==`/`!=`, are read-only, and are not integers or
truthy conditions.

Expected filesystem failures are recoverable. Compiler-unsupported constructs
are rejected statically; runtime null/stale/corrupt/mode misuse returns
`FileUnsupportedOperation` in DO020 rather than a fatal process exit. No global
last-error, exceptions or general `Result<T>` is introduced.
