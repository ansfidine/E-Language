# ADR-102: File-reading architecture proposal

- **Status:** Proposed — pending Gate B owner approval (DO022)
- **Date:** 2026-12-13
- **Related:** ADR-083, ADR-087, FILE_READING_CONTRACT_DO022.md

## Proposal

Extend `elib.file` with advanced `FileRead(Pointer<File>,
Pointer<DynamicString>, long, Pointer<long>) -> FileStatus`,
`FileEnd(Pointer<File>, Pointer<boolean>) -> FileStatus` and beginner
`read(string, Pointer<DynamicString>) -> boolean`. Advanced reads append complete
validated UTF-8 units; beginner reads replace the destination only after complete
successful reading/closure. Requested bytes limit delivered bytes, not native
consumption; completed bytes count committed destination bytes.
