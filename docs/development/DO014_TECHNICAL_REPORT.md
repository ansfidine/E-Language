# E Language — Technical Report — Development Order 014

**Branch:** `feature/do014-recursive-structures`  
**Base:** `37d51a9` (`feature/do013-dynamic-memory`)  
**Status:** implementation and local verification complete; tri-platform CI and
independent review remain pending at the time of writing.

> Historical note: DO015 subsequently implemented fixed-size pointer arrays
> and checked exact-base heap indexing, retiring `E-T0059` and extending the
> deferred-feature statements in this report. No merge, tag,
force-push or release publication has been performed.

## 1. Executive summary

DO014 hardened the DO013 memory architecture and added the approved advanced
structure subset. Phase A replaced recursive textual allocation signatures with
canonical runtime identities, replaced the linear allocation registry with a
transactional open-addressing hash table, added deterministic internal fault
injection, exact standard-library imports and one authoritative ELib memory
contract, and corrected pointer-provenance and reallocation-metadata defects.
Phase B added typed pointer fields, self-referencing and mutually recursive
structures, recursive value-layout rejection, explicit pointer-field
initialization, aggregate pointer provenance, shallow-copy verification, native
recursive code generation and bilingual linked-list reference programs.

Local results: **484 tests pass**, including **101 native execution tests**;
formatting, clippy, workspace build, ASan/UBSan, strict C17 examples and
deterministic allocation-failure cleanup pass. The linked-list examples print
`10`, `20`, `30` and report zero unreleased user allocations.

## 2. Exact owner-approved decisions

The development order approved:

1. self-referencing and mutually recursive structures through typed pointers;
2. typed pointer fields with explicit null or valid-pointer initialization;
3. rejection of direct and indirect recursive by-value layouts;
4. aggregate-aware local-address escape analysis;
5. bounded canonical type identities instead of recursive textual signatures;
6. a hash-based live-allocation registry;
7. corrected native dangling-pointer guarantees without changing the raw-pointer
   ABI;
8. deterministic allocator and registry failure testing;
9. exact canonical standard-library imports separated from project-local paths;
10. one authoritative memory-module contract;
11. bilingual linked-list creation, traversal and cleanup examples;
12. deferral of pointer arrays, pointer arithmetic, dynamic arrays and general
    generics.

## 3. Unselected and deferred decisions

Not selected or not implemented in DO014:

- fat pointers, mandatory handles, ownership/borrowing types, reference
  counting, GC, hidden release, automatic alias invalidation or graph relocation;
- general pointer equality, pointer ordering, pointer arithmetic/indexing,
  pointer arrays, dynamic arrays, array decay or dynamic strings;
- general generics, function overloading, recursive type aliases, general module
  loading, project-local include resolution, packages, FFI, file I/O, networking,
  OOP or E Studio;
- `MemorySize`, `MemoryCopy`, `MemoryMove` and `MemoryFill`;
- multithreaded or lock-free registry operation;
- cross-compilation or cross-module ABI identity stability.

These remain pending unless separately authorized.

## 4. Starting branch and commit

- Official directory: `/Users/ansfidine/Desktop/Projects/E Language`.
- Starting branch: `feature/do013-dynamic-memory`.
- Independently verified starting commit:
  `37d51a970572e8dfb074169e24135a9526925d1f` (`37d51a9`).
- Development branch: `feature/do014-recursive-structures`.
- Working tree was clean and local/remote heads matched before branching.
- No duplicate project directory or worktree was created.

## 5. Baseline test results

The DO013 baseline reported 461 tests, including 94 native execution tests.
Before DO014 changes, the local suite reproduced that baseline with formatting,
clippy, workspace build and ASan/UBSan passing. The DO013 final tri-platform CI
runs `48760684468` and `48762745191` were green on Ubuntu, macOS and Windows.

## 6. Independent DO013 audit reconciliation

