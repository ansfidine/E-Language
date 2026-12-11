# ADR-045: Canonical runtime type identities

- **Status:** **Implemented (DO014 Phase A)**
- **Date:** 2026-12-11
- **Related:** ADR-010, ADR-036, ADR-039, ADR-041, ADR-046

## Context

DO013 derived allocation type tags by recursively rendering a textual type
signature and hashing it. That expanded complete nested structure definitions,
could grow exponentially for shared dependencies, required intermediate
allocations outside the generated-C writer, treated hash equality as type
equality and could not represent recursive structures safely.

## Decision

- Every interned semantic type has one dense `TypeIdentity` derived from its
  `TypeId` within the current compilation.
- Identity zero is reserved for "no allocation type".
- Primitive identities are canonical by primitive index.
- Structures use nominal `StructId` identity; separately declared structures
  remain different even when their fields are structurally identical.
- Pointer identities reference the pointer's own `TypeId`; the pointee is not
  expanded into the runtime identity.
- Array identities are interned by element identity and length.
- Recursive structures require no recursive identity expansion.
- The runtime registry compares the exact integer identity, never a hash.
- Generated C receives the identity as a `uint64_t` constant.

## Identity layers

| Layer | Scope | Stability |
|---|---|---|
| Compiler `TypeId` | One analysis session | Internal, deterministic for the same HIR |
| `StructId` | One compilation | Nominal, declaration-order based |
| `TypeIdentity` | One generated program | Exact and collision-free within that program |
| Diagnostic type name | Localized human display | Not an identity |
| Future cross-module/ABI identity | Not implemented | Not claimed |

Memory addresses of compiler-internal Rust objects are never used as persistent
identities.

## Consequences

No recursive textual expansion, no hash-collision ambiguity and bounded
identity generation. Identities are not stable across separately compiled
modules or compiler versions; cross-module ABI identity remains future work.
