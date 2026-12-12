# ADR-046: Hash-based live-allocation registry

- **Status:** **Implemented (DO014 Phase A)**
- **Date:** 2026-12-11
- **Related:** ADR-041, ADR-045, ADR-047

## Context

The DO013 registry stored records in a linear array and scanned every live
allocation for lookup, removal and leak reporting. That is correct but not
efficient for ordinary workloads or thousands of live allocations.

## Decision

- Use a portable C17 open-addressing hash table keyed by live base address.
- Use `uintptr_t` only for internal address hashing under the supported 64-bit
  native ABI; E Language does not expose pointer-to-integer conversions.
- Keep **combined live + tombstone occupancy** at or below 75% of a
  power-of-two capacity before insertion.
- Resolve collisions by linear probing with bounded probing.
- Use tombstones for deletion and reuse them on later insertion.
- Separate capacity preparation, lookup, reserved insertion, removal,
  transactional rehashing and consistency validation. Reserved insertion never
  allocates, rehashes or invokes fallible metadata preparation.
- Grow and compact by transactional rehash: allocate and populate a new table,
  then swap; any failure leaves the old table and all records valid.
- Perform all reallocation-related metadata preparation before native `realloc`,
  reacquire the record after relocation, snapshot non-expired metadata, then call
  realloc exactly once. A successful realloc updates bookkeeping without a
  fallible metadata allocation after the old allocation has ceased to exist.
- Do not compare the returned pointer with the expired original pointer. Retire
  the old slot by index, clear its expired pointer representation and insert the
  newly returned valid pointer.
- Validate element size and alignment as well as canonical type identity before
  native reallocation, including zero-count release.
- Preserve the old record and contents on native reallocation failure.
- Keep the registry active in debug and release.
- Capacity arithmetic is checked; no arbitrary small allocation-count limit is
  introduced.

## Test-only fault injection

Generated C compiled with the internal `EC_MEMORY_TEST_FAULTS` macro can
deterministically fail registry metadata allocation, user allocation and user
reallocation, force moving or same-address reallocation, force a rehash during
reallocation preparation, and run registry consistency checks. The macro is
never enabled for ordinary programs, is not a public E Language API and
introduces no environment-variable control in production.

## Measured performance

Local measurement (Apple M4, macOS 27.0.1, Apple clang 21.0.0, `-O2`, single
process, `clock()` CPU time):

| Workload | Operations | Seconds | Operations/second |
|---|---:|---:|---:|
| Synthetic insert+lookup+remove, 200,000 keys | 600,000 | 0.017211 | 34,861,426 |
| Real allocate+lookup+free, 20,000 allocations | 60,000 | 0.004680 | 12,820,513 |

These are measurements of the generated registry on one machine, not a
theoretical complexity claim.

## Non-goals

Multithreading, lock-free operation, complete temporal memory safety and
cross-process registry stability.
