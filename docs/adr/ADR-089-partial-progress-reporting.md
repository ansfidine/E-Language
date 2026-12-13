# ADR-089: Partial-progress reporting

- **Status:** Accepted (DO020); implementation follows in Gates C–E
- **Date:** 2026-12-13
- **Related:** ADR-087, ADR-088

## Decision

`FileWrite(Pointer<File>, string, Pointer<long>)` initializes the output to zero,
increments it only after confirmed native progress and reports bytes, never
Unicode characters. The count never exceeds the requested length and remains
available after a recoverable partial failure. Zero progress with remaining data
stops with an I/O status.

A successful write does not imply durable storage. The beginner helper remains
boolean and does not expose progress.
