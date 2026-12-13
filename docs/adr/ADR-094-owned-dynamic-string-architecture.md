# ADR-094: Owned dynamic-string architecture

- **Status:** Accepted and implemented (DO021)
- **Date:** 2026-12-13
- **Related:** ADR-091, ADR-093, STRING_API_CONTRACT_DO021.md

## Decision

`elib.string` provides `TexteDynamique`/`DynamicString` as an opaque,
explicitly owned UTF-8 text type distinct from immutable `texte`/`string`.
Creation is allocation-free and yields valid empty text with zero length and
capacity. Append/reserve grow explicitly; clear retains capacity; free releases
and resets. Storage is never exposed as an unrestricted pointer and the
descriptor is not a stable external ABI.

The exact approved operations are create, append, length, capacity, reserve,
clear, free and compare, plus direct display of a dynamic-string identifier.

## Consequences

No automatic conversion, concatenation, destruction, GC or borrowed public view
is introduced. Exact signatures are frozen in the DO021 contract.
