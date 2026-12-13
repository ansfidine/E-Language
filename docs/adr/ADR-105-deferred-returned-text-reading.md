# ADR-105: Deferred returned-text reading

- **Status:** Proposed deferral (DO022)
- **Date:** 2026-12-13
- **Related:** ADR-091, ADR-102

## Decision

Ultra-simple `define string content = read("report.txt")` and analogous
`input()`-returning-text syntax are not implemented in DO022. Returned storage
ownership, release, failure/empty distinction, escape, aggregate storage and
assignment semantics remain unresolved. No implicit GC or hidden ownership is
introduced. DO022 uses explicit owned destinations.
