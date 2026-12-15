# ADR-128: Scalar-only initial native boundary

- **Status:** Proposed — pending Gate C owner approval (DO024)
- **Date:** 2026-12-15
- **Related:** ADR-127, NATIVE_OWNERSHIP_BOUNDARY.md

## Proposal

DO024 initially supports scalar values only. Native pointers, strings, arrays,
struct-by-value, unions, bitfields, callbacks, function pointers, variadics,
vectors and unrestricted native allocations are deferred. No E resource or
registry descriptor crosses the boundary. No implicit ownership transfer, copy
or release occurs.
