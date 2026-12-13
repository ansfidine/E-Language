# ADR-097: Recoverable string allocation failures

- **Status:** Accepted and implemented (DO021)
- **Date:** 2026-12-13
- **Related:** ADR-094, ADR-096

## Decision

Text storage reuses the shared recoverable memory allocation cores and registry.
Growth prepares fallible registry metadata first, preserves the original
allocation/content on failure, checks all length/capacity/terminator arithmetic
and returns false for expected allocation failures. Empty strings require no
heap allocation. Debug leak reporting reuses the memory runtime.
