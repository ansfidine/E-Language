# ADR-110: Lossless file-read recovery

- **Status:** Accepted — DO023 Gate A/B, owner-approved architecture D03/D04/D09
- **Date:** 2026-12-14
- **Related:** ADR-102, ADR-103, FILE_READ_RECOVERY_MODEL.md

## Decision

Each open read resource owns a bounded 64 KiB recovery buffer. Complete
undelivered text and incomplete UTF-8 scalars remain in this buffer across
recoverable native failures and destination allocation failures. Destination
reservation occurs before committing buffered bytes. A call that commits bytes
does not also perform a native read. `FileEnd` is false while retained bytes
exist.

## Consequences

Retries cannot silently omit or duplicate consumed bytes. The buffer is freed on
close/release. Allocation failure cannot lose already-consumed native data
because the resource buffer already exists. Advanced reading has no arbitrary
64 MiB limit; beginner reading remains bounded at 64 MiB.
