# E Language — Technical Report — Development Order 015

**Branch:** `feature/do015-checked-pointer-indexing`  
**Base:** `9e1953f` (`feature/do014-recursive-structures`)  
**Status:** implementation and local verification complete; final tri-platform CI
and independent review are recorded below. No merge, tag, force-push or release
publication was performed.

## 1. Executive summary

DO015 corrected the DO014 memory-runtime defects, then added checked heap-pointer
indexing and fixed-size pointer arrays. Phase A reworked reallocation into an
explicit preparation/lookup/reserved-insertion transaction, removed expired
pointer evaluation, enforced combined live+tombstone occupancy, added
deterministic moving/same-address/failure tests and registry consistency models,
and removed unsupported expired-pointer double-release guarantees. Phase B added
zero-based `pointer[index]` access for exact live registered allocation bases with
mandatory null, registry, canonical type/layout, negative-index, bounds and offset
checks in debug and release. Phase C added fixed-size arrays of typed pointers
with explicit initialization and shallow copies. Phase D extended provenance
through indexing, pointer arrays, element writes and aliases.

Local results: **498 tests pass**, including **110 native execution tests**;
formatting, clippy, workspace build, ASan/UBSan, strict C17 reference examples and
the deterministic registry harness pass. The Phase A correction commit has its own
successful tri-platform CI gate.

## 2. Owner-approved architecture decisions

The owner approved all twelve DO015 decisions:

1. correct reallocation registry-index invalidation, expired-pointer comparisons
   and post-reallocation metadata allocation;
2. enforce combined hash-registry occupancy;
3. remove unsupported double-free guarantees from mandatory portable tests;
4. add deterministic moving/same-address reallocation, preparation failure and
   consistency tests;
5. implement checked pointer indexing for live registered allocation bases;
6. zero-based indexing with mandatory negative/out-of-bounds rejection;
7. indexed reads, writes and address-taking;
8. fixed-size arrays of typed pointers with explicit initialization and shallow
   copies;
9. defer unrestricted pointer arithmetic, ordering, subtraction and array decay;
10. defer a dedicated dynamic-array abstraction;
11. keep the four remaining memory-library operations deferred;
12. provide French, English and traditional C17 reference programs.

## 3. Starting branch and exact baseline SHA

- Official directory: `/Users/ansfidine/Desktop/Projects/E Language`.
- Starting branch: `feature/do014-recursive-structures`.
- Exact baseline: `9e1953f6013d5b9d6ce84390e450e3d1818ca1b3`.
- Working tree clean; local and remote matched; no duplicate directory/worktree.
- New branch: `feature/do015-checked-pointer-indexing`.

## 4. Baseline verification results

The DO014 baseline reported 484 tests and 101 native execution tests, with 0
failures and 0 skipped. DO014 CI runs `48822609713`, `48824524957` and
`48825269961` were green on Ubuntu, macOS and Windows. Local baseline
formatting, clippy, workspace build, tests and sanitizers were rerun before DO015
changes.

## 5. DO014 audit finding reconciliation

| Audit finding | DO015 resolution |
|---|---|
| Registry index could be stale after preparation rehash | Reacquire after every relocating operation; deterministic slot-relocation test |
| `resized == base` evaluated the expired pointer | Removed; old slot retired by index; new valid pointer registered |
| Reserved insertion internally prepared capacity | Separated non-allocating reserved insertion from preparation |
| Combined live+tombstone occupancy not enforced | Explicit 75% combined policy with checked arithmetic |
| Huge allocation not a deterministic failure test | Test allocator modes for move/same/fail and metadata faults |
| Double release on expired pointer presented as guaranteed | Removed from mandatory portable tests; retained as non-portable observation |
| DO014 report SHA was wrong and its Phase A gate was incomplete | Corrected SHA and recorded the missed gate explicitly |
| Post-realloc metadata allocation possible | All fallible preparation completes before native realloc; insertion is reserved |

## 6. Stale registry-index correction

Original sequence:

1. look up the record index;
2. perform capacity preparation, which may rehash and relocate records;
3. reuse the old index.

The corrected sequence validates the pointer, performs all preparation,
**reacquires** the record by the still-valid original pointer, revalidates the
canonical identity, snapshots metadata, and only then calls native realloc.
No registry-slot reference or table pointer is retained across preparation.

A deterministic harness chooses a live base whose slot changes under a larger
power-of-two mask, forces a rehash during preparation, verifies that the record
moved, and confirms that the reallocated record is found and consistent.

