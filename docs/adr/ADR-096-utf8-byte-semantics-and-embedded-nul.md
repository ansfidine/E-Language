# ADR-096: UTF-8 byte semantics and embedded NUL

- **Status:** Accepted and implemented (DO021)
- **Date:** 2026-12-13
- **Related:** ADR-094, ADR-097

## Decision

Dynamic-string length and capacity are bytes. All operations use explicit
lengths; embedded NUL bytes are content. UTF-8 validity is enforced on append
and invalid UTF-8 returns recoverable false without mutation. No normalization,
Unicode indexing, grapheme segmentation or locale collation is introduced.
Comparison is unsigned-byte, case-sensitive and length-aware with -1/0/1.
