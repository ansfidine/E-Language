# ADR-057: Native multi-file compilation strategy

- **Status:** **Approved and implemented (DO016)**
- **Date:** 2026-12-12
- **Related:** ADR-001, ADR-021, ADR-044, ADR-053, ADR-055

## Decision

DO016 uses strategy A:

- resolve all local modules into one semantic project;
- emit one deterministic C17 translation unit;
- compile and link that unit into one native executable.

Consequences:

- One logical runtime instance, including one live-allocation registry.
- Cross-module pointers, allocation, reallocation, release and checked indexing
  share canonical metadata.
- `#line` mappings select the original module source per function.
- Generated C remains self-contained and does not need the E compiler at runtime.
- `ec translate` emits one C file.

Physical separate compilation, `.eo` object artifacts, incremental builds and
multiple generated C files remain deferred and are not claimed.
