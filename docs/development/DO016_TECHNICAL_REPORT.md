# E Language — Technical Report — Development Order 016

**Branch:** `feature/do016-modular-compilation`  
**Base:** `6e73084` (`feature/do015-checked-pointer-indexing`)  
**Status:** implementation and local verification complete; Gate A, Gate B and
final tri-platform CI are recorded below. No merge, tag, force-push or release
publication was performed.

## 1. Executive summary

DO016 corrected five remaining DO015 correctness concerns, then established
foundational modular compilation. Project-local quoted `.eh` imports now resolve
as semantic module contracts with typed function declarations, sibling `.e`
implementations, canonical identities, dependency deduplication, cycle
diagnostics, private implementation functions and mixed French/English modules.
Multiple source files compile into one C17 translation unit and one native
executable with one shared runtime registry and per-file source mapping.

Local results: **513 tests pass**, including **116 native execution tests**;
formatting, clippy, workspace build, ASan/UBSan, modular sanitizer projects and
French/English/mixed/C17 reference projects pass. Gate A and Gate B each passed
independent Ubuntu/macOS/Windows CI.

## 2. Owner-approved decision reconciliation

All fourteen approved decisions were implemented:

1. DO015 audit corrections: A–E addressed.
2. Modular compilation before dynamic arrays: yes.
3. Quoted project-local `.eh` imports: implemented.
4. Typed header declarations and matching definitions: implemented.
5. Semantic module resolution: no textual preprocessing.
6. Duplicate import deduplication and cycle diagnostics: implemented.
7. Declaration-definition compatibility and symbol conflicts: implemented.
8. Multiple source files into one native executable: implemented.
9. Stable module-aware symbols/types: implemented for the supported subset.
10. French and English modules in one project: implemented and tested.
11. No automatic user-identifier translation: implemented and tested.
12. Reusable ELib module resolution: standard-module registry added.
13. Deferred boundaries preserved.
14. French, English, mixed and C17 reference projects: added.

## 3. Starting branch and exact baseline

- Official directory: `/Users/ansfidine/Desktop/Projects/E Language`.
- Base branch: `feature/do015-checked-pointer-indexing`.
- Exact base: `6e73084654d8e942d24a890307f73ce307a6378b`.
- Working tree clean and local/remote matched before branching.
- No duplicate project directory or worktree.

## 4. Development branch

Created `feature/do016-modular-compilation` from the exact baseline. The branch
was pushed normally to `origin`; no force-push was used.

## 5. Complete commit history

| Commit | Content |
|---|---|
| `2e24dee` | Phase A DO015 correctness corrections |
| `1b01828` | Semantic modular compilation, headers, cross-module identities, native multi-file builds and modular reference projects |
| documentation commit | DO016 ADRs, guide, status, release notes and this report |

The final report/evidence commit is documentation-only.

## 6. Initial test results

Baseline before changes: 498 tests, 110 native execution tests, 0 failures,
0 skipped. Formatting, clippy, workspace build, sanitizers and DO015 CI runs
were green. Local baseline gates were rerun before Phase A.

## 7. Aggregate invalidation reproduction

Reproduced against DO015:

```e
struct Box { Pointer<integer> data; }
function integer release(Box box) { MemoryFree(box.data); return 10; }
ptr[0] = release(box);
```

DO015 accepted the program because invalidation detection checked only directly
pointer-typed call arguments, not structures containing pointers.

## 8. Aggregate invalidation correction

`expression_contains_invalidating_call` now treats any argument whose type
`TypeTable::contains_pointer` recognizes as potentially invalidating. This covers
direct pointers, structures, fixed arrays, nested aggregates and pointer-
containing arrays. Heap-indexed assignment with such an RHS reports `E-T0062`.
Permanent tests cover Box, nested Outer/Inner and pointer-array arguments.

## 9. Index-expression invalidation reproduction

Reproduced:

```e
function integer index(Pointer<integer> ptr) { MemoryFree(ptr); return 0; }
display ptr[index(ptr)];
```

DO015 evaluated and captured `ptr`, then evaluated the index call and passed the
expired pointer to the registry.

## 10. Index-expression correction

Heap-index semantic analysis now checks the index expression with the same
conservative pointer/aggregate effect analysis and rejects it with `E-T0063`
before code generation. The base remains evaluated first; no unsafe registry
lookup is generated.

