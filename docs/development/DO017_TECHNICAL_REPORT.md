# E Language — Technical Report — Development Order 017

**Branch:** `feature/do017-dynamic-arrays`  
**Base:** `5747e924a8fb19b8e202bc973b71c23b3d38d022` (`feature/do016-modular-compilation`)  
**Status:** implementation, local verification, Gate A–D CI and reference projects
complete. No merge, tag, force-push or release publication was performed.

## 1. Executive summary

DO017 first corrected all seven independent DO016 audit findings, then added
public nominal structures in project headers, restricted bilingual dynamic
arrays through `elib.collection`, and typed extended memory operations
(`MemorySize`, `MemoryCopy`, `MemoryMove`, `MemoryFill`).

The implementation keeps one semantic project, one canonical type/symbol space,
one generated C17 translation unit and one shared memory runtime. Descriptor
copying and unsafe element categories are rejected conservatively rather than
weakening existing guarantees. Public signatures, pending contracts and native
lifetime limits are documented explicitly.

Local results: **575 tests pass**, including **130 native execution tests**.
Formatting, Clippy, workspace build, ASan/UBSan, deterministic allocator and
registry harnesses, strict C17 reference compilation, and French/English/mixed
reference projects pass. Gates A–D passed Ubuntu, macOS and Windows CI on their
exact commits.

## 2. Owner-approved decision reconciliation

All twenty approved decisions were implemented within their stated boundaries:

1. The seven DO016 findings were corrected before new features.
2. Automatic sibling `.eh` → `.e` discovery is retained and validated.
3. Every loaded source is canonically contained in the project root.
4. Header declarations are public; implementation-only functions/structures are
   private; transitive imports are not re-exported.
5. Header dependencies are tracked and resolved independently of implementation
   imports; `E-M0024` reports a required missing header dependency.
6. Public nominal structures are supported in headers with canonical identity.
7. One unified C17 translation unit is retained.
8. Dynamic arrays use an ELib collection contract with restricted compiler
   assistance.
9. The approved bilingual vocabulary is implemented exactly.
10. Logical length and capacity are separate; logical bounds are checked.
11. Growth is geometric and checked; failure preserves descriptor state.
12. Release is explicit; no GC, reference counting or implicit ownership.
13. Descriptor copying is conservatively rejected.
14. Mutation requires explicit typed-pointer access.
15. Newly exposed elements are initialized; no uninitialized logical element is
    exposed by append/resize.
16. `MemorySize` returns registered bytes using `long`.
17. Copy/move use typed element counts, validated ranges and distinct overlap
    contracts.
18. Fill performs typed value assignment.
19. Deferred boundaries remain deferred.
20. French, English and traditional C17 reference programs are provided.

## 3. Exact starting baseline

- Official directory: `/Users/ansfidine/Desktop/Projects/E Language`.
- Starting branch: `feature/do016-modular-compilation`.
- Exact commit and remote head:
  `5747e924a8fb19b8e202bc973b71c23b3d38d022`.
- Working tree clean; one official worktree; DO016 implementation and report
  present.
- Existing worktrees: only the official project directory.
- Baseline tests: 513 total / 116 native before DO017.
- DO016 CI checkpoints were independently verified as recorded in the order.

## 4. Development branch

Created `feature/do017-dynamic-arrays` from the exact baseline. The branch was
pushed normally. No force-push, merge, tag or release publication occurred.

## 5. Complete commit history

| Commit | Content |
|---|---|
| `896cedf` | Phase A: seven DO016 audit corrections |
| `0f4fd99` | Phase B: public nominal structures across modules |
| `22af90e` | Phase C: restricted bilingual dynamic arrays |
| `52433ad` | Phase C corrective: Windows C17 reference CRLF normalization |
| `7f39842` | Phase D: typed size/copy/move/fill memory operations |
| `907ec73` | Phase E integration, guides, ADRs and this report |
| final evidence commit | Final report/evidence CI recording |

## 6. Initial test results

Baseline before modifications: 513 tests, 116 native, 0 failures, 0 skipped in
the default test run. Formatting, Clippy, workspace build, sanitizers and DO016
tri-platform CI were green. Local baseline gates were rerun before Phase A.

## 7. Canonical containment reproduction

