# ADR-084: Generation-based resource identity

- **Status:** Accepted (DO020); implementation follows in Gates C–E
- **Date:** 2026-12-13
- **Related:** ADR-083, ADR-085

## Decision

Registry slots carry a generation. Each successful reservation increments the
generation and stores it in the opaque descriptor. Slot reuse therefore cannot
reactivate a stale identity. A slot whose generation reaches `UINT32_MAX` is
retired instead of wrapping. Registry expansion and reservation failures occur
before native open where possible; commit failures close the native handle and
release the reservation.

The registry is not a public ABI and is not thread-safe in DO020.
