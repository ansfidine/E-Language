# ADR-085: Restricted resource ownership and lifetime

- **Status:** Accepted (DO020); implementation follows in Gates C–E
- **Date:** 2026-12-13
- **Related:** ADR-083, ADR-086

## Decision

Resources are non-copyable and cannot be passed or returned by value, stored in
structures/fixed arrays/dynamic arrays, processed by raw memory operations or
converted to integers/pointers. `Pointer<File>` is the authorized non-owning
access form, including cross-module function parameters. Resource-pointer
aggregates, nested resource pointers and resource-pointer returns are rejected.

Closing through an alias resets the same resource variable; later operations
return `FileUnsupportedOperation` rather than retaining a usable stale handle.
DO020 does not claim a general borrow checker. Unsupported lifetime patterns are
conservatively rejected.
