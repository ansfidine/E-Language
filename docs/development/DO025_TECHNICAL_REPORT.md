# E Language — DO025 Technical Report
**Development Order:** 025 — runtime consolidation, separate compilation and
native object architecture  
**Branch:** `feature/do025-separate-compilation`  
**Baseline:** `dfe74dd8005665976ff4c72b28bb858f6f0b70e2`  
**Implementation head:** `a42be56`  
**Gate H head:** `a42be56`  
**Date:** 2026-12-18  
**Status:** Prepared for independent review. No merge, tag, release, force-push,
branch deletion or DO026 action occurred.

---

## 1. Report identity

This is the DO025 Gate I technical report for E Language / EC. It records the
eight DO024 audit dispositions, Stage B runtime review, the approved Stage C
separate-compilation contract, the internal module-object backend, verification,
benchmarks, compatibility and remaining limits.

## 2. Exact baseline SHA

`dfe74dd8005665976ff4c72b28bb858f6f0b70e2`, the verified DO024 remote HEAD
with CI `49586531655` green on Ubuntu, macOS and Windows. The DO025 branch was
created directly from this commit.

## 3. Final implementation SHA

Stage A/B correction head: `de85b92` (CI `50152391259`). Approved architecture:
`23a0a1a`. Internal separate backend: `a5e4375`, with artifact cleanup
`a42be56` (CI `50155621850`). The report commit and its own CI are recorded in
the delivery note.

## 4. Final remote branch identity

`feature/do025-separate-compilation`, tracking `origin`, created from the exact
baseline. No merge, tag, release, force-push, branch deletion or DO026 work
occurred.

## 5. Owner-approved decisions

The owner approved all 23 items of
`SEPARATE_COMPILATION_CONTRACT_DO025.md` on 2026-12-18 (ADR-133): internal
`EC_SEPARATE_COMPILATION=1` backend, single-unit default, no public CLI/object/
library format, module/symbol identity, existing visibility, internal headers,
one shared runtime object, whole-graph capability selection, native objects,
manifest/invalidation/cache rules, project-local cache security, research-only
static libraries, deferred capabilities and the A4 symbol namespace restriction.

## 6. Baseline reconciliation

| Figure | DO024 | DO025 |
|---|---:|---:|
| Workspace tests | 678 | **688** |
| Native execution tests | 134 | **134** |
| Documentation entries | 63 | **63** |
| Traditional C17 programs | 33 | **34** |
| ELib modules | 6 | **6** |
| ELib operations | 52 | **52** |
| File status constants | 12 | **12** |
| Math status constants | 5 | **5** |

## 7. Scope and non-goals

In scope: eight DO024 findings, runtime identity review, approved internal
separate compilation, native objects, shared runtime, module/symbol identity,
manifest foundation, canonical examples, verification and benchmarks. Out of
scope: public `.eo`/`.elib`, packages, public `--separate`, cache reuse beyond
safe foundations, native pointers/strings/callbacks/variadics/aggregates,
C++, dynamic loading, general FFI, automatic memory management and OOP.

## 8. Requirement traceability

| Requirement | Evidence |
|---|---|
| Eight findings | Sections 9–20; `DO025_AUDIT_DISPOSITIONS.md` |
| Runtime consolidation | Sections 21, 48 |
| Separate architecture | Sections 22–31 |
| Native objects/linking | Sections 32–33 |
| Compatibility | Sections 34–35 |
| Manifest/incremental | Sections 36–41 |
| Examples | Sections 44–47 |
| Verification | Sections 49–54, 67–68 |
| Benchmarks | Sections 55–61 |
| Report | This document |

## 9. Eight DO024 audit dispositions

| Finding | Disposition |
|---|---|
| A1 multi-directory library search | Corrected; deterministic resolution |
| A2 input overwrite | Corrected; all discoverable inputs protected |
| A3 header path handling | Corrected; platform-aware, non-lossy |
| A4 symbol namespace | Corrected; keywords/reserved/`ec_`/`main` rejected |
| A5 math fixtures | Corrected; executable fixture harness |
| A6 reference generator | Corrected; exact binary32 input decode |
| A7 native test skipping | Corrected; mandatory policy applied |
| A8 benchmark completeness | Corrected; split workloads and registry research |

## 10. Reproduction evidence

