# ADR-106: Standard-input architecture proposal

- **Status:** Proposed — pending Gate D approval (DO022)
- **Date:** 2026-12-13
- **Related:** ADR-081, ADR-094, STANDARD_INPUT_CONTRACT_DO022.md

## Proposal

Add `elib.input` with `saisie.eh`/`input.eh` and beginner
`saisir/input(Pointer<DynamicString>) -> boolean`. One logical line replaces the
destination on success; empty line succeeds, EOF fails without mutation, LF/CRLF
are stripped, standalone CR/NUL are content. A fixed read-ahead buffer preserves
surplus lines. Invalid UTF-8 or over-limit input is consumed/drained and returns
false. Maximum line is 1 MiB. Advanced status input is deferred.
