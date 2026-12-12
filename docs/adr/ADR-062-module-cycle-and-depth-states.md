# ADR-062: Module cycle states and import-depth accounting

- **Status:** **Approved and implemented (DO017)**
- **Date:** 2026-12-12
- **Related:** ADR-053, ADR-060, ADR-061

## Decision

Module resolution uses explicit unvisited / visiting / completed traversal
state. The real dependency chain is retained for diagnostics. An implementation
may import its own associated header; a header importing itself, a two- or
three-module cycle, a dependency importing the root module, equivalent-path
cycles and symbolic-link alias cycles are rejected.

Topological sorting independently rejects any remaining cyclic graph. Valid
diamond graphs are accepted and deduplicated by canonical identity.

Depth is the number of dependency edges from the root module. Root is depth
zero; every module-to-module import increments exactly once, regardless of
whether the target is a header scan or a cached dependency. Automatic
implementation-to-own-header association is not a dependency edge.

After traversal, a reverse topological longest-path pass validates every
module depth. A dependency first loaded through a short path therefore cannot
hide an excessively deep alternate path. The internal default remains 64 edges.

## Consequences

Depth 64 is accepted; depth 65 is rejected. Cached modules remain subject to
the same limit as newly loaded modules.