A1 reproduced with libraries in later directories failing `LNK1181`. A2
reproduced with `--c-source native.c -o native.c`. A3 reproduced with a Unix
backslash filename and C-string-escaped includes. A4 reproduced with
keyword/reserved aliases. A5 reproduced by a structurally valid but numerically
wrong fixture passing the old validator. A6 reproduced with subnormal log input
using the intended decimal rather than the exact binary32 value. A7 reproduced
with silent skips. A8 reproduced with combined registry timing that hid lookup.

## 11. Windows library search correction

All explicit directories are searched. MSVC resolves a unique `.lib` to an
explicit path; no candidate in explicit directories is a controlled error;
duplicates across directories are rejected as ambiguous. Unix checks
`lib<name>.so`/`.dylib`/`.a` across directories and rejects duplicate locations.
Names, option names and default toolchain search behavior are unchanged.
`multiple_native_libraries_resolve_across_directories` covers two libraries,
forward/reverse order, spaces, Unicode, duplicates and missing libraries.

## 12. Dependency overwrite protection

Before writing, the driver protects entry/imported E sources, E headers,
explicit native sources, native headers and resolvable native libraries.
Canonical paths, Unix device/inode identity and Windows canonical identity are
used. Both executable and generated-C destinations are checked. Regression tests
compare input bytes before/after rejected builds.

## 13. Native header path handling

Windows converts separators and strips the extended prefix; Unix preserves
backslashes. Quotes, newlines, NUL/control characters and non-UTF-8 paths are
rejected. `#include "..."` uses raw header-name syntax, not string escapes.
`translate --to c` with native headers is documented as machine-specific because
includes are absolute; no relocation claim is made.

## 14. Native symbol validation

C17 keywords, implementation-reserved leading underscores, `main` and the
generated `ec_` namespace are rejected with `E-T0108`. Valid mixed-case/digit
native names remain accepted. Macro collisions require preprocessing and are
documented as undetectable.

## 15. Mathematical fixture execution

Every non-runtime fixture row executes through generated E code. A scalar native
helper reads result bits; the harness checks exact integers/bits, approved ULP
policies, status, secondary operands and output preservation. Runtime-classified
near-pole tangent remains explicitly non-fixture.

## 16. Reference generator corrections

Intended inputs are quantized to binary32, decoded to their exact value,
computed at precision 80, rounded directly to binary32 half-even, and recorded
with comparison/preservation/provenance. Signed zero is explicit. The unsupported
MPFR-equivalence claim was removed; no MPFR installation is asserted.

## 17. Native execution enforcement

Native interop, native reference, mathematical runtime and executable math
fixtures use `require_native`. With `EC_REQUIRE_NATIVE_TESTS=1`, missing native
execution fails. Tests mirror EC's MSVC banner probe so fixtures select the same
compiler as the compiler.

## 18. Benchmark reconciliation

Raw C, validated C/E runtime, ordinary E calls and external native calls are
separate rows. Registry work is split into registration, lookup, validation,
clear and removal. No combined "language overhead" claim is made.

## 19. Registry scalability research

At 10,000 active entries, release total is 494.8 ms; lookup dominates. The
prototype shows hash indexing far ahead of linear and naive generation-slot
scans. Production replacement is not authorized.

## 20. Stage A verification

683/684 tests during correction, sanitizers pass, exact-commit CI `de85b92` /
`50152391259` green on all three platforms. All eight findings are recorded with
commit/CI in `DO025_AUDIT_DISPOSITIONS.md`.

## 21. Stage B runtime consolidation

`DO025_RUNTIME_IDENTITY.md` inventories allocation, string, collection, file,
input, diagnostics and debug state. The single-unit backend emits one runtime
instance; existing cross-module tests confirm one authoritative state. No check
was weakened.

## 22. Stage C architecture approval

The mandatory checkpoint was reached after Stage A/B CI. The owner approved all
23 items; ADR-133 records the decision. No Stage D code existed before approval.

## 23. Separate compilation contract

The contract defines the model, backend migration, module/symbol identity,
visibility, ABI, generated interfaces, shared runtime, capability selection,
objects, manifests, invalidation, cache security, static-library research,
compatibility, tests and approval record.

## 24. Module graph architecture

Whole-project loading and semantic analysis are retained. The graph consists of
E headers/implementations, imports, generated interfaces, runtime capabilities,
objects and link inputs. Deterministic object ordering follows sorted module
identity. Existing cycle diagnostics are unchanged; unsupported cycles remain
controlled errors.

