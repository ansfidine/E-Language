# ADR-104: Beginner complete-file reading proposal

- **Status:** Proposed — pending Gate B owner approval (DO022)
- **Date:** 2026-12-13
- **Related:** ADR-102, ADR-105

## Proposal

`lire`/`read(path, Pointer<TexteDynamique/DynamicString>) -> boolean` reads one
complete file through the shared reading core, validates UTF-8, enforces a
64 MiB logical-text limit, checks native closure and replaces the destination
only on complete success. Empty files succeed with empty content. Every failure
preserves existing destination content/length/capacity/allocation identity.
Transactional staging may advance native position; no snapshot or rollback
promise is made.