## 7. Expired-pointer correction

The runtime no longer compares the native realloc result with the original
pointer, hashes it, dereferences it or copies it into the new record. On success:

1. the old slot is retired by index;
2. retiring clears the expired pointer representation without reading it;
3. a new record is inserted using only the newly returned valid pointer and
   snapshotted non-expired metadata;
4. count, size, alignment, canonical identity, name and source location are
   updated.

Same-address and moving reallocations use the same path. Realloc failure leaves
the original record and contents untouched.

## 8. Registry reservation and insertion separation

The runtime now has explicit operations:

- capacity preparation;
- allocation-record lookup;
- reserved-capacity insertion;
- allocation-record removal;
- transactional rehashing;
- consistency validation.

Reserved insertion performs no allocation, rehash, capacity preparation or other
fallible metadata step. Allocation prepares capacity before `malloc`; reallocation
prepares capacity for the possible extra combined slot before native realloc.
An impossible reserved-insertion failure is treated as `E-R0016` invariant
failure, not a recoverable allocation failure.

## 9. Reallocation transaction implementation

Preparation:

1. validate pointer and canonical type;
2. validate count;
3. check size multiplication;
4. prepare sufficient combined capacity for the possible new key;
5. reacquire and validate the original record;
6. snapshot non-expired metadata;
7. complete all fallible metadata operations.

Native operation:

8. call native realloc exactly once.

Failure:

9. return null for ordinary native allocation failure;
10. preserve the original allocation;
11. preserve contents;
12. preserve the logical record.

Success:

13. retire the old slot without evaluating the expired pointer;
14. register the newly returned pointer;
15. update count/size;
16. preserve canonical identity;
17. return the new pointer.

Registry capacity may change during preparation even when native realloc later
fails; logical records remain correct.

## 10. Combined occupancy policy

Capacity is a checked power of two. The occupancy limit is
`capacity - capacity / 4` (75%). Preparation counts live records **plus**
tombstones plus pending insertion. Arithmetic is checked.

- If live entries no longer fit, capacity grows.
- If live entries fit but live+tombstones exceed the limit, the table compacts
  at the same capacity.
- If tombstones exceed one quarter of capacity, it compacts.
- Probing is bounded by capacity.
- Rehash is transactional and leaves the old table valid on failure.
- No full scan occurs during ordinary allocate/free/index operations.

Randomized tests exposed the previous separate live/tombstone check and confirmed
the combined-policy correction.

## 11. Deterministic allocator testing architecture

The internal `EC_MEMORY_TEST_FAULTS` build mode supports:

- native allocation failure;
- native reallocation failure;
- registry allocation/growth/compaction failure;
- forced moving reallocation;
- forced same-address reallocation for same-size/shrink;
- forced rehash during reallocation preparation;
- registry allocation counting;
- full registry consistency validation.

Moving mode allocates a new block, copies contents while the old pointer is still
valid, frees the old block, and returns the new valid pointer. Same-address mode
keeps the same live block for non-growing sizes. The controls are compile-time
only, absent from ordinary programs and not exposed through E.

## 12. Moving reallocation evidence

The harness allocates two integers, snapshots the old address as an integer,
forces moving reallocation to four elements, verifies the returned address is
different, verifies both contents, verifies registry lookup and consistency, and
releases the result. No expired pointer is evaluated; the address comparison uses
the pre-realloc integer snapshot and the new valid pointer.

## 13. Same-address reallocation evidence

A second case forces same-address same-size reallocation. It verifies the returned
valid pointer has the snapshotted address, contents are preserved, and registry
consistency holds. The runtime uses the same retire-and-reinsert path as moving
reallocation; no address equality branch exists.

## 14. Registry failure evidence

- User allocation failure returns null with no live record.
- Native reallocation failure returns null and preserves original pointer,
  contents, size, count, identity and discoverability.
- Registry growth failure preserves capacity, length, tombstones and records.
- Rehash/compaction failure preserves the old table.
- A forced preparation rehash relocates the record; reallocation still succeeds.
- A successful reallocation with sufficient capacity performs no registry
  metadata allocation.
- Reserved insertion never calls preparation.

## 15. Registry consistency evidence

`ec_memory_test_consistency` validates capacity, power-of-two form, live and
tombstone counts, combined occupancy, non-null live bases, unique bases, identity,
size, count, element size, alignment, every live lookup, cleared tombstones and
absence of invalid states. It runs after significant operations and after every
step of a fixed-seed randomized model.

