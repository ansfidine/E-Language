# E Language — Technical Report — Development Order 018

**Branch:** `feature/do018-elib-stabilization`  
**Base:** `77f2dc497ade4135d5e760019e807dab68e92479`  
**Status:** implementation, investigation and Gates A–F complete. No merge, tag,
force-push or release publication was performed.

## 1. Executive summary

DO018 resolved all six DO017 audit findings, stabilized the collection and
extended-memory contracts, made collection metadata failures recoverable,
unified ELib memory/collection metadata under one validated schema, investigated
bounded heap initialization tracking, added executable documentation
verification, and delivered native C interoperability and file-library
architecture proposals.

Local results: **589 tests pass**, including **134 native execution tests**.
Formatting, Clippy, workspace build, sanitizers, deterministic fault harnesses,
strict C17 references and documentation examples pass. Gates A–F passed
Ubuntu, macOS and Windows CI on their exact commits.

## 2. Exact starting baseline

- Official directory: `/Users/ansfidine/Desktop/Projects/E Language`.
- Starting branch: `feature/do017-dynamic-arrays`.
- Exact baseline and remote head:
  `77f2dc497ade4135d5e760019e807dab68e92479`.
- Working tree clean; one official worktree.
- DO017 report: 575 tests / 130 native, conditionally accepted.
- Baseline local gates were rerun before changes: 575 tests, fmt, Clippy, build
  and ASan/UBSan passed.

## 3. Owner-approved decision reconciliation

All 22 decisions were implemented or investigated within their boundaries:

- A01: six findings have documented dispositions; confirmed defects corrected.
- A02: six collection operation contracts stabilized.
- A03: zero-capacity allocation-free creation retained.
- A04: collection allocation/metadata failures recoverable.
- A05: typed resize initialization preserved with exactly-once fill.
- A06: non-copying descriptor queries preserved.
- A07: explicit typed-pointer descriptor mutation preserved.
- A08: descriptor ownership duplication remains rejected.
- A09: release resets descriptors and repeated empty release is valid.
- A10: length/capacity/registered bytes use `long`.
- A11/A12: extended-memory signatures and return contracts stabilized.
- A13: null free no-op; other null memory operations rejected.
- A14: zero-count operations validate before no-op.
- A15/A16: initialization investigation completed; restricted element matrix
  retained.
- A17: ELib metadata unified and validated.
- A18: documentation examples execute in CI.
- A19/A20: interoperability and file proposals delivered, not implemented.
- A21: deferred boundaries preserved.
- A22: French, English, mixed, reverse and C17 references delivered.

## 4. Complete commit history

| Commit | Content |
|---|---|
| `25e5129` | Phase A: six audit corrections |
| `ff69a9e` | Phase A CI correction: noreturn MSVC diagnostics |
| `e47b8b4` | Phase B: stable collection and memory contracts |
| `d7dd511` | Phase C: unified validated ELib metadata |
| `8037567` | Phase C CI correction: Windows metadata fixture line endings |
| `330fc90` | Phase D: heap initialization investigation |
| `96cc4e0` | Phase E: executable documentation and references |
| `1b95d37` | Phases F/G: interoperability and file architecture |
| `6fad6ae` | Integrated report and final status evidence |
| final evidence commit | Final CI recording |

## 5. Baseline test results

Baseline before modifications: 575 tests / 130 native, 0 failures, 0 skipped in
the default run. Formatting, Clippy, workspace build, sanitizers and DO017 CI
were green. These baseline results were locally rerun, not inferred from prior
CI.

## 6. All six audit findings

| Finding | Disposition |
|---|---|
| A1 recoverable registry allocation failures | Confirmed defect; corrected |
| A2 permanent API contracts | Contract reconciliation stabilized |
| A3 heap initialization limitations | Confirmed limitation; investigated |
| A4 ELib contract fragmentation | Confirmed architecture debt; migrated |
| A5 invalid documentation example | Confirmed defect; corrected |
| A6 descriptor lifetime/aliasing | Conservative gaps confirmed; corrected/restricted |

Full dispositions: `docs/development/DO018_AUDIT_DISPOSITIONS.md`.

## 7. Reproduction evidence

- A1: collection harness forced registry preparation failure; DO017 aborted
  instead of returning false.