## 25. Module identity

Module identity is the canonical project-relative path with `/` separators,
excluding machine paths, traversal order and build locations. Header/
implementation pairs share a logical identity. Case-only collisions and
duplicate identities are rejected. French/English files remain distinct source
identities but share canonical semantic exports.

## 26. Symbol identity

Generated symbols use `ec_m_<sha256(identity)[..12]>_<canonical>_<kind>`.
Declaration order and symbol-table indices are excluded. Runtime/prelude
namespaces remain separate. The module hash is over identity, not file content.
Module artifact names use the same 12-hex digest.

## 27. Visibility policy

Existing `.eh` public/private semantics are unchanged. No new visibility keyword
was introduced. Private definitions remain in their owning module unit. The
generated interface contains public declarations plus internal representation
requirements only.

## 28. Cross-module ABI

Internal headers use fixed scalar typedefs, existing structure layouts with
`_Static_assert` representation checks, ordinary C pointers to internal types,
and the platform-default calling convention. Resource descriptors remain
internal, not a public C ABI. Compiler/runtime ABI versions participate in
invalidation.

## 29. Generated interface architecture

Generated `ec_program.h` contains standard/native includes, runtime type
declarations, runtime prototypes, structure declarations, native external
declarations and E function prototypes. Runtime function prototypes are extracted
from the generated runtime; macro-generated helpers get explicit prototypes.
Generated headers are internal build artifacts.

## 30. Runtime linkage architecture

One `ec_runtime.c` is generated from the selected capability set, compiled once
and linked once. It contains runtime definitions, macro-generated helpers and
prelude definitions. Module units contain no mutable runtime definitions.
`EC_RUNTIME_FN` is overridden to external linkage in the runtime unit.

## 31. Runtime capability selection

Capabilities are computed from the whole HIR module graph. Memory/string/input/
math-core/math-decimal/collection/file blocks are emitted only when required.
Decimal math remains the only reason to link `m`. Unused/constants-only math
still emits no runtime.

## 32. Native object generation

Each module and the runtime compile to platform-native objects (ELF, Mach-O,
COFF) with strict C17 flags. Object names use module hashes, not indices.
`compile_object` uses structured argument arrays and no shell.

## 33. Native linker integration

The linker receives objects in deterministic order: runtime first, then modules
in sorted identity order; native sources/libraries follow. MSVC uses explicit
`.lib` resolution and `/LIBPATH`; Unix uses `-L`/`-l`. `-lm` is added only for
decimal math.

## 34. Existing backend compatibility

The single-unit backend remains the default for `check`, `translate`, `build`
and `run`. `translate --to c` still emits one unit. `--keep-c` is rejected only
in the internal separate mode. Differential tests compare stdout and exit status.

## 35. Native interoperability preservation

DO024 scalar `extern "C"`/`externe "C"` declarations, aliases, headers, scalar
ABI, native sources/libraries and evaluation/side-effect rules are unchanged.
Separate mode links the same native fixture and prints `42`.

## 36. Build manifest schema

`ec-manifest-v1` is line-oriented and records format, compiler version, runtime
ABI, target, toolchain, profile, source aggregate hash, native source hashes,
module/object rows, objects, math libraries and native library names. The
manifest is written and parsed/validated before linking. Unknown format and
unknown/missing object rows fail the build.

## 37. Incremental compilation implementation

The manifest/fingerprint foundation is implemented. Cache reuse is deliberately
deferred: no object is reused from a prior build, so unchanged and
implementation-only rebuilds currently behave as clean builds. This is
conservative and cannot bypass semantic validation.

## 38. Cache invalidation

The approved rules cover source/interface/dependency content, compiler, runtime
ABI, target, profile, native compiler/flags and capabilities. Because reuse is
deferred, no invalidation path can incorrectly accept a stale object. The
schema is ready for a separately verified cache implementation.

## 39. Cache integrity

No cache is read in DO025. The contract nevertheless specifies content hashes,
atomic sibling writes, version/schema checks and object identity validation for
future work.

## 40. Cache failure behavior

No cached artifact is executed. Manifest corruption or object-list mismatch
fails the current build. Corrupted-cache tests remain future work tied to cache
implementation.

## 41. Concurrent builds