DO016 validated explicit header paths but did not apply the same classifier to
automatically discovered sibling implementations or automatically associated
root headers. A header inside the project could therefore associate with a
symbolic-link implementation outside the root. Reproduction used
`lib.eh` → `lib.e` symlinked to an external `.e`; DO016 loaded it.

## 8. Canonical containment correction

`compiler/cli/src/project.rs` now centralizes source validation for root,
root-header, explicit-header and automatic-implementation paths:

- canonicalize (resolving symbolic links);
- require containment in the root source directory;
- require a regular file;
- require `.e` / `.eh`;
- require the expected sibling name for automatic associations.

`E-M0012` reports path violations; `E-M0022`/`E-M0025` report invalid or
mismatched associations. Dangling symlinks are controlled errors. This is a
containment check, not a complete filesystem sandbox; TOCTOU races and
non-portable hard-link identity are documented limitations.

Permanent tests: `symlinked_headers_and_implementations_cannot_escape_the_project_root`,
`automatic_root_header_is_validated_even_without_an_import`, portable path
escape cases in `modular_audit.rs`.

## 9. Dependency-cycle reproduction

DO016 skipped imports whose target module identity matched the current module.
This accepted a header importing itself and missed root-module cycles. It also
did not keep the root module on the active traversal stack.

## 10. Dependency-cycle correction

Resolution now uses explicit unvisited/visiting/completed states and a real
chain for diagnostics. A header may not import itself; two/three-module cycles,
equivalent-path cycles, symbolic-link alias cycles and dependencies importing
the root header are rejected. An implementation importing its own associated
header remains valid. Topological sorting independently rejects any remaining
cyclic graph rather than silently accepting a previously visited node.

Permanent tests: `self_two_and_three_module_cycles_are_rejected`,
`dependency_importing_the_root_header_is_a_cycle`,
`implementation_importing_its_own_header_remains_valid`,
`symlinked_cycle_aliases_are_detected`, topological-sort unit tests.

## 11. Root-module cycle tests

The root header is automatically associated and placed on the active stack
before its imports are scanned. A dependency importing `main.eh` produces
`main -> a -> main`. A root header importing itself produces `main -> main`.
A root implementation importing its own header remains accepted.

## 12. Bilingual module diagnostics

Loader diagnostics moved into `ec_semantic::module_messages`:

| Code | Meaning |
|---|---|
| `E-M0010` | dependency cycle |
| `E-M0011` | invalid local header extension |
| `E-M0012` | project path violation |
| `E-M0013` | missing local header |
| `E-M0014` | conflicting module identity |
| `E-M0015`–`E-M0021` | project resource limits |
| `E-M0022`/`E-M0025` | invalid/mismatched module association |
| `E-M0023` | source file too large |
| `E-M0024` | required header dependency missing |

Messages use structured arguments; paths and identifiers are never translated.
The loader follows the root source's valid `@lang` mode. Unit parity tests cover
every variant; integration tests exercise French cycles, extension errors and
the CLI fallback policy.

## 13. Import-depth accounting

Depth is the number of dependency edges from the root; root is depth zero.
The resolver increments exactly once per module-to-module edge. Header scans
and implementation scans are edges from the same module depth; automatic
implementation-to-own-header association is not an edge.

A reverse-topological longest-path pass validates cached modules too. A
dependency first loaded through a short path cannot hide an excessively deep
alternate path. Tests cover empty/single graphs, exact depth 64, rejected depth
65 and a cached-subgraph deep-path case.

## 14. Header dependency isolation

`ModuleSpec`, `ModuleInput` and semantic linking now distinguish
`header_dependencies` from `implementation_dependencies`. Public header
structures/prototypes resolve only core types, local public types and public
types from header dependencies. Implementation-only imports remain invisible
to header contracts; using such a type in a public signature reports
`E-M0024`. The implementation may use header dependencies without repeating
their imports and may add its own imports for private code.

Header function prototypes are public; implementation-only functions remain
private. No transitive re-export is performed.

## 15. Project-wide resource protection

Cumulative checked limits were added alongside the existing per-file and
generated-C limits:

| Resource | Internal default |
|---|---:|
| Files | 256 |
| Total source bytes | 64 MiB |
| Per file | 16 MiB |
| Tokens | 4,000,000 |
| Declarations | 100,000 |
| Import edges | 4,096 |
| Loader diagnostics | 1,024 |
| Import depth | 64 |
| Semantic function declarations | 10,000 |
| Nominal structures | 10,000 |
| Generated C | 64 MiB |