- A5: the documented `long i * 10` append into `DynamicArray<integer>` was
  rejected by existing narrowing rules.
- A6: indexed assignment with a descriptor-shrinking RHS was accepted before
  logical-range effects were tracked.
- A3: the uninitialized heap-read example was accepted by design.
- A4: memory/collection contracts existed in TOML, Rust constants, dispatch,
  docs and translation tables.
- A2: provisional null/zero-count documentation conflicted with approved DO018
  behavior.

## 8. Root causes

- A1: public fatal wrappers were reused directly by collection growth, so
  fallible registry preparation could not be classified.
- A2: DO017 provisional signatures were not separated from approved behavior.
- A3: no initialization-state analysis existed; allocation intentionally returns
  uninitialized storage.
- A4: build-time memory metadata and hardcoded collection metadata evolved
  independently.
- A5: numeric conversion rules were correct; the example was wrong.
- A6: effects tracked heap release/reallocation and pointer mutation, but not
  descriptor logical-range invalidation.

## 9. Corrections

- Added recoverable allocation/reallocation cores and failure classification.
- Public memory wrappers preserve existing fatal registry behavior.
- Collection append/resize use recoverable cores and return false on user,
  registry, native or range failure.
- Added `mutates_collections` function effects and `E-T0075` for indexed
  collection assignment whose RHS may append/resize/free.
- Migrated public metadata into one schema/parser/validator and generated
  contracts.
- Corrected the documentation example to an integer append counter and added an
  executable test.
- Stabilized null/zero-count contracts and added tests.

## 10. Permanent regression tests

- `collection_runtime_faults.rs`: initial/growth registry failure, expansion,
  forced rehash, native alloc/realloc failure, overflow, moving/same-address,
  failed append/resize preservation, release/reuse, retry, zero leaks.
- Semantic tests: descriptor lifetime escape, cross-module/recursive collection
  effects, exactly-once resize fill, release/reuse, contract arity/type/null/
  import/language scoping.
- Metadata tests: valid generated parity, malformed schema/fields, duplicate
  IDs/names/headers, runtime capabilities.
- Documentation manifest test: eight French/English/mixed/reverse references,
  debug/release profiles, exact output.
- Runtime dependency test: memory-only, collection-only, both, neither and
  single registry/descriptor definitions.
- C17 references: stabilized collection/memory and modular equivalents.

## 11. Recoverable allocation architecture

Generated runtime defines result classes: OK, user failure, registry metadata
failure, range failure, invalid argument and invalid allocation. Internal
`ec_memory_allocate_core`/`ec_memory_reallocate_core` perform validation,
fallible preparation, native operation and non-fallible registration. Public
wrappers map classes to established diagnostics/return conventions. Collection
helpers map recoverable classes to false and invalid descriptor/type/layout to
controlled diagnostics.

## 12. Registry failure atomicity

Metadata preparation occurs before native allocation/reallocation. Registry
rehash may relocate records; positions are reacquired afterward. A snapshot is
taken while the original allocation is valid. After successful native
reallocation no metadata allocation occurs; the old record is retired and the
reserved new record is installed. Failures before native mutation leave the
original record and descriptor unchanged. Same-address simulation remains
bookkeeping-only.

## 13. Collection effect analysis

Function effects now include `mutates_collections`, propagated through the same
fixed point as heap release and pointer mutation. Append, resize and free seed
the effect; queries do not. Unknown calls are conservative. Indexed collection
assignment whose RHS may mutate a descriptor is rejected with `E-T0075`, even
across modules and recursion. Ordinary pure-value assignment remains accepted.

## 14. Descriptor lifetime restrictions

Rejected: direct/indirect descriptor copy, by-value signatures, descriptor
fields, fixed arrays, pointer-to-pointer descriptor locals, descriptor returns,
descriptor pointer fields/returns, element addresses and descriptor copy via
memory operations. Allowed: typed descriptor pointers for approved mutable
collection operations and non-copying queries through a descriptor variable or
`PointerValue` descriptor pointer. Aliases are not ownership copies; no move,
borrow or reference-counting semantics are introduced.

## 15. Final collection contracts

`ArrayCreate<T>(0) -> DynamicArray<T>`; `ArrayAppend(Pointer<DynamicArray<T>>,
T) -> boolean`; `ArrayLength/Capacity -> long`; `ArrayResize(Pointer<
DynamicArray<T>>, long, T) -> boolean`; `ArrayFree(Pointer<DynamicArray<T>>) ->
void`. See section 21 of DO018 and ADR-068 for exact rules.

