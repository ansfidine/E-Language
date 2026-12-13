# ADR-099: String comparison and direct display

- **Status:** Accepted and implemented (DO021)
- **Date:** 2026-12-13
- **Related:** ADR-096, ADR-100

## Decision

`StringCompare` accepts two owned dynamic-string identifiers and returns
-1/0/1 using unsigned-byte lexicographic ordering, with embedded NUL significant
and no normalization/locale collation. Mixed immutable/owned comparison is
deferred.

Direct `display message`/`afficher message` accepts a dynamic-string identifier,
writes exact bytes with the existing one-newline console rule, allocates nothing,
does not truncate at NUL and does not transfer/release ownership.
