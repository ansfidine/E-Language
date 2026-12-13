# ADR-078: Path-based file writing

- **Status:** **Approved (DO019; implementation follows in this branch)**
- **Date:** 2026-12-13
- **Related:** ADR-016, ADR-077, ADR-079

## Decision

`ecrire(path, content)` / `write(path, content)` creates or truncates a file and
writes the exact UTF-8 byte length, without an implicit newline. Empty content is
valid. It closes the file and returns true only when writing and closing succeed.
Recoverable failures return false; partial writes track progress; zero progress
stops retrying. Relative paths use the application working directory.

Paths reject embedded NULs and invalid UTF-8. Windows uses wide-character
filesystem APIs; POSIX uses UTF-8 bytes with OS permissions. No atomic
replacement, rollback, durability synchronization or sandbox is promised.