## 16. Final extended-memory contracts

`MemorySize(pointer) -> long`; `MemoryCopy(destination, destinationOffset,
source, sourceOffset, count) -> void`; `MemoryMove(...) -> void`;
`MemoryFill(destination, offset, count, value) -> void`. Free(null) is a no-op;
other null uses are controlled diagnostics; zero-count validates then no-ops;
copy rejects overlap and move permits it. ADR-069 records the contract.

## 17. ELib metadata architecture

`elib/memory/module.toml` and `elib/collection/module.toml` share one schema
loaded by `compiler/semantic/elib_metadata.rs`, included by the build script and
unit tests. Generated `elib_contract.rs` exposes modules, exports, type names
and backward-compatible memory descriptors. Standard-module resolution and
collection vocabulary use generated metadata; semantic dispatch and codegen use
stable operation identities.

## 18. Metadata schema validation

Validated: schema version, required module/header/type/export fields, canonical
prefixes, unique module/export/operation/canonical IDs, bilingual names, header
aliases, categories, implementation classes, statuses, arity, return contracts
and runtime capabilities. Unknown keys/sections and malformed values fail the
build. Unit tests mutate valid documents and assert deterministic rejection.

## 19. Prelude preservation

The Prelude remains E-authored and automatically available without an explicit
import. Its five arithmetic functions were not converted into compiler
intrinsics and no general overloading/generic arithmetic was introduced.

## 20. Bilingual parity

Memory and collection names come from the same metadata and resolve per source
language mode. Wrong-language operation spellings remain undefined; French and
English references produce equivalent numeric output. Module diagnostics,
metadata tests and documentation tests cover both modes. User-defined
identifiers are never translated.

## 21. Heap initialization investigation

Current allocation still returns uninitialized storage; reallocation preserves
bytes and exposes new uninitialized storage. The investigation evaluates static,
per-element bitmap, range, hybrid and debug-only models, granularity
(allocation/element/field/byte), reallocation and copy/move propagation,
metadata failure atomicity and C17 representation limits. No mandatory policy
was enabled. See `docs/architecture/HEAP_INITIALIZATION_TRACKING.md`.

## 22. Prototype results

The isolated C17 prototype compared untracked, bitset and bounded-range models.
At 1M elements: sequential 0.315/3.478/0.597 ms; sparse 0.002/0.009/0.384 ms;
resize 0.167/2.619/0.053 ms; copy/move 0.828/2.517/0.184 ms; structures
0.842/2.695/0.757 ms; 64 allocations 0.087/2.029/0.061 ms
(untracked/bitmap/ranges). These are single-machine prototype observations, not
language guarantees. Bitmap overhead is predictable but significant; ranges are
cheap for dense intervals and degrade with sparse fragmentation.

## 23. Documentation verification

`tests/documentation/examples.tsv` records classification, documentation path,
mode, source files, expected output/error, C17 relationship and profiles.
`documentation_examples.rs` executes runnable/multi-file examples and checks
compilation/diagnostic classes. Eight stabilized references run in both or
recorded profiles. Fragments and future syntax are explicitly classified. C17
references compile and execute with strict settings.

## 24. Native interoperability proposal

`docs/architecture/NATIVE_C_INTEROPERABILITY.md` defines boundary classes,
primitive ABI mapping, string rules, ownership/lifetime, effects, errors,
security, initial subset and deferred features. No external declaration syntax,
native linking, pointer casts, callbacks or dynamic loading was implemented.

## 25. File-library proposal

`docs/architecture/FILE_LIBRARY_PROPOSAL.md` proposes `elib.file` with
`fichier.eh`/`file.eh`, path helpers and explicit typed handles, comparing error
models and documenting POSIX/Windows mapping, encoding, large files, security
and DO019 decisions. No file operation was added to the lexer, parser, registry
or runtime. `ecrire`/`write` remain distinct from console output.

## 26. French reference programs

- `examples/fr/collection_stabilisee.e` — full collection lifecycle, output
  labels and numeric `5/10/20/35/40/50/100/100/100/455/0`.