The randomized model compares the registry against an independent table across
4,000 allocate/release/reallocate operations, with normal, moving, same-address
and failed reallocation modes. Thousands of live allocations also exercise growth,
collisions and removal.

## 16. Native lifetime test corrections

Mandatory tests no longer require `E-R0013` for a second release through an
expired pointer. The program is retained under
`tests/native/observations/nonportable_double_free_after_release.e` with a README
stating that any diagnostic is a platform observation, not a guarantee. The
sanitizer script no longer gates on it.

Retained valid tests cover null release, live unregistered/automatic storage,
interior release while the allocation is live, invalid reallocation, type/layout
mismatch and deterministic registry corruption.

## 17. Additional defects discovered

| Defect | Classification | Correction |
|---|---|---|
| Combined occupancy allowed live+tombstones above 75% | Confirmed | Combined policy and compaction/growth |
| Reallocation preparation did not reserve for a new key when insertion missed the retired tombstone | Confirmed by randomized model | Prepare for one additional combined slot |
| Tombstones retained expired base representations | Confirmed | Clear record fields without reading the expired pointer |
| Pointer-array alias write could bypass aggregate provenance | Confirmed | Root-storage resolution through pointer aliases |
| Heap-indexed assignment could store after RHS invalidated the destination | Confirmed | `E-T0062` conservative rejection for pointer-arg/memory RHS |
| DO014 report SHA/gate record | Documentation defect | Corrected |

No unconfirmed candidate is reported as a reproduced defect.

## 18. Phase A commit and CI gate

Phase A correction commit:
`5a523f0` — `fix(memory): correct reallocation transactions and combined registry occupancy`.

