# ADR-101: Deferred borrowed views and text input

- **Status:** Accepted for DO021
- **Date:** 2026-12-13
- **Related:** ADR-091, ADR-094, BORROWED_TEXT_VIEW_PROPOSAL.md

## Decision

DO021 does not implement public borrowed text views, runtime concatenation,
Unicode indexing/graphemes/normalization, general formatting, file reading,
`FileEnd`, standard input, binary APIs or FFI exposure of string storage.

Future views must identify their backing storage, carry byte offset/length and
not outlive or survive mutation/reallocation/free/scope invalidation. File
reading and standard input require separate ownership/error contracts.
