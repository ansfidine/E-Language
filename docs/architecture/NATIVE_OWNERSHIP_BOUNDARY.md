# Native Ownership Boundary — DO024 Proposal

**Status:** Implemented under the approved Gate C contract (DO024).

- No implicit allocation, deallocation, ownership transfer or hidden copy occurs
  across the native boundary.
- Scalar calls transfer values only. E file, string, collection, memory-registry
  and mathematical-status descriptors are not exposed.
- Native pointers, native strings and native allocation transfer are deferred.
- E memory-release operations must never be applied to native allocations.
- Native code may retain no E pointer in the initial scalar-only ABI.
- External code has full process privileges and is not sandboxed; the compiler
  cannot guarantee its memory or side-effect behavior.

Future pointer/string ownership requires a separate owner-approved contract with
lifetime, mutability, allocation and release rules.