Boundary tests lower the limits through test-only configuration and assert the
stable codes `E-M0015`–`E-M0023`, `E-M0026` and `E-M0027`. Arithmetic is
checked; generated output remains bounded by the existing writer.

## 16. Physical source identity and deduplication

Canonical paths deduplicate equivalent imports (`./a.eh`, repeated imports,
symbolic-link aliases and diamonds). Hard links are not portable identity
across supported platforms; the loader therefore relies on canonical path
deduplication plus file/byte/token bounds to prevent amplification. This is
documented rather than claimed as complete physical identity tracking.

## 17. Function-effect analysis architecture

`FunctionEffects` tracks whether a function may release/reallocate heap storage
and whether it may write through pointer targets. Direct HIR memory operations
seed summaries; call edges propagate through a worklist fixed point. Prelude
calls are known pure; unknown/declaration-only calls are conservative. The
analysis runs over all resolved modules, including imported functions.

A post-HIR validator rechecks heap-index bases/indexes, assignment RHS,
reallocation counts and left-to-right argument evaluation. Existing
`E-T0062`/`E-T0063`/`E-T0064` protections are retained; `E-T0065` reports a
later argument that may invalidate a pointer evaluated earlier.

## 18. Transitive and recursive effect handling

Recursive and mutually recursive functions reach a fixed point. Cross-module
functions are not assumed pure. A function that releases its own temporary
allocation is conservatively tracked even without a pointer parameter. Effect
tests cover no-pointer-argument transitive release, recursive release,
argument-order invalidation, pure calls that must remain accepted, and
cross-module effects.

## 19. Remaining effect-analysis limitations

This is not an ownership or borrow checker. Effects are summary-based; a
function that may release an unrelated allocation can cause a conservative
rejection. Pointer identity/alias precision is limited to the existing
provenance model. Unknown calls remain conservative. No complete temporal
safety, use-after-free or address-reuse detection is claimed.

## 20. Gate A results and CI evidence

