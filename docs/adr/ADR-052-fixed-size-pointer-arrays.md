# ADR-052: Fixed-size pointer arrays

- **Status:** **Approved and implemented (DO015 Phase C)**
- **Date:** 2026-12-12
- **Related:** ADR-031, ADR-036, ADR-037, ADR-042, ADR-049, ADR-051

## Decision

Fixed-size arrays may have typed pointer elements:

```c
Pointer<integer> refs[3];
```

This extends the existing fixed-array type and aggregate-copy architecture. It
does not introduce a container abstraction, array decay or general generics.

- Every pointer element must be explicitly initialized with null or a compatible
  typed pointer. Omitted initializers and implicit default construction are
  rejected.
- Incompatible pointer element types and integer-to-pointer conversion are
  rejected.
- Reads, writes, address-taking, pointer-to-pointer mutation and fixed-array
  bounds checking use the existing array mechanisms.
- Copying is shallow: pointer values are copied, pointees are not copied,
  allocated or released.
- Pointer arrays may be parameters, returns, structure fields and nested
  multidimensional fixed arrays under existing aggregate rules.
- Pointer arrays do not require the memory module unless their elements or
  expressions use memory-module operations.
- Aggregate pointer provenance covers pointer arrays, copies, element writes,
  aliases and returns, rejecting known local-address escapes.
- Layout uses the authoritative 8-byte pointer size/alignment. Array wrappers
  emit size, alignment and data-offset assertions.

## Deferred

Dynamic arrays, array decay, unrestricted pointer arithmetic, general interior
pointer indexing and ownership/borrowing types remain deferred.
