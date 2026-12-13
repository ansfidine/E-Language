# ADR-098: String clear, free and reuse

- **Status:** Accepted and implemented (DO021)
- **Date:** 2026-12-13
- **Related:** ADR-094, ADR-095

## Decision

Clear sets logical length to zero while retaining allocated capacity; it is not
secure erasure. Free releases owned storage and resets to valid empty with zero
capacity. Repeated valid free is safe. A reset string may be appended again.
Stale/corrupted descriptors remain fatal.