Concurrent separate builds use unique staging directories and independent
output publication. No shared cache or global state is written. A future cache
must add the approved project-local lock; no lock is needed for current clean
builds.

## 42. Transactional publication

Separate builds use the existing staging directory and publish the executable
only after every object compiles, the manifest validates and linking succeeds.
A failed compile/link leaves an existing executable untouched.

## 43. Source diagnostics

Module units retain `#line` source mapping to originating E files. Native
compiler failures name the failing generated unit. Manifest/link failures are
controlled CLI errors. No E semantic check was moved into native compilation.

## 44. French examples

`examples/separate/fr/calcul.eh`, `calcul.e` and `principal.e` use
`#inclure`, `fonction`, `entier`, `additionner`, `afficher` and `returner`.
Expected output: `42`.

## 45. English examples

`examples/separate/en/calculation.eh`, `calculation.e` and `main.e` use
`#include`, `function`, `integer`, `add`, `display` and `return`. Expected
output: `42`.

## 46. Mixed-language examples

`examples/separate/mixed_en_fr` (English entry, French module) and
`mixed_fr_en` (French entry, English module) both execute and print `42`.
Existing mixed modular examples for strings, collections, files, math, points
and native calls also execute through the separate backend.

## 47. Traditional C17 references

`examples/reference/c17/separate/calculation.h`, `calculation.c` and `main.c`
compile as two native units and print `42`. The C17 suite now covers 34
reference programs/cases.

## 48. Shared runtime tests

Separate-mode runs cover dynamic strings, collections, file resources,
mathematics, structures and native calls. Cross-module allocation/string/file
state is served by the single runtime object. Existing single-unit runtime
identity tests remain green.

## 49. ABI tests

Structure/pointer/scalar representations continue to be checked by generated
`_Static_assert` declarations in the internal header. DO024 native scalar ABI
tests remain unchanged. No resource descriptor was made public.

## 50. Symbol collision tests

A4 semantic tests cover keyword/reserved/runtime/entry aliases. Module symbol
names include a 12-hex module hash; generated header/object collision is rejected
if two module identities produce the same artifact name. Private same-name
functions in different modules are separated by module hash.

## 51. Evaluation-order tests

DO024 left-to-right exactly-once and impure external-call tests remain green in
single-unit mode. The separate native-call example confirms the call path across
a module boundary.

## 52. Mathematical reference results

All non-runtime fixtures execute and pass. Exact integer, exact bits, ULP1/4/8
policies, signed zero, domain/pole/overflow/invalid statuses, subnormal log/exp
and preservation are checked. Mutation tests prove incorrect expectations fail.

## 53. Fault injection results

Existing collection/file/string/input/memory fault tests remain green. New
publication collision tests prove protected inputs are unchanged. Separate
build failures do not publish partial executables. Cache fault injection is
deferred with cache reuse.

## 54. Sanitizer results

`scripts/sanitizers.sh` passes with ASan/UBSan on macOS/Linux. It covers the
existing single-unit runtime, native scalar interop and overflow fixtures.
Separate multi-unit programs execute under the same runtime but are not yet added
to the sanitizer harness; this remains a known gap.

## 55. Clean build benchmarks

Debug clean builds, macOS arm64, warm start: 1 module 0.385 s single vs 0.422 s
separate; 10 modules 0.276 vs 0.917; 50 modules 0.301 vs 3.221; 100 modules
0.369 vs 6.044. Separate mode pays one compiler process per unit.

## 56. Incremental build benchmarks

Cache reuse is not implemented. Unchanged/private-change/interface-change
rebuilds currently equal clean builds. No performance claim is made; foundation
correctness takes precedence.

## 57. Compilation scalability

The backend built 1/10/50/100-module projects successfully. Times scale roughly
with module count due to per-module native compiler startup. Module count is not
a language limit.

## 58. Runtime performance comparisons

DO024 call/math/file/string/collection measurements remain the runtime baseline.
Separate mode introduces an ordinary cross-object call at module boundaries; no
new runtime dispatch or registry copy is emitted. Cross-module microbenchmarking
remains Gate H follow-up if required.

## 59. Artifact sizes

Generated single-unit C ranges 25.7–35.7 KiB. Separate mode emits a shared
header, runtime unit and one C unit per module; object/executable sizes were not
retained because staging is transactional and internal. No public artifact-size
contract is claimed.

