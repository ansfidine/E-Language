# ADR-095: Owned-string ownership and lifetime

- **Status:** Accepted and implemented (DO021)
- **Date:** 2026-12-13
- **Related:** ADR-094, ADR-096

## Decision

Dynamic strings are non-copyable. The compiler rejects copy initialization,
assignment, by-value parameters/returns, resource-containing aggregates,
resource-pointer fields/arrays and nested pointers. `Pointer<DynamicString>` is
the authorized non-owning mutation access form. Query/display accept existing
variable identifiers only. A creation result must initialize a supported local
resource declaration.

Allocation failure is recoverable and preserves content, length, capacity,
allocation identity and registry state. Corrupted/stale descriptors are fatal.