| DO013 finding | DO014 disposition |
|---|---|
| Expired-pointer detection was described as stronger than C17 permits | Confirmed architectural limitation; guarantees reclassified and documented |
| Recursive textual allocation signatures | Replaced by exact canonical identities |
| Linear allocation lookup | Replaced by open-addressing hash registry |
| Allocation failure testing relied on huge requests | Replaced by deterministic internal fault injection |
| Basename-only memory-header matching | Replaced by exact canonical imports |
| Rust and TOML memory contracts overlapped | TOML is now the single authoritative declaration, embedded at build time |
| Pointer provenance could be lost through calls | Confirmed defect; corrected |
| Registry metadata after moving realloc | Confirmed defect; corrected by pre-reallocation preparation |

No unconfirmed candidate is presented as a reproduced defect.

## 7. Reproduced native lifetime issues

The C17 audit confirmed that an expired pointer value is indeterminate after
`free` or a moving `realloc`. The registry can compare base addresses only while
the supplied program evaluates that pointer; therefore double-release detection
is best-effort, not portable temporal safety. No portable defect was reproduced
because the operation itself is invalid by C17. Use-after-release, stale pointers
after address reuse and expired comparisons are classified as architectural
limitations of the approved raw-pointer ABI.

## 8. Native lifetime guarantee classification

| Operation | Guarantee |
|---|---|
| Dereference valid null pointer | Mandatory `E-R0012` |
| Release null | No operation |
| Release live allocation | Supported |
| Release live automatic storage | Static rejection when provable, otherwise registry `E-R0013` |
| Release valid interior pointer | Static rejection when provable, otherwise registry `E-R0013` |
| Reallocation failure | Original allocation remains valid |
| Successful reallocation | Returned pointer is the valid handle |
| Evaluation of expired pointer | Invalid program operation |
| Double release through expired pointer | Best-effort detection only |
| Use after release | Not universally detectable |
| Stale pointer after address reuse | Not guaranteed detectable |
| Pointer comparison with expired storage | Invalid program operation |

Mandatory null checks and registry validation remain active in debug and release.
ASan/UBSan success is not presented as proof of complete temporal memory safety.

## 9. Canonical type identity architecture

Every interned semantic type now has a dense `TypeIdentity` derived from its
`TypeId` within the compilation. Identity zero is reserved for “no allocation
type.” Structures use nominal `StructId` identity; separately declared
structures with identical fields remain distinct. Pointer identities do not
expand their pointees. Arrays reference element identity and length. Recursive
structures therefore require no recursive identity expansion. The registry
compares exact identities; hash equality is never semantic type equality.
Compiler-internal Rust addresses are not used as identities.

Identity layers are documented in ADR-045: compiler `TypeId`, nominal
`StructId`, generated-program `TypeIdentity`, localized diagnostic name and
future cross-module identity (not implemented).

## 10. Type identity resource-bound verification

Tests cover primitive identity stability, structurally identical nominal
structures, pointer chains over 1,024 levels, recursive structures and
deterministic code generation. Identity generation is constant-time per interned
type and performs no recursive field expansion. Generated identity values are
bounded `uint64_t` constants. The generated-C 64 MiB writer budget is unchanged.

## 11. Deterministic fault-injection architecture

Generated C compiled with the internal `EC_MEMORY_TEST_FAULTS` macro exposes
test-only hooks for:

1. initial registry metadata allocation;
2. registry capacity growth and rehash allocation;
3. native user allocation;
4. native user reallocation;
5. reallocation metadata preparation.

The mechanism is compile-time only, is absent from ordinary generated programs,
is not a public E Language API and introduces no production environment-variable
control. A C harness includes the generated runtime and drives these sites
directly. Production builds use the normal native allocator.

## 12. Allocation failure results

- User allocation failure returns null and leaves no live record.
- Zero-count allocation returns null without a user allocation or record.
- Registry growth failure leaves existing records, length and capacity intact.
- The next successful insertion after resumed capacity grows the table normally.
- No partially registered user allocation was observed.

## 13. Reallocation failure results

Deterministic reallocation failure returns null while preserving the original
pointer, contents, byte size, element count and canonical type identity. The
record remains discoverable and releasable. Successful reallocation preserves
contents under a moved address and updates the record exactly once. The registry
performs required metadata preparation before native `realloc`; insertion after a
successful move requires no new fallible metadata allocation.

## 14. Registry metadata failure results

