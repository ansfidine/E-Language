# ADR-068: Stable dynamic-array contracts

- **Status:** **Approved and implemented (DO018)**
- **Date:** 2026-12-12
- **Related:** ADR-066, ADR-067, ADR-070

## Decision

The public collection contract is stable for DO018:

| Operation | Arguments | Result |
|---|---|---|
| `TableauCreer<T>` / `ArrayCreate<T>` | zero initial capacity | `DynamicArray<T>` |
| `TableauAjouter` / `ArrayAppend` | `Pointer<DynamicArray<T>>`, `T` | `boolean` |
| `TableauTaille` / `ArrayLength` | non-copying descriptor access | `long` |
| `TableauCapacite` / `ArrayCapacity` | non-copying descriptor access | `long` |
| `TableauRedimensionner` / `ArrayResize` | `Pointer<DynamicArray<T>>`, `long`, `T` | `boolean` |
| `TableauLiberer` / `ArrayFree` | `Pointer<DynamicArray<T>>` | `void` |

- Creation remains allocation-free and zero-capacity only; nonzero initial
  capacity remains rejected.
- Append/resize evaluate their value/fill argument exactly once.
- Recoverable allocation/metadata failures return `false` and preserve the
  complete descriptor.
- Resize always initializes `[oldLength, newLength)` with the fill value and
  retains capacity when shrinking.
- Queries accept a direct descriptor variable or `PointerValue` of an approved
  descriptor pointer; arbitrary by-value descriptor expressions remain rejected.
- Release resets data/length/capacity, permits repeated empty release and allows
  reuse through append/resize. Stale descriptor pointers are not resurrected.
- Descriptor copying, by-value signatures, fields, fixed arrays, nested arrays,
  pointer-valued elements, pointer-containing structures and element addresses
  remain rejected.

## Pending

Nonzero creation failure policy, pointer-valued/nested elements, deep-copy/
ownership transfer and stable element addresses remain pending.
