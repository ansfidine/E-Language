# ADR-071: Heap initialization tracking remains a proposal

- **Status:** **Proposed — investigation only (DO018)**
- **Date:** 2026-12-12
- **Related:** ADR-041, ADR-047, ADR-067, ADR-069

## Decision

DO018 investigates bounded heap initialization tracking but does not enable a
mandatory initialization-checking language policy. `MemoryAllocate` continues
to produce uninitialized storage, and the programmer remains responsible for
initializing elements before reading them.

The investigation in `docs/architecture/HEAP_INITIALIZATION_TRACKING.md`
evaluates static tracking, per-element bitmaps, range tracking, hybrids and
debug-only instrumentation. It measures an isolated prototype and recommends a
future hybrid/debug-first approach subject to owner approval.

## Consequences

No new public syntax, runtime overhead or release-mode diagnostic is introduced.
Any future tracking design must be failure-atomic with the allocation registry,
bounded, and must not describe uninitialized source copies as initialized.
