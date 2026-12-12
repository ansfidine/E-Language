# ADR-069: Stable extended-memory contracts

- **Status:** **Approved and implemented (DO018)**
- **Date:** 2026-12-12
- **Related:** ADR-067, ADR-068

## Decision

The extended `elib.memory` contract is stable for DO018:

- `MemoireTaille`/`MemorySize(pointer) -> long` returns registered allocation
  bytes.
- `MemoireCopier`/`MemoryCopy(destination, destinationOffset, source,
  sourceOffset, count) -> void` requires non-overlapping nonempty ranges.
- `MemoireDeplacer`/`MemoryMove(...) -> void` permits overlap and otherwise
  follows copy validation.
- `MemoireRemplir`/`MemoryFill(destination, offset, count, value) -> void`
  performs typed value assignment.

Approved failure behavior:

| Operation | Null |
|---|---|
| `MemoryFree` | no-op |
| `MemorySize` | controlled diagnostic |
| `MemoryCopy` | controlled diagnostic |
| `MemoryMove` | controlled diagnostic |
| `MemoryFill` | controlled diagnostic |

Zero-count copy/move/fill still validate allocation identity, canonical element
type, layout, offset/count non-negativity and range. `offset == allocationCount`
is valid for a zero-length range; `offset > allocationCount` is invalid. After
validation, zero count performs no modification.

Negative/out-of-range values, overlap violations, type/layout mismatches,
interior/unregistered bases and unrepresentable sizes are controlled errors.
Pointer-containing aggregate copy/fill elements and dynamic-array descriptors
remain rejected.

## Pending

Pointer-containing element support, initialization tracking, native external
memory adoption and broader C interoperability remain pending.