## 60. Benchmark methodology

Warm local page cache, one debug build per size, process startup for the compiler
included, macOS arm64. Single/separate use the same source graph and output
checks. Benchmarks are local indicators, not cross-platform guarantees.

## 61. Benchmark limitations

Separate clean builds are not optimized. Incremental/cache, LTO, cold cache,
50/100-module release builds, cross-platform throughput and long-running native
interaction are not benchmarked. No E-vs-C speed claim is made.

## 62. Object format research

Native object + metadata sidecar, E container, native object + manifest and a
deferred format were compared. DO025 keeps native objects internal and defers
`.eo`. Integrity must bind compiler/runtime ABI, target, interfaces,
dependencies and object identity.

## 63. Library format research

`.elib` is not the existing ELib library, a native archive or a package. DO025
keeps static-library generation research-only and freezes no `.elib`.

## 64. Compatibility consequences

Language syntax/semantics, bilingual parity, existing commands and single-unit
behavior are preserved. A4 rejects unsafe native symbols with `E-T0108`.
Separate mode is opt-in and internal; generated headers/objects/manifests are not
public contracts.

## 65. Test-count reconciliation

688 tests pass: 678 baseline plus meaningful additions for separate-backend
differential/mixed/native execution, executable math fixtures and mutation
checks, protected publication, multi-library resolution, header-path policy and
a driver path-policy unit test. Native execution remains 134.

## 66. Documentation reconciliation

Updated: audit dispositions, integration plan, runtime identity, benchmarks,
Gate H, contract, architecture research, ADR-133, README, changelog, status,
roadmap and the new report. Language specification/grammar are unchanged because
no public syntax or CLI was added.

## 67. Local quality evidence

| Command | Result |
|---|---|
| fmt | PASS |
| clippy `-D warnings` | PASS |
| workspace tests | PASS, 688 |
| workspace build | PASS |
| sanitizers | PASS (ASan/UBSan) |

## 68. Exact-commit CI evidence

Stage A/B `de85b92` / `50152391259` green. Separate backend `a42be56` /
`50155621850` green on Ubuntu, macOS and Windows. Failed attempts and corrective
commits are recorded in section 69. The report commit CI is recorded separately.

## 69. Failed attempts and corrections

Windows native fixtures initially built MinGW `.a` archives while EC linked with
MSVC `cl`; tests now detect the same toolchain as EC. `cl /Bv` exits nonzero after
printing its banner; tests now use the banner signal. Header-path tests avoided
creating Windows-invalid quoted filenames. An earlier separate header extraction
included runtime macro bodies; per-block splitting and macro-aware prototypes
fixed it. CI failures were corrected, not bypassed.

## 70. Known limitations

Cache reuse, sanitizer coverage for multi-unit separate builds, cross-module
runtime microbenchmarks and artifact-size evidence remain incomplete. Generated
headers are internal. Native header macro collisions are not analyzed. The
separate backend is slower on clean builds.

## 71. Deferred capabilities

Public `.eo`/`.elib`, packages, public `--separate`, cache reuse, global/remote
caches, static-library generation, native pointers/strings/callbacks/variadics/
aggregates, C++, dynamic loading, general FFI, automatic memory management, OOP
and DO026.

## 72. Final acceptance checklist

- [x] Eight DO024 findings resolved/dispositioned.
- [x] Stage B runtime identity reviewed.
- [x] Stage C approval recorded (all 23 items, ADR-133).
- [x] Module-specific units, native objects and shared runtime implemented.
- [x] Single-unit default and differential compatibility verified.
- [x] Manifest foundation written and validated; cache reuse deferred.
- [x] English/French/mixed/C17/native examples execute.
- [x] 688 tests, fmt, clippy, build and sanitizers pass locally.
- [x] Tri-platform CI green at `a42be56`.
- [ ] Independent review and explicit merge/tag/release authorization.

## 73. Independent review request

Review baseline ancestry; the eight dispositions; A1 library resolution; A2
byte-preservation; A3 path policy; A4 diagnostics; A5/A6 fixtures; A7 policy;
A8 measurements; Stage C approval; module/symbol identity; shared runtime
linkage; generated interfaces; manifest validation; single-unit compatibility;
separate examples; CI evidence; and the explicitly deferred cache/public-format
work. No merge, tag, release, force-push, branch deletion or DO026 is authorized
by this report.