## 11. Reallocation-count invalidation

Reproduced:

```e
MemoryReallocate<integer>(ptr, count(ptr)); // count frees ptr
```

The pointer is captured before the count expression. Semantic analysis now
rejects count expressions containing pointer/aggregate calls or memory
release/reallocation with `E-T0064`. Left-to-right and exactly-once evaluation
remain unchanged for accepted programs.

## 12. Nested lvalue invalidation

The existing heap-index validation is reached through nested member/index paths,
address-of operands and pointer dereferences. Index expressions are checked
regardless of the surrounding lvalue shape. Assignment destination validation is
materialized before RHS evaluation; Phase A RHS invalidation checks remain
active. Regression coverage includes direct and nested aggregate arguments.

## 13. Partial aggregate provenance

Reproduced:

```e
Pointer<integer> values[2] = { &first, &second };
Pointer<Pointer<integer>> slot = PointerAddress(values[1]);
PointerValue(slot) = null; // must not erase first element's local address
return values;
```

DO015 allowed the return because the pointer-target update replaced the entire
aggregate summary. The update now merges conservatively instead of overwriting.
Whole-variable aggregate assignment still replaces the variable summary.

## 14. Alias and indirect-write regression coverage

Existing tests for pointer-to-pointer aliases, aggregate copies, element writes,
conditional/loop updates, heap/caller storage, parameters and returns remain
green. New tests cover partial pointer-array updates and known local escapes.
Conservative aggregate-level summaries may retain `MayLocal` after a later field
clear, preventing false negatives at the cost of possible false positives.

## 15. Reallocation layout validation

`ec_memory_reallocate` now checks:

- live exact base;
- canonical type identity;
- element size;
- element alignment;

before native reallocation and before zero-count release. Mismatch is `E-R0014`.
Deterministic harness modes cover size mismatch, alignment mismatch and
zero-count release with mismatched layout.

## 16. Same-address test guarantees

The deterministic same-address mode retains the same live block for non-growing
size. It verifies registry bookkeeping and data preservation; it does **not**
claim that a genuine native `realloc` returning the same numerical address
preserves the original C17 object's lifetime. Moving simulation, native
reallocation, failure modes and sanitizer execution are documented separately.

## 17. Native lifetime limitations

The raw-pointer ABI is unchanged. The registry does not provide universal
use-after-free, stale-pointer, address-reuse or double-free detection. Successful
realloc invalidates the old pointer and its aliases under C17 rules. No fat
pointers, ownership types, generation tags or automatic alias invalidation were
introduced.

## 18. Gate A results and CI evidence

Phase A commit `2e24dee` passed:

- formatting and clippy with warnings denied;
- 501 tests, workspace build;
- deterministic memory-runtime harness;
- ASan/UBSan;
- strict C17 reference compilation;
- bilingual diagnostic checks.

