# ADR-103: Incremental UTF-8, EOF and pending bytes

- **Status:** Proposed — pending Gate B owner approval (DO022)
- **Date:** 2026-12-13
- **Related:** ADR-096, ADR-102

## Proposal

Each file resource may retain a fixed 1–3 byte UTF-8 continuation buffer so native
chunk boundaries never expose incomplete text. Pending state is per-resource,
reset on close/reopen, and never appended incompletely. EOF is observed through
a non-consuming `FileEnd` query; empty file and zero-byte request are distinct.
Invalid/truncated encoding returns a proposed `FileInvalidEncoding` status and
preserves destination content. A proposed `FileRequestTooSmall` status handles
delivery limits smaller than the next complete scalar. No rollback of native
position is promised.