A forced first rehash failure leaves an empty registry valid. Forced growth and
rehash failures leave the previous table, capacity, length and records intact.
Tombstone compaction and capacity checks are transactional. Fatal metadata
failures retain the approved `E-R0016` behavior and are tested through direct
internal runtime calls before termination.

## 15. Hash registry architecture

The DO013 linear array was replaced by a portable C17 open-addressing table:

- key: live allocation base address;
- hash: mixed `uintptr_t` address value, internal only;
- collision resolution: linear probing;
- deletion: tombstone;
- load threshold: at most 75% occupied/tombstone slots before insertion;
- growth: power-of-two capacity with checked arithmetic;
- compaction: rehash when tombstones exceed one quarter of capacity.

Records store base, requested size, element count, element size, alignment,
canonical identity, diagnostic type name, source file and line. The registry is
active in debug and release. `uintptr_t` is used only internally under the
documented 64-bit ABI; E Language still exposes no pointer-to-integer conversion.

## 16. Registry collision handling

The fault harness brute-forces two synthetic base addresses sharing the same
hash bucket, inserts both, verifies both lookups, removes one, verifies the
other, and then removes it. Tombstone reuse is separately tested after deletion.
Thousands of real live allocations exercise repeated collisions and growth.

## 17. Registry transaction guarantees

- Rehash allocates and fills a new table before swapping; failure leaves the old
  table valid.
- Capacity arithmetic is checked.
- Allocation reserves capacity before user allocation; insertion failure frees
  the user block and reports `E-R0016`.
- Free removes the record before releasing native storage.
- Reallocation finds the record and checks identity before native `realloc`.
- Native reallocation failure leaves the record untouched.
- Pre-reallocation compaction prevents a fallible post-realloc metadata step.

## 18. Registry performance measurements

Hardware/toolchain: Apple M4, macOS 27.0.1 (Darwin 27.0.0), Apple clang 21.0.0,
`-O2`, single process, `clock()` CPU time, internal benchmark harness.

| Workload | Operations | Median seconds | Median ops/second |
|---|---:|---:|---:|
| Synthetic insert+lookup+remove, 200,000 keys | 600,000 | 0.017845 | 33,622,864 |
| Real allocate+lookup+free, 20,000 allocations | 60,000 | 0.004482 | 13,386,881 |

Observed synthetic range: 20.5–35.6 million ops/second; real range:
8.5–13.6 million ops/second. These are measurements on one machine, not a
theoretical complexity claim.

## 19. Debug leak reporting corrections

Debug leak reports now:

- sum requested bytes with checked addition;
- print a localized overflow marker instead of wrapping;
- print localized byte units in individual records;
- show at most eight records and summarize omitted records;
- remain advisory and do not change a successful exit status.

Release builds retain registry validation without installing the leak hook.
`atexit` registration failure is documented as “no leak hook installed”; the
runtime does not claim reporting is active and does not add a new observable
startup diagnostic.

## 20. Exact header resolution

Only exact `memoire.eh` and `memory.eh` standard-library imports resolve to
`elib.memory`. Path-prefixed near-misses such as `missing/memory.eh`,
`custom/memory.eh` and `../memory.eh` remain unresolved (`E-S0005`) and do not
inject memory symbols. Case sensitivity and language matching are preserved.
Duplicate imports still warn with `E-S0008`; wrong-language headers still report
`E-S0009`. Project-local resolution remains unimplemented and is not pretended.

## 21. Authoritative ELib module contract

`elib/memory/module.toml` is the single authoritative declaration. It records
canonical identity, version, implementation kind, native-runtime and shared-
implementation flags, both headers, and seven export specifications with
operation, canonical identity, French/English names, type/value arity, return
contract and implemented/deferred status. The semantic build script parses this
restricted TOML subset and generates Rust constants embedded in the compiler.
No metadata file is required in the user's working directory at runtime. The
contract test verifies all generated fields and deferred exports.

## 22. Additional semantic audit findings

Classified findings:

