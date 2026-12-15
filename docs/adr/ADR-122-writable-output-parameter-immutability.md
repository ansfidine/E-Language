# ADR-122: Writable-output parameter immutability

- **Status:** Accepted — DO024 Gate A
- **Date:** 2026-12-15
- **Related:** ADR-109, WRITABLE_POINTER_PROVENANCE.md

## Decision

A parameter classified as a writable output must retain its caller-provided
address for the whole function. Direct or indirect reassignment and taking its
address are rejected with `E-T0105`. Direct addresses and approved nested
forwarding remain supported. Runtime null guards remain defensive only.

## Consequences

Previously accepted functions that reassign output parameters become compile-time
failures. General pointer aliasing/arithmetic remains outside the model.