Independent CI run: [`48919780139`](https://github.com/ansfidine/E-Language/actions/runs/48919780139)
— Ubuntu, macOS and Windows all succeeded. Phase B began only after this gate.

Phase A local evidence: formatting, clippy, 484 tests, workspace build,
ASan/UBSan, deterministic runtime harness and strict C17 compilation all passed.

## 19. Checked pointer-indexing architecture

`pointer[index]` is a language operation, not a new ELib function. It is valid
only for an exact live registered allocation base. Fixed-array indexing remains a
separate path. Base and index evaluate exactly once, base first. Indexing requires
an explicit `memoire.eh`/`memory.eh` import; no implicit auto-import occurs.

## 20. Parser and AST changes

No new indexing grammar was added. The existing postfix `Index` AST node,
assignment-target expression path, address-of operand, member path and nested
index path are reused. Parser depth and expression limits are unchanged.

## 21. Semantic and HIR changes

HIR distinguishes `Index` (fixed array) from `HeapIndex { base, index, element_ty }`.
Semantic analysis checks the base type:

- fixed arrays use the existing constant bounds and type policy;
- pointers require a memory-module import and produce `HeapIndex`;
- a definitely automatic pointer base (`PointerOrigin::Local`) reports `E-T0061`;
- non-pointer/non-array bases use `E-T0035`;
- unsupported index types use `E-T0026`.

Heap indexing accepts the existing integer and character index policy. Constant
heap indices are not rejected statically because the allocation length is a
runtime registry property.

## 22. C17 lowering changes

Heap indexing lowers to one `ec_memory_index` call, materialized into a typed
pointer temporary before any read/write. This sequencing guarantees destination
validation before a right-hand expression. Fixed-array indexing continues to use
the array wrapper and `ec_check_index`. Pointer-array wrappers continue to use the
existing aggregate wrapper generation.

## 23. Runtime indexing validation

`ec_memory_index` validates, in deterministic order:

1. null (`E-R0012`, through `ec_null_check`);
2. exact live registered base (`E-R0017`);
3. canonical identity, element size and alignment (`E-R0018`);
4. non-negative and in-bounds index (`E-R0010`);
5. checked byte offset.

Only then does it compute the element address. It does not scan all allocations
for arbitrary interior addresses, create registry records or infer length from
the pointer type alone. It is emitted only with the memory runtime.

## 24. Diagnostic identifiers and localization

New diagnostics:

| Code | Meaning |
|---|---|
| `E-T0060` | Heap indexing requires an explicit memory-module import |
| `E-T0061` | Definitely automatic pointer is not a heap indexing base |
| `E-T0062` | RHS may release/reallocate the indexed destination |
| `E-R0017` | Invalid or unregistered heap indexing base |
| `E-R0018` | Heap indexing type/layout mismatch |

`E-R0010` and `E-R0012` retain their existing bounds/null meanings. All new
messages have English and French renderings and source locations. Validation
precedence is null, base, type/layout, bounds, offset.

## 25. Evaluation-order verification

Native tests verify base then index exactly once with side-effecting functions.
An out-of-bounds destination is validated before an RHS function call, whose
side effect does not execute. The HIR/lowering materializes the checked element
pointer before RHS evaluation. Short-circuit behavior is unchanged.

For a heap-indexed assignment whose RHS contains a pointer-argument call or a
memory release/reallocation, semantic analysis reports `E-T0062` and requires a
temporary. This is conservative but avoids storing through a destination that
may have been invalidated.

## 26. Indexed element address semantics

`PointerAddress(pointer[index])` uses the same checked element-address operation
and does not read uninitialized contents. It produces an ordinary typed pointer;
a nonzero index produces an interior pointer. No allocation, registry entry,
ownership relationship or independent lifetime is created.

## 27. Interior-pointer limitations

A nonzero interior pointer is not a valid `MemoryFree`/`MemoryReallocate` argument
and is not an independent indexing base; runtime registry validation rejects it
with `E-R0017`/`E-R0013`. Index zero may numerically equal the allocation base;
raw pointer identity cannot distinguish every derivation history. Address reuse,
stale interior pointers and complete use-after-free detection remain outside the
guarantee.

## 28. Pointer-array type-system implementation

Fixed arrays of typed pointers use the existing `Array(Pointer<T>, length)` type.
They support assignment, value copying, parameters, returns, structure fields,
multidimensional nesting and addressable elements under existing aggregate rules.
Different pointer element types or lengths remain distinct interned types; no
covariance or array decay is introduced. Recursive value-layout analysis still
stops at pointer edges.

## 29. Explicit initialization enforcement

Pointer arrays require exact element-count initializers with null or compatible
typed pointers. Missing elements, integer-to-pointer conversion, incompatible
target types and implicit default construction are rejected. Nested pointer arrays
and pointer arrays inside structures follow the same recursive explicit-init rule.
Pointer-free aggregate default initialization is unchanged.

## 30. Pointer-array shallow-copy semantics

Copying a pointer array copies pointer values. It does not copy pointees, allocate
storage, transfer ownership or release anything. Native tests mutate the pointee
through a copy and observe the original alias, then clear aliases explicitly.
Independent array storage and shared pointed-to objects are both verified.

## 31. Native ABI and layout assertions

Pointer elements contribute 8-byte size and alignment. A three-pointer array is
24 bytes before enclosing padding. Generated wrappers assert size, alignment,
data offset and element representation; enclosing structures assert their layout
and field offsets. Pointer-array parameters/returns use the existing array wrapper
ABI. No packed layout or user-controlled alignment was added.

## 32. Aggregate provenance implementation

Aggregate summaries (`Clean`, `Caller`, `MayLocal`) now flow through heap-indexed
elements, pointer-array elements, pointer-to-pointer aliases, element writes,
copies, parameters, returns, branches, loops, short-circuit expressions and calls.
Pointer-array element writes update the containing aggregate summary. Returning a
pointer array or a structure containing one with a known local address is rejected
with `E-T0010`.

## 33. Lifetime escape validation

Regression tests reject known escapes through:

- returned pointer arrays;
- returned structures containing pointer arrays;
- pointer-array copies;
- element writes through pointer-to-pointer aliases;
- direct and nested local-address initialization;
- caller/heap mutation calls.

Valid automatic addresses used within their lifetime, caller-backed pointers and
heap-backed pointers remain accepted. Complete interprocedural alias/lifetime
verification is not claimed.

## 34. French reference programs

Added:

- `examples/fr/heap_array.e`
- `examples/fr/pointer_array.e`
- `examples/fr/indexed_element_address.e`
- `examples/fr/pointer_array_copy.e`

They execute successfully, print the documented French output, release
allocations and clear aliases.

## 35. English reference programs

Added the four English equivalents. They execute successfully with the documented
output and zero unreleased user allocations. Pointer-array examples require no
memory import.

## 36. Traditional C17 reference programs

Added pedagogical, hand-written C17 equivalents:

- `heap_array.c`
- `pointer_array.c`
- `indexed_element_address.c`
- `pointer_array_copy.c`

All compile with `-std=c17 -Wall -Wextra -Werror -pedantic` and execute
successfully. They are documentation, not compiler output.

## 37. Bilingual parity verification

French and English tests cover indexing reads/writes/addresses, invalid runtime
conditions, pointer-array initialization/copying/nesting/parameters/returns,
diagnostics and reference-program output. Semantic meaning, HIR categories,
runtime checks and exit behavior are equivalent. No new keywords were added.

## 38. Regression-test breakdown

| Suite | Tests |
|---|---:|
| CLI integration | 38 |
| CLI unit | 3 |
| Memory-module contract | 2 |
| Memory-runtime fault harness | 1 |
| Linked-list fault harness | 1 |
| Native execution | 110 |
| Codegen unit | 42 |
| Diagnostics unit | 12 |
| Lexer unit | 79 |
| Lexer parity | 5 |
| Parser unit | 48 |
| Parser bilingual parity | 9 |
| Semantic unit | 138 |
| Type-table unit | 10 |
| **Total** | **498** |

## 39. Native execution-test breakdown

110 native tests pass. DO015 additions cover heap-index reads/writes, first/last
elements, negative/OOB/huge indices, null/automatic/interior bases, structure
elements, element address-taking, destination-before-RHS ordering, exactly-once
base/index evaluation, growth/shrink/failed reallocation, pointer-array explicit
init, shallow copies, parameters, returns, nesting, bounds/null elements and
debug/release parity.

## 40. Removed, replaced or reclassified tests

| Test | Disposition | Reason/replacement |
|---|---|---|
| `memory_invalid_release_and_double_free_are_runtime_errors` | Renamed/reclassified | Double release through an expired pointer is not portable; test now covers automatic/interior release only |
| `sanitizer_memory_double_free.e` | Moved to `tests/native/observations/nonportable_double_free_after_release.e` | Non-portable observation, excluded from mandatory sanitizer gating |
| DO014 pointer-array `E-T0059` assertions | Removed/replaced | Pointer arrays are implemented; tests now cover explicit initialization, bounds and copies |

Valid coverage was preserved and expanded; no legitimate guarantee test was
deleted to make CI pass.

## 41. Resource-limit verification

Preserved source, token, parser nesting/chain/initializer, parameter/field,
aggregate size, function storage, generated-C 64 MiB, diagnostic and semantic
depth limits. Heap-index temporary pointer storage is charged to the function
budget. Pointer-array wrappers and indexing use checked layout/size arithmetic.
No host-dependent ABI calculation or unbounded recursion was added.

## 42. Formatting and Clippy results

`cargo fmt --all -- --check`: pass.  
`cargo clippy --workspace --all-targets -- -D warnings`: pass.

## 43. Build results

`cargo build --workspace`: pass. Generated C17 compiles under strict GCC/Clang
flags; MSVC and Windows are covered by CI.

## 44. Sanitizer results

`scripts/sanitizers.sh` passes with ASan and UBSan. DO015 adds successful heap
indexing and pointer-array cases plus heap-index out-of-bounds (`E-R0010`),
unregistered base (`E-R0017`) and null base (`E-R0012`). Existing memory,
arithmetic, bounds, loop, conversion, aggregate and null cases remain green.

## 45. Cross-platform CI results

Phase A: run `48919780139` at `5a523f0` — success.

Feature run: [`48921159921`](https://github.com/ansfidine/E-Language/actions/runs/48921159921)
at `2698ad2` — success on Ubuntu, macOS and Windows.

Final report run: [`48921256725`](https://github.com/ansfidine/E-Language/actions/runs/48921256725) at `f3ade55` — success on Ubuntu, macOS and
Windows. A documentation-only evidence update follows this report and is verified
by the latest branch run.

## 46. Updated architecture decisions

- ADR-043: checked exact-base indexing recorded as partially approved/implemented;
  unrestricted arithmetic and dynamic arrays remain deferred.
- ADR-046: combined occupancy, reservation/insertion separation, reallocation
  transaction, expired-pointer retirement and deterministic test modes.
- ADR-047: expired-pointer double release removed from portable guarantees.
- ADR-051: checked heap-pointer indexing.
- ADR-052: fixed-size pointer arrays.

Existing ADR-039/041/044/049/050 remain authoritative for allocation, pointer
fields, ABI and aggregate provenance.

## 47. Updated specification and documentation

Updated README, CHANGELOG, project status, roadmap, memory model, memory safety,
memory library, pointer specification, type-system pending list, release notes,
reference-program README and diagnostics/architecture text. The DO014 report SHA
was corrected and its missing Phase A CI gate recorded; a historical note records
that DO015 superseded pointer-array deferral.

## 48. Deferred functionality verification

Not implemented: dynamic arrays / `TableauDynamique`; general generics;
unrestricted pointer arithmetic, increment/decrement, subtraction, ordering or
decay; general interior-pointer indexing; general pointer-to-pointer equality
beyond existing semantics; automatic ownership transfer, GC, reference counting
or deep copying; `MemorySize`, `MemoryCopy`, `MemoryMove`, `MemoryFill`; new file
APIs; general modular compilation, custom library linking, general C interop,
OOP or E Studio. No future API names were registered as keywords.

## 49. Known limitations

- Expired pointers remain indeterminate under C17; stale interior pointers,
  address reuse and complete use-after-free detection are not guaranteed.
- Registry lookup validates the exact live base at access time only.
- Aggregate provenance is summary-based and may reject some valid programs.
- Pointer arithmetic, ordering, subtraction and decay remain unavailable.
- Dynamic arrays and the four remaining memory operations remain deferred.
- Full interprocedural alias/lifetime verification and cross-module ABI identity
  are not claimed.

## 50. Unresolved issues and blockers

No implementation blocker remains for DO015. Unresolved owner decisions concern
the deferred dynamic-array architecture, memory-library contracts, whether those
require foundational module-system work, and any future pointer representation
that could provide stronger temporal safety.

## 51. Full commit history

| Commit | Content |
|---|---|
| `5a523f0` | Phase A runtime reallocation, occupancy, deterministic tests and lifetime corrections |
| `55ea8ee` | Checked heap indexing, pointer arrays, examples, tests and sanitizers |
| `2698ad2` | ADRs, specification, README, status and release documentation |
| report commit | This DO015 technical report and final evidence |

The branch base is `9e1953f`.

## 52. Exact final commit SHA

Final report head: `f3ade55`. The preceding feature/documentation head is
`2698ad2`. A documentation-only evidence update follows; its HEAD is recorded in
the project status and final response. No merge or tag was created.

## 53. Final CI evidence

| Run | Commit | Result |
|---|---|---|
| Phase A gate | `5a523f0` | [`48919780139`](https://github.com/ansfidine/E-Language/actions/runs/48919780139) success |
| Feature head | `2698ad2` | [`48921159921`](https://github.com/ansfidine/E-Language/actions/runs/48921159921) success |
| Report head | `f3ade55` | [`48921256725`](https://github.com/ansfidine/E-Language/actions/runs/48921256725) success |

All three platforms ran formatting, clippy, workspace tests and build; Ubuntu and
macOS ran ASan/UBSan. Windows MSVC sanitizer coverage remains a documented
platform limitation.

## 54. Proposed DO016 architecture

DO016 should investigate a length-aware dynamic array:

```text
{ data pointer, length, capacity, element size, canonical identity }
```

Proposed areas to approve, not implement now:

- explicit create/free; append; resize; length/capacity queries;
- growth strategy with checked arithmetic and allocation-failure preservation;
- bounds checks and element address semantics compatible with checked indexing;
- shallow-copy and aliasing responsibilities;
- pointer/struct elements and the existing aggregate ABI;
- library implementation versus compiler intrinsic, without another hardcoded
  permanent library architecture.

Proposed but unapproved vocabulary: `TableauDynamique`/`DynamicArray`,
`TableauCreer`/`ArrayCreate`, `TableauAjouter`/`ArrayAppend`,
`TableauTaille`/`ArrayLength`, `TableauCapacite`/`ArrayCapacity`,
`TableauRedimensionner`/`ArrayResize`, `TableauLiberer`/`ArrayFree`.

## 55. Owner decisions required before DO016

- Is the dynamic array a library type, a compiler-assisted built-in or a
  language form?
- Required value/copy semantics and ownership responsibilities.
- Append failure policy and capacity-growth guarantees.
- Whether pointer/struct element initialization is explicit or defaulted.
- Signatures, units, overlap and return contracts for proposed
  `MemorySize`/`MemoryCopy`/`MemoryMove`/`MemoryFill`.
- Whether foundational modular-library work must precede or accompany DO016.
- Sequence relative to pointer arithmetic, module loading and package support.

## 56. Final implementation status

DO015 implementation is complete for the authorized scope. Phase A corrections
have an independent tri-platform gate; checked heap indexing, indexed addresses,
fixed pointer arrays, explicit initialization, shallow copies, provenance,
examples, sanitizers and documentation are implemented and locally verified.
Final report-head CI and independent architectural review remain the completion
conditions. Implementation completion does not constitute architectural
acceptance.