CI run [`48925398241`](https://github.com/ansfidine/E-Language/actions/runs/48925398241)
passed Ubuntu, macOS and Windows for `2e24dee`.

## 19. Existing architecture assessment

The previous pipeline was single-source: driver lex/parse/analyze one `Program`,
then codegen used one `SourceFile`. Diagnostics had spans but no project source
identity. Semantic functions/types used one table. ELib memory was a special
header resolver. DO016 extended these components rather than creating a parallel
compiler.

## 20. New module representation

Internal module units contain:

- canonical `local:<relative-stem>` identity;
- header and implementation source indices;
- dependency module IDs;
- source paths;
- root flag.

The driver owns parsed programs and a project source map. Semantic analysis
receives borrowed `ModuleInput` units in dependency order and emits one HIR
program. HIR functions carry their module identity and source index.

## 21. Source management

Each file is read with a 16 MiB bound, decoded, lexed, parsed and assigned a
stable source index. Lexical/parser diagnostics render against that source
immediately. Semantic diagnostics carry an optional source index; the driver
selects the original source for rendering.

## 22. Header grammar

Headers use the existing language syntax plus bodyless declarations:

```c
@lang en;
function integer square(integer number);
```

```c
@lang fr;
fonction entier carre(entier nombre);
```

Parameters, arrays, pointers, structures in implementation files and existing
type rules are reused. Header function bodies report `E-M0009`; public structure
declarations report `E-M0008` pending owner approval.

## 23. Local import resolution

Quoted imports resolve relative to the importing file, canonicalize, and must
remain inside the root source directory. Absolute paths and `../` escapes are
`E-M0012`. Missing headers are `E-M0013`. Non-`.eh` quoted imports are `E-M0011`.
Canonical duplicates identify one module.

## 24. Standard import resolution

Angle imports resolve through `standard_modules::resolve`, a reusable registry.
DO016 registers `elib.memory` with canonical identity and French/English headers.
Unknown angle headers use the existing unresolved-include diagnostic and are
rejected by native builds.

## 25. Header implementation association

A header `name.eh` associates with sibling `name.e`. The implementation is loaded
automatically when present. A missing implementation produces `E-M0005` for each
declared function that requires one. Multiple implementation files and manifests
remain pending.

## 26. Dependency graph

Dependencies are collected into a sorted set, loaded recursively and ordered
dependency-first. Module order is normalized by module identity, independent of
source include order. Shared dependencies are loaded and analyzed once.

## 27. Duplicate import handling

Direct duplicates, equivalent paths (`./a.eh`), repeated imports and diamond
dependencies deduplicate by canonical path/module identity. No duplicate
functions, types, runtime state or standard initialization are emitted.

## 28. Cycle detection

Cycles are checked before recursive resolution using a visiting stack. Diagnostic
`E-M0010` includes a readable chain (`a -> b -> a`) and the importing source
location. Self-imports from an implementation to its own header are allowed.

## 29. Module resource protections

Project limits: 256 files, 64 MiB total source bytes, 16 MiB per file, import
depth 64. Existing token/parser/semantic/diagnostic/generated-C limits remain.
Canonical path dedup prevents duplicate-file amplification. These values are
conservative internal defaults pending owner confirmation as public limits.

## 30. Filesystem portability

Paths use `PathBuf`/components, are canonicalized for identity/containment, and
support spaces and Unicode. Tests cover `espace café/calcul.eh`. Case sensitivity
follows the host filesystem for physical lookup while source identifiers remain
case-sensitive. Symlinks are resolved before containment checks.

## 31. Declaration collection

Each module first declares header prototypes and implementation prototypes/
definitions before bodies are analyzed. All module-level signatures are collected
before function-body analysis. Imported public signatures are linked after local
declarations and before bodies.

## 32. Declaration-definition compatibility

Compatibility compares canonical return type, parameter count, parameter order
and parameter types (including pointers and arrays). Parameter names do not
define identity. French/English built-in spellings lower to the same canonical
types. Mismatch reports `E-M0003`.

## 33. Missing definitions

Any declared function requiring implementation and lacking a definition reports
`E-M0005` with module and declaration span. This is conservative for unused
declarations and check-only library headers; the precise unused/check-only policy
remains pending owner confirmation.

## 34. Duplicate definitions

A second definition in the same module reports `E-M0004` plus the established
duplicate-declaration diagnostic. Compatible repeated prototypes are allowed.
Private functions with the same name in different modules remain distinct.

## 35. Visibility behavior

Header prototypes form the module's public interface. Implementation-only
functions are private and are not linked into importers. Transitive imports are
not re-exported. Ambiguous same-name imports report `E-M0006`. No visibility
keywords or qualification operators were introduced.

## 36. Symbol conflicts

Local declarations are checked against imported names. Two dependencies exposing
the same identifier produce `E-M0006`; no source-order winner is chosen. Case
sensitivity is preserved. Prelude aliases are injected after local/imported names
so user declarations shadow the Prelude without ambiguity.

## 37. Canonical module identities

`local:` identities are project-relative, extension-free, normalized paths.
Standard identities are canonical ELib names. Identities do not depend on
absolute machine paths or temporary directories. Equivalent canonical files
deduplicate to one module.

## 38. Canonical symbol identities

One project-wide symbol table and type table are used. Function symbols are
globally unique, and imported declarations are aliases to the defining symbol.
Private same-name functions remain distinct. Native names use stable symbol
indices and deterministic module order; no C text is inspected to infer identity.

## 39. Type identity and ABI

Cross-module signatures share canonical `TypeId` values. Nominal structures use
globally unique `StructId`/`TypeId`; source-name lookup is module-scoped.
Allocation, reallocation, release and indexing use the same runtime type identity
across modules. The fixed 64-bit native ABI is unchanged.

## 40. Cross-module memory effects

Imported functions are not assumed pure. Pointer and pointer-containing
aggregate/array arguments trigger the same invalidation conservatism as local
functions. `E-T0062`/`E-T0063`/`E-T0064` remain effective across modules.
Allocation and release across module boundaries share one registry.

## 41. Entry-point management

The project may contain exactly one entry point across resolved modules.
Multiple definitions report `E-M0007`; no entry point is a backend `E-C0002`
build error. Library modules may omit an entry point. Existing no-argument
entry-point rules remain in force.

## 42. Cross-file diagnostics

Diagnostics carry an optional project source index and are rendered against the
original header/source. Declaration/definition conflicts identify the module and
declaration span. Parser/lexer diagnostics are rendered at load time with their
own source. Root diagnostic locale is used for semantic messages across modules.

## 43. Bilingual interoperability

Each file is parsed in its own `@lang` mode. Mixed tests cover French libraries
consumed by English applications and English libraries consumed by French
applications. User identifiers are not translated (`carre`, `square` remain
unchanged). Equivalent built-in types share canonical types.

## 44. Gate B results and CI evidence

Modular implementation commit `1b01828` passed formatting, clippy, all tests,
build, modular native execution and sanitizer cases. CI run
[`48930054032`](https://github.com/ansfidine/E-Language/actions/runs/48930054032)
passed Ubuntu, macOS and Windows. Gate B was verified before documentation and
final reference-program hardening.

## 45. Native compilation strategy

DO016 uses one semantic project and one generated C17 translation unit. All
modules share symbol/type identity and native runtime state. No physical separate
compilation, incremental build or `.eo` object format is claimed.

## 46. Native symbol mangling

Functions receive deterministic `ec_fn_<sanitized-name>_<symbol-index>` names.
Symbols are globally unique within the project and allocated in deterministic
module order. Runtime helpers retain the `ec_` namespace; structures/arrays use
unique ID-based names. Collisions are prevented by unique symbol/type indices,
not a short hash alone.

## 47. Shared runtime architecture

One memory runtime is emitted for the whole translation unit. Cross-module
allocation, indexing, reallocation, release, leak reporting and canonical type
validation therefore use one registry. Native tests allocate in one module,
resize/index in another, and release successfully.

## 48. CLI integration

Existing `ec check`, `ec build`, `ec run` and `ec translate` accept a root source.
The resolver discovers quoted dependencies automatically. Single-file behavior is
preserved. No new multi-input CLI syntax was introduced; that remains pending.

## 49. C17 translation output

`ec translate` emits one self-contained C17 file. `#line` directives switch to the
correct header/source per function. Translation tests assert mappings for both
`calculation.e` and `main.e`. Generated C does not require the E compiler at
runtime.

## 50. Artifact integrity

The existing transactional build/publication path is reused. Module loading and
semantic/codegen failures occur before publication. Native compiler failures do
not replace the previous executable. Existing rollback tests remain green.

## 51. ELib resolver integration

Specialized standard resolution moved behind `standard_modules::resolve`, with a
descriptor exposing canonical identity and French/English headers. `elib.memory`
is the first entry. Future libraries can register without another bespoke
resolver. The authoritative memory contract and exact imports are preserved.

## 52. Prelude and memory compatibility

The E-authored arithmetic Prelude remains automatic and header-free. Memory
operations keep their existing count/null/failure/release semantics, checked
indexing and registry behavior. The four deferred memory operations remain
deferred. One shared memory runtime is emitted.

## 53. French reference projects

- `examples/modular/fr/calcul/` — `calcul.eh`, `calcul.e`, `principal.e`; output
  `25`, `27`.
- `examples/modular/fr/stockage/` — cross-module allocation, reallocation,
  indexing and release; output `10`, `20`, `30`, `40`.

## 54. English and mixed-language reference projects

English calculation and storage projects produce the same outputs. Mixed projects
cover:
- English application importing French `calcul.eh`, calling `carre`;
- French application importing English `calculation.eh`, calling `square`.
`examples/modular/en/project/` adds a three-module graph, shared base dependency,
private helper, duplicate imports and cross-module arithmetic (`7`, `16`, `25`).

## 55. Traditional C17 reference projects

`examples/reference/c17/modular/calculation/` and `storage/` provide hand-written
multi-file C17 equivalents. They compile with
`-std=c17 -Wall -Wextra -Werror -pedantic` and produce the expected outputs.
They are pedagogical documentation, not compiler output.

## 56. Complete automated and native test breakdown

| Suite | Tests |
|---|---:|
| CLI integration | 38 |
| CLI unit | 3 |
| Memory-module contract | 2 |
| Memory-runtime fault harness | 1 |
| Linked-list fault harness | 1 |
| Native execution | 116 |
| Codegen unit | 42 |
| Diagnostics unit | 12 |
| Lexer unit | 80 |
| Lexer parity | 5 |
| Parser unit | 49 |
| Parser bilingual parity | 9 |
| Semantic unit | 145 |
| Type-table unit | 10 |
| **Total** | **513** |

## 57. Sanitizer and deterministic runtime results

ASan/UBSan pass. Modular sanitizer cases cover cross-module allocation,
reallocation, indexing, release and out-of-bounds indexing. The deterministic
memory harness covers moving/same-address/failure modes, forced preparation
rehash, combined occupancy, collisions, tombstones, layout mismatch, consistency
and a fixed-seed 4,000-operation reference model.

## 58. Final cross-platform CI evidence

| Gate | Commit | Run | Result |
|---|---|---|---|
| A | `2e24dee` | `48925398241` | success |
| B | `1b01828` | `48930054032` | success |
| Report head | `5c2d765` | [`48930355570`](https://github.com/ansfidine/E-Language/actions/runs/48930355570) | success |
| Final evidence head | `13dae62` | [`48930846432`](https://github.com/ansfidine/E-Language/actions/runs/48930846432) | success |

All platforms ran formatting, clippy, tests and build; Ubuntu/macOS ran
sanitizers. Windows MSVC sanitizer coverage remains a documented limitation.

## 59. Known limitations, pending decisions and deferred features

Known limitations:

- Public structures/constants/aliases in headers require approval.
- Missing-definition diagnostics are conservative for unused declarations and
  check-only headers.
- One implementation file per header; no manifests or separate `.eo` objects.
- Project-root containment and `.eh` → `.e` discovery are DO016 policies pending
  broader owner confirmation.
- Aggregate provenance remains summary-based and can be conservative.
- The memory registry cannot detect every stale/address-reuse case.

Pending owner decisions: multi-input CLI, project roots/search rules, symlink and
absolute-path policy, public visibility/re-export rules, header constants/types/
structures, diagnostic language selection, resource-limit values, generated-C
artifact format, `.eo` separate compilation and umbrella headers.

Deferred: dynamic arrays, remaining memory operations, unrestricted pointer
arithmetic/decay, general namespaces/overloads/aliases, package download/
resolution, remote imports, general FFI, OOP and eStudio.

## 60. Proposed Development Order 017

**DO017 — Dynamic Arrays and Extended Memory Library**

Proposed investigation:

- length/capacity-aware dynamic array representation;
- explicit create/free, append, resize and length/capacity queries;
- checked growth arithmetic and allocation-failure preservation;
- bounds checks and interaction with exact-base heap indexing;
- shallow-copy/aliasing responsibilities and pointer/struct elements;
- native C17 representation and canonical type identity;
- library implementation versus compiler intrinsic, integrated with modular ELib;
- proposed `MemorySize/Copy/Move/Fill` signatures, units, overlap and failure
  contracts (not approved).

Candidate but unapproved vocabulary remains `TableauDynamique`/`DynamicArray`,
`TableauCreer`/`ArrayCreate`, `TableauAjouter`/`ArrayAppend`,
`TableauTaille`/`ArrayLength`, `TableauCapacite`/`ArrayCapacity`,
`TableauRedimensionner`/`ArrayResize`, `TableauLiberer`/`ArrayFree`.

Recommended sequencing: stabilize the public module/visibility policy enough that
the array abstraction can be a normal ELib module rather than another permanently
hardcoded compiler library. Owner approval is required before implementation.