- `examples/fr/memoire_stabilisee.e` — typed memory lifecycle, output
  `20/99/10/10/50/10`.
- `examples/modular/fr/collection_stabilisee/` — public sum module, output 100.

## 27. English reference programs

- `examples/en/stabilized_collection.e`
- `examples/en/stabilized_memory.e`
- `examples/modular/en/stabilized_collection/`

Numeric results match French; labels are localized.

## 28. Mixed-language reference projects

`examples/modular/mixed/stabilized_collection/` uses an English consumer of a
French collection module. `stabilized_collection_reverse/` uses a French
consumer of an English module. Both output 100 and preserve user-defined
identifiers.

## 29. Traditional C17 reference projects

- `examples/reference/c17/stabilized_collection.c`
- `examples/reference/c17/stabilized_memory.c`
- `examples/reference/c17/modular/stabilized_collection/`

They compile with strict C17 settings and produce equivalent observable output.
They are pedagogical, not generated C, and do not reproduce E's registry or
universal checked indexing.

## 30. Actual generated C17 inspection

Generated C includes one memory registry, one `ec_dynarray` descriptor typedef,
recoverable core helpers, fatal public wrappers, one collection helper set,
canonical type tags, bounds/range/null checks and per-module `#line` mappings.
Collection-only programs include internal memory capability without exposing
memory source names. Metadata-driven names are translated at semantic/codegen
boundaries; generated operation identity remains stable. No fallible metadata
allocation occurs after successful native reallocation.

## 31. Automated test breakdown

| Suite | Tests |
|---|---:|
| CLI integration | 38 |
| CLI unit | 11 |
| Modular audit | 8 |
| C17 reference | 1 |
| Documentation | 1 |
| ELib runtime | 1 |
| Collection fault harness | 1 |
| Extended-memory fault harness | 1 |
| Memory-module contract | 2 |
| Memory-runtime fault harness | 1 |
| Linked-list fault harness | 1 |
| Native execution | 134 |
| Codegen unit | 42 |
| Diagnostics unit | 12 |
| Lexer unit | 80 |
| Lexer parity | 5 |
| Parser unit | 49 |
| Parser bilingual parity | 9 |
| Semantic unit | 182 |
| Type-table unit | 10 |
| **Total** | **589** |

## 32. Native execution test breakdown

134 native tests cover existing language/runtime behavior plus collection
failure/reuse, exactly-once resize fill, zero-count/null memory contracts,
maximum counts, public/structure/modular projects, reference programs and
debug/release parity.

## 33. Skipped-test accounting

Default local runs reported 0 skipped tests and 0 failed suites. Native/C17
tests skip only when no C17 compiler is available and
`EC_REQUIRE_NATIVE_TESTS` is unset; CI provides compilers. Symbolic-link
limitations are reported by their tests. No unexecuted test is reported as
passed.

## 34. Sanitizer results

`scripts/sanitizers.sh` passed with ASan/UBSan on the final local state. Coverage
includes existing arithmetic/control-flow/aggregate/null/memory cases, cross-
module indexing, collection growth/bounds/release and extended-memory ranges/
overlap. Windows sanitizer coverage remains a documented limitation.

## 35. Deterministic fault results

Collection harness confirms recoverable first/growth/resize failures, registry
initialization/expansion/rehash failure, native allocation/reallocation failure,
capacity overflow, moving/same-address simulation, failed-state preservation,
release after failure, retry and zero live allocations. Public registry-failure
contracts are unchanged. Same-address simulation is not native lifetime proof.

## 36. Debug and release results

Documentation manifest executes collection/memory references in debug and
release where recorded; dynamic-array profile tests and modular examples pass in
both. Mandatory null, type, identity, bounds and range checks remain active in
both profiles. Debug leak reporting remains additional instrumentation.

## 37. Performance measurements

Environment: Apple M4, 32 GiB RAM, macOS 27.0.1 arm64, Apple clang 21.0.0,
release E compiler, `-O2` native builds, warm runs after first execution.
DO018 observations (first / warm min / warm median):

| Workload | DO018 |
|---|---|
| Append + traverse 200,000 integers | 0.0222 / 0.0039 / 0.0051 s |
| Fill + copy + move 1,000,000 longs | 0.0203 / 0.0049 / 0.0057 s |
| Check 50-module project | 0.0056 / 0.0040 / 0.0044 s |
| Translate 50 modules to C | 0.0047 / 0.0046 / 0.0057 s |
| Build 50-module executable | 0.181 / 0.152 / 0.162 s |

