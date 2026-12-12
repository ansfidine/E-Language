# ADR-067: Extended typed memory operations

- **Status:** **Approved and implemented (DO017)**
- **Date:** 2026-12-12
- **Related:** ADR-041, ADR-045, ADR-047, ADR-050, ADR-051

## Decision

The authoritative `elib.memory` module adds:

- `MemoireTaille`/`MemorySize(pointer) -> long`
- `MemoireCopier`/`MemoryCopy(destination, destinationOffset, source,
  sourceOffset, count) -> void`
- `MemoireDeplacer`/`MemoryMove(...) -> void`
- `MemoireRemplir`/`MemoryFill(destination, offset, count, value) -> void`

All operations use exact registered allocation bases, canonical element
identity, element size and alignment. Element offsets/counts use the existing
signed 64-bit `long`. Ranges are validated with subtraction rather than
overflowing addition. `MemoryCopy` rejects overlap; `MemoryMove` uses
`memmove` semantics; `MemoryFill` performs typed value assignment, never byte
pattern filling.

`MemorySize` reports registered bytes, not logical collection length. Null and
unrepresentable sizes are controlled errors. Copy/move/fill initially reject
pointer-containing aggregate elements and dynamic-array descriptors to avoid
bypassing provenance and copy restrictions.

## Pending

Exact null/zero-count behavior, return conventions, permanent signatures,
pointer-containing element support and initialization guarantees remain owner
decisions. DO017 documents the implemented conservative behavior rather than
claiming a completed ownership or initialization tracker.