| Finding | Classification | Resolution |
|---|---|---|
| Local address escapes through a direct pointer-to-pointer call | Confirmed defect | `CallMayLocal` provenance; return rejection |
| Same escape through a pointer-to-pointer alias variable | Confirmed defect | Alias-aware slot target; conservative fallback |
| Call effects missed in loop/branch HIR replay | Confirmed defect | Expression call effects replayed through branches, loops and short-circuit paths |
| Local address stored into caller/heap aggregate | Confirmed defect | Assignment-storage lifetime check and aggregate mutation summaries |
| Registry could allocate metadata after moving realloc | Confirmed defect | Pre-realloc compaction and reservation |
| Leak byte total could wrap | Confirmed defect | Checked total with overflow report |
| Expired-pointer detection | Architectural limitation | Best-effort documentation |
| Pointer arrays | Deferred enhancement | Explicit `E-T0059` |
| `MemoryFree` of a pointer loaded from an aggregate | Unconfirmed candidate | Runtime null/registry checks retained |
| Full interprocedural alias analysis | Deferred enhancement | Conservative summaries documented |

No fabricated reproduction is reported.

## 23. Phase A correction commits

| Commit | Content |
|---|---|
| `aae3794` | Canonical runtime type identities |
| `04ed492` | Hash registry, deterministic fault injection and benchmark |
| `c73441a` | Authoritative ELib contract, exact imports and call provenance |
| `a5b3239` | Phase A architecture documentation |

Phase A local gates passed before Phase B implementation: formatting, clippy,
469 tests, workspace build, sanitizers and strict C17 memory harnesses.

## 24. Phase A quality and CI results