Phase A commit `896cedfa0fb4d912c47c8349ed077a56c44b0fd8` passed formatting,
Clippy, 536 tests, workspace build, sanitizers and deterministic harnesses.
CI run [`48932902454`](https://github.com/ansfidine/E-Language/actions/runs/48932902454)
passed Ubuntu, macOS and Windows.

## 21. Public structure grammar

Headers may contain ordinary structure declarations. Examples:

```c
@lang fr;
structure Point { entier x; entier y; }
fonction Point creerPoint(entier x, entier y);
```

```c
@lang en;
struct Point { integer x; integer y; }
function Point createPoint(integer x, integer y);
```

Parser/AST support is unchanged except for the restricted generic type syntax
needed by collection descriptors. Header function bodies remain `E-M0009`.

## 22. Public structure visibility

A structure declared in a header is public. A structure declared only in the
implementation is private. Importers receive public header structures only.
Transitive imports are not re-exported. Header declarations resolve against the
header's own dependency graph; implementation imports do not silently satisfy a
public contract. Ambiguous imported type names and duplicate nominal
definitions are rejected.

## 23. Canonical nominal identities

One global `TypeTable` owns structures. `StructId` is globally unique; the
source name is module-scoped. The defining module plus canonical declaration
determines nominal identity. Layout equality never creates type equality.
Stable identities are numeric IDs, not unverified short hashes.

## 24. Cross-module type compatibility

Imported references, pointers and arrays reuse the defining `TypeId`.
Same-name structures in different modules remain distinct and produce
`E-T0002` when mixed. Diamond imports of the same module share one identity.
Public structures may contain imported by-value structures, fixed arrays,
typed pointers and recursive pointer relationships where module dependencies
remain acyclic.

## 25. Public recursive structures

Self-recursive and mutually recursive nominal structures through typed pointers
remain supported. Direct or indirect recursive by-value layouts are rejected.
Cross-module mutual recursion through imports remains deferred because it would
require an approved cross-module forward-declaration/cycle policy. The
reference recursive `Node` project uses `Pointer<Node>` in a public header.

## 26. Native ABI and layout

Each canonical structure is forward-declared and defined exactly once. Generated
C emits `sizeof`, `_Alignof` and `offsetof` assertions for every field. Pointer
and fixed-array representation is unchanged. Dynamic-array descriptors use a
24-byte, 8-aligned native value with field offsets 0/8/16. All checks remain in
debug and release.

## 27. Mixed-language public structure tests

French headers are consumed by English applications and vice versa without
translating user identifiers. Public signatures use canonical built-in types, so
`Point` declared in a French header is the same type as `Point` imported by an
English source. Reference projects:
`examples/modular/{fr,en}/point`, `mixed/french_point`,
`mixed/english_point` and the C17 equivalent.

## 28. Gate B results and CI evidence

Phase B commit `0f4fd99a68713f6189b28a55b97e9209934527f5` passed formatting,
Clippy, all tests, build, sanitizers and native public-structure projects.
CI run [`48933742048`](https://github.com/ansfidine/E-Language/actions/runs/48933742048)
passed Ubuntu, macOS and Windows.

## 29. Collection-module architecture

`elib.collection` is registered in the reusable standard-module registry with
canonical identity and `collection.eh` in both modes. It is a compiler-assisted
ELib contract, not a general generic type system and not a lexer keyword set.
The collection runtime is emitted only when the module is loaded and shares the
existing memory registry.

## 30. Authoritative bilingual collection contract

Approved vocabulary: `TableauDynamique`/`DynamicArray`,
`TableauCreer`/`ArrayCreate`, `TableauAjouter`/`ArrayAppend`,
`TableauTaille`/`ArrayLength`, `TableauCapacite`/`ArrayCapacity`,
`TableauRedimensionner`/`ArrayResize`, `TableauLiberer`/`ArrayFree`.
Signatures used in DO017 are documented in
`docs/specification/DYNAMIC_ARRAYS.md` and remain subject to owner
confirmation.

## 31. ELib versus compiler-assisted implementation

Written in E: application/library code, public collection helper modules,
append/resize/free wrappers that use the approved operations.
Compiler-assisted: `DynamicArray<T>` type construction, descriptor restrictions,
mutable-access recognition, index HIR, growth/append/resize/free lowering and
call-result typing.
Native runtime: descriptor helpers, growth arithmetic, registry integration,
logical bounds and failure-atomic updates.

This is not described as a fully E-authored generic library.

## 32. Dynamic-array descriptor representation

Generated C uses one opaque descriptor layout:
`{ void *data; int64_t length; int64_t capacity; }` with static ABI assertions.
The semantic type carries the canonical element `TypeId`; allocation tags use
that identity. Descriptor fields are not source-accessible and cannot be
assigned individually.

## 33. Descriptor invariants

`0 <= length <= capacity`; capacity zero implies length zero and no backing
allocation; capacity positive implies a live registered backing allocation;
all logical elements are initialized. Runtime validation rejects negative
length/capacity, length greater than capacity, and inconsistent data/capacity.

## 34. Creation and failure semantics

`ArrayCreate<T>(0)` is allocation-free. Nonzero capacity is rejected with
`E-T0071` because its failure contract is pending. A successful empty
descriptor is therefore distinguishable from a failed nonzero allocation by
not being offered yet. Subsequent append/resize perform allocation and report
failure through boolean results.

## 35. Mutable descriptor access

Mutation requires `PointerAddress(descriptor)` or an approved typed descriptor
pointer (`Pointer<DynamicArray<T>>`). The pointer-to-descriptor form is the
restricted mutable-reference mechanism and is allowed for function parameters,
locals and approved collection operations. Query/index operations accept a
descriptor variable or `PointerValue(descriptorPointer)`. General descriptor
address escape remains rejected.

## 36. Copying restrictions

Rejected forms include direct/copy initialization, assignment, by-value
parameters/returns, structure fields, fixed arrays, indirect `PointerValue`
assignment, memory copy/fill and nested descriptors. Typed descriptor pointers
are not ownership copies. No move semantics, reference counting or automatic
transfer is introduced.

## 37. Logical length and capacity

Length is the number of initialized logical elements; capacity is the allocated
element range. Shrinking reduces length while retaining capacity. Query
functions return signed 64-bit `long`. Capacity is not logical length and
`MemorySize` is not either one.

## 38. Growth strategy

Append doubles capacity from 1, 2, 4, 8, … using checked arithmetic. Resize
doubles until the requested length fits. The growth factor is internal policy,
not a public guarantee. Growth uses the shared typed reallocation runtime.

## 39. Checked arithmetic

Capacity doubling, requested lengths, element-byte multiplication, native
representability and registry metadata preparation are checked. Overflow or
allocation failure returns failure before length changes. Descriptor fields are
updated only after successful reallocation.

## 40. Append behavior

Append validates the descriptor, evaluates the value exactly once, reserves
capacity if needed, copies the initialized value with typed `memcpy`, increments
length only after storage, and returns boolean success. Failure preserves the
original data pointer, length, capacity and contents. A value temporary is
materialized before growth, avoiding self-aliasing during reallocation.

## 41. Resize behavior

Resize validates the descriptor and requested length, grows capacity if
needed, fills every newly exposed element with the supplied value, and updates
length only after successful initialization. Shrinking does not release
capacity or automatically release pointer-valued elements (pointer-valued
elements are not supported initially). Failure preserves the complete
descriptor.

## 42. Initialization guarantees

Creation exposes no elements. Append initializes the stored element. Resize
initializes `[oldLength, newLength)` with the fill value. Elements above logical
length are never logically accessible. Direct `MemoryAllocate` storage remains
uninitialized; no general heap initialization tracker is claimed.

## 43. Logical bounds checking

Every dynamic-array read/write validates `0 <= index < length` in debug and
release, including negative indices and indices below capacity but above
length. The index is evaluated once. Empty arrays reject all indices. Release
resets length, so later access is bounds-rejected.

## 44. Element read and write behavior

Reads return the typed element; writes assign through a logical-length-checked
element pointer. `numbers[i] = value` does not append. Struct fields of
supported pointer-free nominal elements can be read/written through the indexed
element. Strings and pointer-free structures are supported.

## 45. Element address restrictions

Element addresses are not approved. `PointerAddress(array[i])`, including nested
member forms, reports `E-T0073`. Growth may reallocate backing storage and does
not promise stable element addresses. No pointer arithmetic or array decay is
introduced.

## 46. Supported element-type matrix

Implemented: byte, short, integer, long, decimal, double, boolean, character,
immutable string, and nominal structures containing no pointers and no dynamic
arrays. Rejected initially: pointers, pointer-containing structures, arrays,
dynamic arrays (nested), void, error and unsupported generic applications.
Exact categories are tested in semantic and native suites.

## 47. Aggregate provenance

Pointer-containing aggregates are excluded from collection elements, avoiding
new provenance escape routes. Ordinary pointer-free aggregate elements use
shallow value copies. Descriptor elements are rejected everywhere. No automatic
deep copy is introduced. Unsupported categories are rejected rather than
compiled with weakened provenance.

## 48. Release behavior

Release requires mutable descriptor access, validates the descriptor, frees the
registered backing allocation with the canonical element tag, then resets data
to null and length/capacity to zero. Releasing a valid empty/released descriptor
is a no-op. It does not recursively free element targets. Universal stale or
double-free detection is not claimed.

## 49. Deterministic allocation-failure tests

`collection_runtime_faults.rs` compiles the generated runtime with internal
fault controls and tests initial allocation failure, growth failure, moving and
same-address simulations, registry rehash during growth, capacity arithmetic
overflow, failed append/resize preservation, empty release, release after
failed growth, repeated growth across boundaries, and leak-free cleanup.
Production programs receive no allocator-control environment variable.

## 50. Reallocation lifetime guarantees

The deterministic same-address simulation verifies bookkeeping and data
preservation only. It does not claim that a genuine native `realloc` returning
the same numerical address preserves the original C17 object lifetime. On
successful native reallocation the old pointer and aliases expire under C17
rules; the registry does not detect every stale/address-reuse case.

## 51. Gate C results and CI evidence

Phase C implementation commit `22af90e118ee46866c6f4b19528e3cdd337ba4d8`
passed Ubuntu/macOS but exposed a Windows CRLF comparison issue in the new C17
reference test. Corrective commit
`52433adb4481629081cb18c6d6a3f0a75bafb9ca` normalized CRLF and passed CI run
[`48937492968`](https://github.com/ansfidine/E-Language/actions/runs/48937492968)
on Ubuntu, macOS and Windows.

## 52. Extended memory-module contract

`elib.memory` now implements seven exports. The added operations are
`MemoireTaille`/`MemorySize`, `MemoireCopier`/`MemoryCopy`,
`MemoireDeplacer`/`MemoryMove` and `MemoireRemplir`/`MemoryFill`. They remain
ordinary ELib names, require `memory.eh`/`memoire.eh`, and use the shared
runtime and registry.

## 53. MemorySize implementation

`MemorySize(pointer)` validates an exact registered base and canonical element
identity, then returns the registered byte size as signed 64-bit `long`.
Null, interior, unregistered, type-mismatched or unrepresentable sizes produce
`E-R0021`/`E-R0022`; they are never truncated. It does not return logical
collection length or `sizeof(pointer)`.

## 54. MemoryCopy implementation

`MemoryCopy(destination, destinationOffset, source, sourceOffset, count)`
validates both registered bases, canonical element types, size, alignment,
ranges and overflow before modification. It rejects overlap with `E-R0024` and
then uses `memcpy`. Same-allocation non-overlapping ranges are supported.
Failure performs no partial copy.

## 55. MemoryMove implementation

`MemoryMove` uses the same validation as copy but permits overlap and uses
`memmove` semantics. It copies original source values into the destination
range, does not release or transfer ownership, and supports forward, backward
and identical ranges.

## 56. MemoryFill implementation

`MemoryFill(destination, offset, count, value)` validates the destination range
before writing and performs typed value assignment for every element. The value
is evaluated exactly once by generated code and materialized before the helper
call. It is not byte-pattern filling and does not use `memset` as a universal
implementation.

## 57. Range and overlap validation

Ranges use `offset <= allocationCount` and
`count <= allocationCount - offset`, avoiding overflowing `offset + count`.
Byte offsets are computed only after element-range validation. Overlap is
decided by allocation identity and checked byte offsets, not relational
comparison of unrelated raw pointers. Negative and out-of-range values report
`E-R0023`.

## 58. Memory-operation initialization obligations

Allocation still produces uninitialized storage. Copy/move read source elements
and fill writes typed values, but the language does not track initialization of
arbitrary heap elements. Reading uninitialized storage remains a programmer
obligation. The report does not claim universal uninitialized-read detection.

## 59. Extended memory provenance restrictions

Copy/move/fill initially reject pointer-containing aggregate elements and
dynamic-array descriptors. Strings (immutable) and pointer-free nominal
structures are allowed. This avoids raw-copy paths that could bypass pointer
provenance or descriptor copy restrictions. Pointer element allocations were
already rejected. Broader pointer-containing support remains pending.

## 60. Gate D results and CI evidence

Phase D commit `7f3984295e99bbf16e6b3972dd127fb0bce73eea` passed formatting,
Clippy, all tests, build, sanitizers, deterministic extended-memory harness and
strict C17 references. CI run
[`48939040350`](https://github.com/ansfidine/E-Language/actions/runs/48939040350)
passed Ubuntu, macOS and Windows.

## 61. French reference programs

- `examples/fr/dynamic_array.e` — create/append/iterate/release, output
  `10 20 30`.
- `examples/fr/extended_memory.e` — size/fill/copy/move, output
  `16 5 5 10 5`.
- `examples/modular/fr/point/` — public `Point` structure, output `30`.
- `examples/modular/fr/dynamic_array/` — public operations module with private
  helper, descriptor pointer mutation, resize, sum and cleanup.

## 62. English reference programs

- `examples/en/dynamic_array.e` and `examples/en/extended_memory.e` mirror the
  French behavior.
- `examples/modular/en/point/` — public structure, arguments/returns, output
  `30`.
- `examples/modular/en/dynamic_array/` — create/append/length/capacity/resize/
  sum/free with explicit failure handling.

## 63. Mixed-language modular reference projects

- `mixed/french_point/main.e` and `mixed/english_point/principal.e` consume
  public structures across language modes.
- `mixed/french_dynamic_array/main.e` and
  `mixed/english_dynamic_array/principal.e` use the same canonical collection
  type through French/English headers and typed descriptor pointers.
- User-defined identifiers are never translated.

## 64. Traditional C17 reference projects

- `examples/reference/c17/dynamic_array.c`
- `examples/reference/c17/extended_memory.c`
- `examples/reference/c17/modular/dynamic_array/`
- `examples/reference/c17/modular/point/`
- Existing calculation/storage references remain green.

The test suite compiles these with strict C17 settings and compares output.
Windows CRLF is normalized in the test harness; the C programs remain ordinary
portable C17.

## 65. Actual generated C17 inspection

Generated C contains:

- one opaque `ec_dynarray` descriptor typedef with static size/alignment/offset
  assertions;
- typed collection helpers using the shared registry;
- per-element canonical tags in allocation/reallocation/release and index calls;
- typed extended-memory helpers with validated ranges;
- deterministic structure definitions and layout assertions;
- `#line` mappings to the correct module source per function.

Collection and structure definitions are emitted once for the project.
Generated C is self-contained and does not require the E compiler at runtime.

## 66. Complete automated test breakdown

| Suite | Tests |
|---|---:|
| CLI integration | 38 |
| CLI unit | 11 |
| Modular audit | 8 |
| C17 reference | 1 |
| Collection fault harness | 1 |
| Extended-memory fault harness | 1 |
| Memory-module contract | 2 |
| Memory-runtime fault harness | 1 |
| Linked-list fault harness | 1 |
| Native execution | 130 |
| Codegen unit | 42 |
| Diagnostics unit | 12 |
| Lexer unit | 80 |
| Lexer parity | 5 |
| Parser unit | 49 |
| Parser bilingual parity | 9 |
| Semantic unit | 174 |
| Type-table unit | 10 |
| **Total** | **575** |

## 67. Native execution test breakdown

The 130 native tests cover Hello/UTF-8, arithmetic/Prelude, functions, pointers,
conversions, transactions, control flow, recursion, aggregates, initialization,
ABI/addressability, null safety, memory registry behavior, pointer fields,
recursive trees, linked lists, heap indexing, pointer arrays, modular
French/English/mixed projects, cross-module memory, public structures,
recursive public structures, collection growth/bounds/elements/profiles,
extended memory and strict runtime diagnostics.

## 68. Actual skipped-test accounting

The local default run reported 0 skipped tests. Native/C17 tests skip only when
no C17 compiler is available and `EC_REQUIRE_NATIVE_TESTS` is not set; CI
provides a compiler, so they execute. Symbolic-link tests exercise a portable
fallback when the host denies link creation and print the limitation. No
unavailable test is reported as executed.

## 69. Sanitizer results

`scripts/sanitizers.sh` passed with ASan/UBSan using the detected C compiler.
Coverage includes existing arithmetic/control-flow/aggregate/null/memory cases,
cross-module allocation/index/release, collection growth/index/OOB, and
extended memory size/copy/move/fill with overlap/range errors. Windows
ASan/UBSan remains a documented platform limitation.

## 70. Deterministic runtime results

Existing deterministic memory-registry tests remain green. New harnesses cover
descriptor failure atomicity, moving/same-address growth, forced rehash,
capacity overflow, failed resize, empty release, repeated growth, typed fill
and copy/move validation. Same-address simulation is explicitly classified as
bookkeeping, not native lifetime proof.

## 71. Debug and release verification

Collection modular projects and extended-memory references pass in both
`--debug` and `--release`. Mandatory null, registry, bounds, allocation-layout,
type and logical-length checks are emitted in both profiles. Debug leak
reporting remains additional instrumentation, not a semantic difference.

## 72. Performance measurements

Environment: Apple M4, 32 GiB RAM, macOS 27.0.1 arm64; Apple clang 21.0.0;
release builds `-O2`; 5 measured runs after one cold process start.

| Workload | Input | First run | Warm min | Warm median |
|---|---|---:|---:|---:|
| Append + traverse | 200,000 integers | 1.0129 s | 0.0050 s | 0.0057 s |
| Fill + copy + move | 1,000,000 `long` elements | 1.0348 s | 0.0046 s | 0.0074 s |
| Check project | 50 modules | — | 0.0034 s | 0.0038 s |
| Translate to C | 50 modules | — | 0.0036 s | 0.0036 s |
| Build executable | 50 modules | — | 0.637 s | 1.328 s |

Append reached final capacity 262,144 after 19 growth steps. Traversal sum was
19,999,900,000. The 1M-long memory workload used 8,000,000-byte allocations and one payload
per operation (24 MB counted conservatively); that corresponds to roughly
3.2 GB/s median and 5.2 GB/s minimum when read/write traffic is ignored. Actual
traffic is higher, so these figures are comparative observations, not a memory-
bandwidth benchmark. Native C compilation dominates multi-module build time and
is variable. These are single-machine observations, not universal guarantees.

## 73. Documentation and ADR updates

Added ADR-061…067 for containment, cycle/depth states, project limits, function
effects, public structures, dynamic arrays and extended memory. Updated the
language/type/keyword/grammar specifications, memory safety/library/model,
include resolution, ELib and compiler architecture, modular guide, README,
reference README, status, roadmap, changelog and release notes. Pending
contracts are marked explicitly rather than presented as approved.

## 74. Final cross-platform CI evidence

| Gate | Commit | Run | Result |
|---|---|---|---|
| A | `896cedf` | `48932902454` | success |
| B | `0f4fd99` | `48933742048` | success |
| C | `52433ad` | `48937492968` | success |
| D | `7f39842` | `48939040350` | success |
| Report head | `907ec73` | `48940907217` | success |
| Final evidence head | final documentation-only commit | final run | recorded in status/final response |

Windows sanitizer coverage remains documented as unsupported; all other
formatting, lint, test, build and platform jobs passed.

## 75. Known limitations

- Public header structures are supported; header constants, aliases and
  re-exports remain pending.
- Descriptor copying restrictions are conservative; there is no general borrow
  checker or ownership type system.
- Pointer-valued collection elements, nested arrays and stable element addresses
  are rejected/deferred.
- Nonzero `ArrayCreate` semantics, exact signatures, zero/null contracts and
  copy/fill initialization guarantees remain pending.
- Pointer-containing aggregate copy/fill elements are rejected.
- The registry cannot detect every stale pointer, address reuse or double free.
- Symbolic-link containment is not a complete filesystem sandbox.
- Hard-link physical identity is not portable.
- Aggregate provenance and function effects can be conservative.
- No general user generics, namespaces, overloads or cross-module forward
  declarations.

## 76. Pending owner decisions

Exact nonzero `ArrayCreate` failure behavior; permanent collection signatures;
resize fill signature; query argument-passing; descriptor parameter/return
policies; descriptors inside aggregates; persistent element addresses;
pointer-valued elements; deep copy/ownership transfer; exact memory-operation
signatures and return conventions; null/zero-count contracts; public count/size
type; public resource-limit guarantees; multi-input CLI; manifests/search
rules; header constants/aliases; re-export syntax; cross-module forward
declarations; diagnostic-language changes; separate object compilation; and
umbrella header policy.

## 77. Deferred features

General user generics, overloading, unrestricted pointer arithmetic/ordering/
subtraction/casts, array decay, namespaces, alias declarations, package
management, remote imports, general C interop, `.eo` objects, incremental
linking, file I/O, automatic memory management/GC, general ownership/move,
nested dynamic-array ownership, OOP/blueprints, ELS, EDB, EPM and eStudio.

## 78. Final repository status

- Branch: `feature/do017-dynamic-arrays`.
- No merge, tag, force-push or release publication.
- Implementation and documentation remain in the official repository.
- Final report copy: `/Users/ansfidine/Desktop/E Language Report/`.
- Report-head CI is green at `907ec73` run `48940907217`.
- Exact final evidence-head CI is recorded in the project status and final
  response after the documentation-only evidence commit.

## 79. Proposed Development Order 018

**DO018 — Collection API stabilization, initialization tracking and ELib growth**
(proposal only; no work authorized).

Recommended investigation:

1. Obtain owner decisions on every pending collection/memory contract listed
   in section 76.
2. Stabilize permanent collection signatures, nonzero creation failure, resize
   fill policy, zero-count/null behavior and return conventions.
3. Evaluate pointer-valued and pointer-containing collection elements with a
   complete provenance/alias model before enabling them.
4. Design explicit persistent element-address rules or keep them rejected.
5. Investigate a bounded initialization-state analysis for heap elements.
6. Add a second approved ELib collection (for example a typed string builder or
   collection query API) only after the contract process.
7. Prepare a C interoperability/native-library architecture and file-operation
   prerequisites.
8. Preserve one semantic project, one C17 translation unit and the existing
   explicit memory model unless a separate approved ADR changes them.

Owner approval and independent DO017 review are required before DO018 begins.