DO017 warm medians were 0.0057 s append/traverse, 0.0074 s memory, 0.0038 s
check, 0.0036 s translate and 1.328 s build. The DO018 build observation is
substantially lower but native-compiler caching and machine state differ; it is
not claimed as a compiler optimization. No clear runtime regression was
observed. Results are single-machine observations, not guarantees.

## 38. Documentation and ADR updates

Added ADR-068/069 (stable contracts), ADR-070 (unified metadata), ADR-071
(initialization proposal), ADR-072 (C interoperability proposal) and ADR-073
(file-library proposal). Updated README, language/type/memory specifications,
ELib architecture, module metadata, compiler architecture, memory library,
modular guide, reference README, status, roadmap, changelog and release notes.
Executable documentation policy and manifest are documented.

## 39. Exact sequential CI evidence

| Gate | Commit | Run | Result |
|---|---|---|---|
| A implementation | `25e5129` | `48946302908` | Windows failure (C4702), corrected |
| A | `ff69a9e` | `48946631933` | success |
| B | `e47b8b4` | `48946933352` | success |
| C implementation | `d7dd511` | `48948487948` | Windows failure (CRLF fixture), corrected |
| C | `8037567` | `48948716408` | success |
| D | `330fc90` | `48949138853` | success |
| E | `96cc4e0` | `48949623703` | success |
| F/G | `1b95d37` | `48949895742` | success |
| Report head | `6fad6ae` | `48950316504` | success |
| Final evidence head | final documentation-only commit | final run | recorded in status/final response |

All gates ran formatting, Clippy, tests, build and platform sanitizers where
supported.

## 40. Known limitations

- Collection metadata failures are recoverable only within representable ranges;
  invalid descriptor/type/layout states remain fatal diagnostics.
- Descriptor aliasing is conservative; no borrow checker or complete lifetime
  proof.
- Persistent element addresses, pointer-valued elements and nested arrays remain
  rejected.
- Heap initialization is not tracked; direct uninitialized reads remain the
  programmer's responsibility.
- Metadata schema covers current standard modules; package/user metadata is not
  supported.
- C interoperability and file operations are proposals only.
- Registry cannot detect every stale pointer, address reuse or double free.
- Sanitizer success is not proof of complete memory safety.

## 41. Pending owner decisions

Nonzero `ArrayCreate` policy; pointer-valued/nested collection elements; stable
element addresses; deep-copy/ownership transfer; mandatory/opt-in/debug heap
initialization policy and granularity; C interoperability syntax/linkage/types/
ownership/errors/callbacks; file module/syntax/handle/error/encoding/path policy;
public resource guarantees; package manifests; header constants/aliases;
re-exports; cross-module forward declarations; separate object compilation.

## 42. Deferred features

General user generics, overloading, automatic ownership/move, GC/reference
counting, pointer-valued collection elements, nested descriptors, persistent
element addresses, nonzero initial capacity, unrestricted pointer arithmetic,
general FFI/callbacks/external linking, object compilation, packages, remote
imports, file implementation, string builders, OOP, ELS, EDB, EPM and eStudio.

## 43. Final repository status

- Branch: `feature/do018-elib-stabilization`.
- No merge, tag, force-push or release publication.
- Report copy: `/Users/ansfidine/Desktop/E Language Report/`.
- Report-head CI is green at `6fad6ae` run `48950316504`.
- Exact final evidence-head CI is recorded in project status and the external
  delivery message after the documentation-only evidence commit.

## 44. Proposed Development Order 019

**DO019 — File Operations and Standard Input/Output** (proposal only).

Proposed scope after owner approval:

1. Approve the file module identity, headers, handle/error model and path policy.
2. Implement explicit file handles and a small whole-file helper surface.
3. Define UTF-8/text/binary, partial-write, EOF, close/reclose and large-file
   behavior.
4. Add deterministic filesystem failure tests and cross-platform CI references.
5. Preserve `afficher`/`display` versus `ecrire`/`write` separation.
6. Defer native FFI unless separately approved.
7. Keep one C17 translation unit and existing memory/collection contracts.

DO019 must not begin without owner authorization and independent DO018 review.
