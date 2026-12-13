# ADR-112: Beginner and advanced read size policy

- **Status:** Accepted — DO023 Gate A, owner-approved architecture D06/D08
- **Date:** 2026-12-14
- **Related:** ADR-104, FILE_READING_CONTRACT_DO022.md

## Decision

Beginner complete-file `read`/`lire` enforces a 64 MiB logical limit before
excessive staging growth and uses a four-byte boundary probe. A 64 MiB file is
accepted; one byte or a multibyte scalar beyond it fails while preserving the
original destination. Advanced `FileRead` has no arbitrary 64 MiB destination
limit; it is bounded by signed 64-bit lengths, checked capacity arithmetic,
`size_t` representability, available memory and per-call requests.

## Consequences

The beginner contract and implementation agree. Peak beginner staging is the
64 MiB result plus bounded probe/native storage. Advanced callers control
requests and loops and cannot rely on a hidden destination cap.