Phase A commit `a5b3239` passed the local acceptance gate: formatting, clippy,
469 tests, workspace build and sanitizers. **The mandatory independent Phase A
CI gate was not completed before subsequent DO014 implementation.** GitHub
connectivity prevented the Phase-A-only run from being queued at that time; this
is recorded as a process deviation, not hidden by later evidence. The final
tri-platform run
[`48822609713`](https://github.com/ansfidine/E-Language/actions/runs/48822609713)
covers the same Phase A commits as ancestors of `d1f6516`. An independent
Phase-A-only CI run could not be queued because GitHub connectivity failed at
the time; no known Phase A defect was left unresolved and the final run includes
the Phase A code.

## 25. Recursive structure declaration architecture

Structure resolution is staged:

1. discover names and predeclare nominal `StructId`/type identities;
2. resolve all fields with every nominal name visible;
3. reject forward by-value embedding and infinite by-value layouts;
4. calculate native layouts for the acyclic by-value graph;
5. generate forward C typedefs and dependency-ordered definitions.

The parser syntax is unchanged. Duplicate names and fields keep existing
diagnostics. Unknown names remain `E-T0028`.

## 26. Type dependency graph implementation

The by-value graph contains only structure embedding and fixed-array element
edges; pointer edges stop. Traversal is iterative with explicit stacks and
checked indices, avoiding recursive compiler stacks on large graphs. Cycle
members are collected from the active DFS path. Layout calculation is skipped
for invalid/cyclic structures after diagnostics are emitted.

Resource bounds remain: parser field/parameter limits, source and generated-C
budgets, semantic expression depth, aggregate size and nesting limits.

## 27. Self-referencing structure support

`struct Node { integer value; Pointer<Node> next; }` resolves, lays out as 16
bytes with 8-byte alignment, initializes `next` explicitly, accesses and assigns
the field, takes its address, allocates/reallocates/releases it and emits valid
C17. No recursive field expansion occurs in identity or layout analysis.

## 28. Mutually recursive structure support

`Parent -> Pointer<Child>` and `Child -> Pointer<Parent>` resolve without new
forward-declaration syntax. Generated C emits both forward typedefs before
either definition. Native tests link and traverse a French mutual pair and print
the expected values.

## 29. Recursive value-layout rejection

The compiler rejects:

- direct self-embedding (`struct Node { Node next; }`, `E-T0057`);
- indirect by-value cycles (`A` embeds `B`, `B` embeds `A`, `E-T0057`);
- cycles through fixed arrays (`E-T0057`);
- forward by-value embedding of a later structure (`E-T0056`).

A cycle containing a pointer edge is valid when the by-value graph is acyclic.
Diagnostics are localized and source-located.

## 30. Pointer field initialization

Positional and named initializers accept explicit `null` or compatible pointer
expressions. Ordering remains source-order and exactly once. Incompatible pointer
types report `E-T0002`; missing named fields report `E-T0046`; duplicate fields
keep existing diagnostics. Pointer-containing aggregate default construction is
rejected with `E-T0058`, including nested aggregates and arrays. Pointer arrays
are rejected with `E-T0059`.

Heap allocation does not initialize pointer fields; examples assign them
explicitly.

## 31. Pointer field access and assignment

`PointerValue(head).next`, nested member/index paths and direct structure values
all support reads and writes. The containing pointer is null-checked before
member access, and every loaded pointer dereference receives its own mandatory
runtime null check. Assignment lowers and validates the target storage before
right-hand-side side effects, preserving exactly-once evaluation.

## 32. Addressable pointer fields

`PointerAddress(node.next)` and
`PointerAddress(PointerValue(heap).field)` produce typed nested pointers through
the existing address operation. Automatic-field addresses participate in local
lifetime checks; heap-field addresses are treated as interior pointers, not as
allocation bases suitable for release.

## 33. Aggregate pointer provenance

Aggregate symbols carry `Clean`, `Caller` or `MayLocal` summaries. The analysis
tracks direct, nested and array initialization; positional/named initialization;
copies and assignments; field writes; heap/caller storage; pointer-to-pointer
calls; by-value calls; conditional branches; short-circuit expressions and loop
carried state. Known local addresses stored into caller/heap storage are rejected
at the assignment; returning a `MayLocal` aggregate or aggregate-derived pointer
is rejected with `E-T0010`.

The summary is intentionally aggregate-level. Once a local pointer may have
entered an aggregate, later field clearing may not recover `Clean`; aliases of
different pointer types are not fully tracked. This may reject some valid
programs but does not silently permit known local escapes.

## 34. Function-boundary analysis

By-value aggregate arguments and returns are summarized. Call results merge
argument summaries, so a caller cannot hide a local pointer through an identity
function. Pointer-to-aggregate calls conservatively mark targets when another
argument may carry a caller/local pointer. A callee cannot store its own local
address or local-containing aggregate into caller/heap storage; that assignment
is rejected directly. Valid caller-backed and heap-backed aggregate returns are
accepted.

## 35. Local-address escape regression tests

Regression coverage includes:

- direct aggregate return containing `PointerAddress(local)`;
- nested aggregate return;
- aggregate copy return;
- conditional field assignment;
- loop-carried field assignment;
- heap aggregate storing a local address;
- caller-owned aggregate mutation by a callee;
- pointer-to-pointer direct and alias escapes;
- by-value identity-function escape;
- positive caller-backed, heap-backed and local-within-scope cases.

## 36. Shallow-copy verification

Native bilingual tests copy a `Reference` structure, mutate the pointee through
the copy, and observe the original alias. The allocation is released once and all
aliases are explicitly cleared. By-value parameter and return copies preserve the
same shallow semantics. No hidden allocation, release, deep copy or ownership
transfer is generated.

## 37. Native layout and ABI verification

Pointer fields contribute 8-byte size and alignment. Tests assert:

- `Node`: size 16, alignment 8, `next` offset 8;
- `Tree`: size 24, alignment 8;
- array wrappers containing pointer-bearing structures;
- generated C static assertions for size, alignment and every field offset;
- existing pointer/`size_t`/string/primitive assertions unchanged.

No packed layout, user alignment or new ABI representation was introduced.

## 38. Native C17 code generation

The backend now emits one forward typedef per nominal structure, then complete
`struct` definitions in by-value dependency order. Self and mutual pointer fields
use the typedef name validly. Arrays of pointer-bearing structures continue to
use wrapper structs. Lowering remains from typed HIR, deterministic and bounded by
the shared generated-C writer. No textual keyword replacement is used.

## 39. Pointer-containing structure reallocation

Reallocating a node preserves its integer and pointer field values. Tests link a
resized node to an independent live node and verify both values after a possible
move. The compiler does not deep-copy, release or rewrite pointees, aliases,
self-references or links to the old address. Programmer-controlled updates are
required when other nodes reference a moved allocation.

## 40. French linked-list reference program

`examples/fr/linked_list.e` declares `Noeud` with `valeur` and `lien`, allocates
three nodes, links them, traverses with `tantque`, prints `10`, `20`, `30`, frees
the list and clears aliases. Every failure path frees all successfully allocated
nodes. The field name `lien` is used because `suivant` is an existing French
keyword.

## 41. English linked-list reference program

`examples/en/linked_list.e` mirrors the French program with `Node`, `value` and
`next`. It prints `10`, `20`, `30`, exits 0 and leaves zero unreleased user
allocations.

## 42. Traditional C17 linked-list reference program

`examples/reference/c17/linked_list.c` is hand-written pedagogical C17, not
compiler output. It compiles with
`-std=c17 -Wall -Wextra -Werror -pedantic`, prints `10`, `20`, `30` and exits 0.
The E examples use `elib.memory`; the C file demonstrates the traditional
untyped `malloc`/`free` equivalent.

## 43. Reference program execution results

| Program | Output | Exit | Unreleased user allocations |
|---|---|---:|---:|
| `examples/en/linked_list.e` | `10\n20\n30\n` | 0 | 0 |
| `examples/fr/linked_list.e` | `10\n20\n30\n` | 0 | 0 |
| `examples/reference/c17/linked_list.c` | `10\n20\n30\n` | 0 | not applicable |

## 44. Allocation failure-path cleanup results

A deterministic harness compiles the English example with fault injection and
fails the first, second and third `MemoryAllocate<Node>` call independently. Each
case returns status 1 with `live=0`; no successfully allocated node leaks. The
success case prints the list and reports `status=0 live=0`. The DO013 dynamic
memory examples already release the preserved original allocation when
reallocation fails; no example replaces the only handle with a potentially null
result without cleanup.

## 45. Bilingual semantic parity

French and English tests cover pointer field declarations, recursive and mutual
structures, explicit initialization, field access/assignment/addressability,
escape rejection, shallow copies, linked-list execution, diagnostics and leak
behavior. Keyword spellings differ but semantic outcomes and runtime values are
equivalent. Generated C is not required to be byte-identical when names and
source locations differ.

## 46. Diagnostics catalogue changes

| Code | Meaning |
|---|---|
| `E-T0056` | Forward by-value structure embedding |
| `E-T0057` | Recursive by-value layout |
| `E-T0058` | Implicit pointer-containing aggregate initialization |
| `E-T0059` | Pointer array deferred |

Existing `E-T0010` continues to report proven local-address escape. All new
messages have French and English renderings and source spans where a source
location exists.

## 47. Compiler resource protection

Preserved: source size, generated-C 64 MiB, token/parser nesting, binary chain,
initializer size, function parameter and structure field counts, aggregate size,
function storage, diagnostics cap and semantic expression depth. Added bounded
handling: iterative structure dependency traversal, checked structure indices,
aggregate summary maps, call-effect traversal and registry capacity/rehash
arithmetic. Compiler limits remain distinct from user heap limits.

## 48. Automated test counts

`cargo test --workspace`: **484 passed, 0 failed**.

| Suite | Tests |
|---|---:|
| CLI integration | 38 |
| CLI unit | 3 |
| Memory-module contract | 2 |
| Memory-runtime fault harness | 1 |
| Linked-list fault harness | 1 |
| Native execution | 101 |
| Codegen unit | 40 |
| Diagnostics unit | 12 |
| Lexer unit | 79 |
| Lexer parity | 5 |
| Parser unit | 48 |
| Parser bilingual parity | 9 |
| Semantic unit | 135 |
| Type-table unit | 10 |

## 49. Native execution test counts

**101 native execution tests pass.** New coverage includes pointer-containing
shallow copies, pointer-field reallocation, recursive trees, mutual references,
by-value aggregate boundaries, linked-list empty/single/multi-node cleanup and
allocation failure at every construction stage.

## 50. Skipped-test counts

Local run: **0 skipped**. A native compiler was available, so `ensure_native`
executed every native test. CI sets `EC_REQUIRE_NATIVE_TESTS=1`; a missing
compiler is a hard failure, not a silent skip. The memory-runtime and linked-list
fault harnesses also fail closed under that variable.

## 51. Sanitizer results

`scripts/sanitizers.sh` passes with ASan and UBSan. It covers existing arithmetic,
bounds, loop, conversion, aggregate and null cases plus memory allocation,
reallocation, release, zero count, free-null, double free, invalid reallocation
and invalid dynamic count. The linked-list and fault harnesses are additionally
compiled with strict warnings and executed natively.

## 52. Exact implementation commits

| Commit | Content |
|---|---|
| `aae3794` | Canonical runtime type identities |
| `04ed492` | Hash registry, deterministic fault injection and benchmark |
| `c73441a` | Authoritative ELib contract, exact imports and call provenance |
| `a5b3239` | Phase A documentation |
| `3a84882` | Recursive structures, pointer fields and aggregate provenance |
| `fe7ca58` | Pointer-containing aggregate function-boundary test |
| `d1f6516` | DO014 language documentation |

The report commit follows these implementation commits. No merge or tag was
created.

## 53. Exact final branch HEAD

Final report head: `c6795e9` (DO014 technical report). The preceding
implementation head is `d1f651645c4b774cae28fb1428961f7c78700f25`
(`d1f6516`). A documentation-only evidence update follows this report and is
verified by the latest branch run.

## 54. GitHub Actions run identifiers

Phase A independent run and final branch runs are recorded here after CI:

| Run | Commit | Result |
|---|---|---|
| Final implementation run | [`48822609713`](https://github.com/ansfidine/E-Language/actions/runs/48822609713) | success on Ubuntu, macOS and Windows at `d1f6516` |
| Final report run | [`48824524957`](https://github.com/ansfidine/E-Language/actions/runs/48824524957) | success on Ubuntu, macOS and Windows at `c6795e9` |

Both runs include all Phase A and Phase B compiler changes. The report/evidence
update after this section is documentation-only. A previous run is never used as
evidence for untested compiler changes.

## 55. Remaining limitations

- Expired pointer values are indeterminate under C17; double-release,
  use-after-release and address-reuse detection are best-effort only.
- Aggregate provenance is summary-based; it can reject valid programs after a
  local pointer may have entered an aggregate.
- Aliases of different pointer types are not fully tracked.
- Reallocating a referenced node does not repair self-references or links.
- Pointer arrays, pointer arithmetic/indexing, dynamic arrays, array decay,
  general pointer equality, general generics, ownership/borrowing types,
  `MemorySize/Copy/Move/Fill`, FFI, packages, file I/O and OOP remain deferred.
- No complete temporal memory safety or cross-module ABI identity is claimed.

## 56. Unresolved owner decisions

- Whether/when to introduce a pointer representation that can provide complete
  temporal safety.
- Pointer arrays, pointer arithmetic/indexing and dynamic arrays.
- General pointer equality, casts and ordering.
- General ownership/borrowing annotations.
- Project-local include resolution, package management and FFI.
- `MemorySize/Copy/Move/Fill`.
- Cross-module/ABI type identity.
- Switch statements, dynamic strings and file I/O.

## 57. Recommended next milestone

A DO015 focused on one of:

1. dynamic arrays and safe pointer indexing/arithmetic with bounds/provenance;
2. project-local module resolution and a stable cross-module type identity;
3. a broader collections layer built on the now-supported recursive node
   structure.

Pointer arrays and dynamic arrays should precede a general collections layer.
A stronger temporal-safety design must be isolated as an owner decision because
it changes the raw-pointer representation.

## 58. Final completion assessment

Phase A corrections are implemented and locally verified: canonical identities,
hash registry, deterministic failure injection, exact imports, one authoritative
contract, corrected call provenance, leak arithmetic and reallocation metadata.
Phase B is implemented and locally verified: pointer fields, recursive and
mutually recursive structures, recursive layout rejection, explicit
initialization, aggregate provenance, shallow copies, native code generation and
bilingual linked-list examples with complete failure-path cleanup.

Definition-of-done items are satisfied locally except independent review and
final tri-platform CI confirmation. Implementation completion is not
architectural acceptance; final acceptance remains subject to independent
repository inspection and project-owner authorization.
