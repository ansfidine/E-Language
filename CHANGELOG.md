# Changelog

All notable changes to the E Language project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and the project follows [Semantic Versioning](https://semver.org/) for releases.
Milestone numbers refer to the Master Development Specification v1.0.

## [Unreleased]
### Fixed — DO025.2 safety and architecture closure

- OS-backed destination locks with persistent inert sidecars; no PID/age stealing or unlink racing.
- Canonical ABI fingerprints (ordered parameter types, layouts/offsets), exact module source identities, strict content/object/native manifest validation.
- Test trace/fault hooks gated behind non-default `test-support`; ordinary binaries proven isolated.
- Native C sources compiled to hash-named staging objects before link; PDB/object containment.
- Approved per-module `ec_types.h`/`ec_runtime.h`/`ec_module_<hash>.h/.c`/`ec_entry.c` layout, entry-first ordered linking; legacy single-unit naming restored.
- Expanded selected-backend differential, negative, math, fault, concurrency and separate ASan/UBSan evidence; 699 ordinary/707 controlled tests.

### Fixed — DO025.1 separate-compilation corrections

- `ec run` now selects the real separate backend; traces prove object compilation/linking in debug and release.
- Explicit runtime type/implementation boundaries preserve one private registry instance and balanced conditionals.
- Stable `ec_m_<module-hash>_<name>_<f|p>` symbols, public-only shared interfaces and private module prototypes.
- Content-hash `ec-manifest-v1`, object digests, exact module/object/link validation.
- Native include dirs/strict flags/MSVC PDB isolation; destination-scoped publication locks.
- Real separate multi-unit ASan/UBSan, fault, concurrency and differential tests; 701 tests.

### Added — DO025 separate compilation (internal)

- Approved scalar separate-compilation backend selected only by
  `EC_SEPARATE_COMPILATION=1`; the single-unit backend remains the default.
- Module-specific C17 units, one shared runtime object, deterministic hashed
  module symbols, native object compilation/linking and `ec-manifest-v1`
  validation.
- Canonical English/French/mixed/C17 separate examples.
- Stage A corrections for native library resolution, protected publication,
  header paths, symbol namespaces, executable math fixtures, reference
  generation, mandatory native tests and registry evidence.

### DO024 — Native C interoperability (verified baseline)

### Fixed

- Writable-output parameters cannot be reassigned or have their address taken
  after output classification (`E-T0105`), closing the DO023 provenance bypass.
- Nested parenthesized output forwarding now uses recursive normalization.
- Mathematical runtime emission is selective: unused/constants-only imports emit
  no math runtime; integer-only operations emit no decimal helpers or `m`.
- Beginner file-reading delivery uses offset-based buffering and 64 KiB requests;
  controlled read throughput improved from 167.1 to 680.9 MiB/s.
- E math-contract examples now use `math.eh`; C17 examples retain `math.h`.
- DO023 final evidence is reconciled in a separate correction record.

### Added

- High-precision Decimal-based reference generator and binary32 fixture file.
- DO024 audit, runtime consolidation, benchmark and native-interoperability
  architecture records; ADR-122–132.
- Gate C proposal for scalar `extern "C"` declarations, ABI mapping, native
  headers, symbol aliases, CLI linking and ownership boundaries.

### Added (Gate D–G)

- Scalar `extern "C"` / `externe "C"` declaration blocks with fixed-width
  `int32_t`/`int64_t`/`float`/`bool`/`void` ABI and optional native symbol
  aliases.
- Trusted native-header verification, native C source and static-library
  linking, `--native-include`/`--native-library`/`--native-library-path`, and
  controlled missing-dependency/header-conflict diagnostics.
- Bilingual, mixed/reverse and C17 native-interoperability references.

### Verified

- 678 tests pass locally; formatting, clippy, build and sanitizers pass.
- Native C interoperability is implemented under the approved Gate C contract.
- Gate H records exact-commit CI `49584584637` at `719b442`, green on Ubuntu,
  macOS and Windows, plus native compiler/linking evidence, negative tests and
  native-call/runtime benchmarks.
- Gate I technical report prepared for independent review.

## [Unreleased] — Development Order 023 (runtime safety and mathematics)

### Fixed

- Writable output pointers now require direct addresses or approved forwarded
  output parameters; indirect pointer variables, heap pointers, member/index
  addresses and unknown provenance are rejected (`E-T0097`).
- File reads retain complete undelivered bytes and incomplete UTF-8 scalars in a
  per-resource 64 KiB buffer across native and destination-allocation failures;
  retries are lossless and non-duplicating.
- Beginner path reading validates its destination before opening, enforces the
  64 MiB limit before substantial staging growth, accepts exactly 64 MiB and
  rejects one byte or a multibyte scalar beyond it.
- Windows redirected standard input uses native byte handles instead of CRT
  `_read`, preserving `0x1A`, NUL, CRLF and UTF-8 bytes.
- Signed file-read request conversion is checked before native `size_t` use.

### Added

- Runtime stabilization, writable-pointer provenance and read-recovery
  architecture records; ADR-109 through ADR-114.
- Repeated allocation-failure, native-failure, exact-limit and byte-input
  regression tests.
- `elib.math` with `maths.eh`/`math.eh`, fourteen bilingual beginner
  operations, `MathPi`/`MathE`, five restricted statuses and seven advanced
  recoverable operations.
- Restricted same-type numeric dispatch for `MathAbs`/`MathMin`/`MathMax`,
  decimal-only transcendental operations, per-operation numerical tolerances
  and C17 math-library linkage.
- French/English/mixed/reverse examples and traditional C17 mathematical
  references.

### Verified

- 663 tests pass locally; formatting, clippy, build and sanitizers pass.
- Gate H records exact-commit CI, numerical references, mathematical
  microbenchmarks and runtime-stabilization I/O measurements.
- Gate I adds the 120-section technical report and external Desktop copy.

## [Unreleased] — Development Order 022 (file reading and input)

### Added

- Approved `FileRead(Pointer<File>, Pointer<DynamicString>, long,
  Pointer<long>) -> FileStatus`, `FileEnd(Pointer<File>,
  Pointer<boolean>) -> FileStatus` and beginner `read`/`lire`.
- Per-resource UTF-8 pending bytes, EOF distinction, delivered/completed byte
  semantics, invalid-encoding and too-small-request statuses.
- Beginner transactional complete-file replacement with 64 MiB limit and
  destination preservation on failure.
- Approved beginner `saisir`/`input` line input with owned-text replacement,
  LF/CRLF/CR and NUL policy, UTF-8 validation, 1 MiB limit, persistent buffering
  and Windows interactive/redirected handling.
- Approved non-owning `DynamicString` sources for `write`/`ecrire` and
  `FileWrite`/`FichierEcrire`, with exact logical-byte output, a restricted
  `text_source` metadata contract, mutation-safe evaluation ordering and
  source-preserving recoverable failures.
- Executable documentation input fixtures and French/English/mixed/reverse/C17
  file-reading references.

### Fixed

- Unsafe string allocation pointer-to-pointer casts replaced with real `void *`
  outputs; strict-aliasing harness builds added.
- String registry now stores authoritative logical length and validates owner
  for read-only operations.
- Windows temporary existence-handle closure checked and accounted.
- Complete UTF-8 validity matrix and native capacity-size checks added.
- Registry scalability measured at 1–10,000 active strings.
- DO021 unresolved-close and pointer-provenance limitations documented.

### Verified

- 652 tests pass, including 5 file-reading, 4 standard-input and 3
  dynamic-text-writing integration tests, 10 documentation tests and 26 C17
  reference programs; formatting, clippy, build and sanitizers pass locally.
- Integrated verification, benchmarks and the final technical report remain.

## [Unreleased] — Development Order 021 (dynamic strings and ownership foundations)

### Added

- `elib.string` with `TexteDynamique`/`DynamicString`, French `texte.eh` and
  English `string.eh`.
- Allocation-free `StringCreate`, exact-byte `StringAppend`, byte
  `StringLength`/`StringCapacity`, checked `StringReserve`, capacity-retaining
  `StringClear`, explicit `StringFree`, length-aware `StringCompare` and direct
  owned-text display.
- UTF-8 validation, embedded-NUL preservation, checked geometric growth,
  recoverable allocation failures, stale-identity validation and debug leak
  reporting through the shared memory runtime.
- Compiler ownership restrictions for dynamic strings, non-owning
  `Pointer<DynamicString>` mutation, identifier-only queries and display.
- French, English, mixed/reverse and traditional C17 dynamic-string references,
  sanitizer coverage and executable documentation.
- Beginner/advanced library architecture, borrowed-view research and future
  input/file-reading integration proposals.

### Fixed

- DO020 public file API ratified by the owner; historical approval bypass
  recorded rather than rewritten.
- Corrupted/stale file resource invariants are controlled fatal diagnostics;
  reset descriptors use one authoritative validator.
- Parenthesized member/index output addresses no longer bypass restrictions.
- Native write progress is checked against chunk/remaining bounds.
- Close failure distinguishes resolved closure from unresolved ownership.
- Windows existence follows the resolved target with directory support.
- DO019/DO020 benchmark baselines reconstructed without worktrees.

### Verified

- 636 tests pass, including 134 native, 5 dynamic-string integration, 1 string
  runtime fault, 10 documentation tests and 24 C17 reference programs; formatting,
  clippy, build and sanitizers pass locally.
- Exact-commit gate CI and report CI `49101828212` are green; final evidence is
  recorded in the DO021 technical report and delivery message.

## [Unreleased] — Development Order 020 (native file resources and ownership foundations)

### Added

- Opaque `Fichier`/`File` resources with explicit `FileInit`, `FileOpen`,
  `FileClose`, generation-based registry identities and debug leak reporting.
- Restricted bilingual modes (`ModeLecture`/`ReadMode`,
  `ModeEcriture`/`WriteMode`, `ModeAjout`/`AppendMode`) and typed statuses for
  invalid path, not found, access denied, resource exhaustion, I/O failure,
  close failure, unsupported operation, invalid kind and size overflow.
- `FileWrite` with checked partial-progress reporting, `FileExists`, checked
  64-bit `FileSize`, and read/write/append mode behavior.
- Compiler ownership/lifetime restrictions: non-copyable resources, non-owning
  `Pointer<File>` access, rejected by-value resources, resource aggregates,
  nested resource pointers and resource-pointer returns.
- Shared POSIX/Win32 resource runtime, native error mapping, registry expansion,
  generation retirement, deterministic fault hooks and sanitizer coverage.
- French, English, mixed/reverse modular and traditional C17 advanced file
  references with executable artifact contracts.
- Hybrid string ownership architecture, borrowed-view research and deferred
  file-reading/standard-input contracts.

### Fixed

- DO019 injected open failures now occur before native open, preserving existing
  bytes and preventing unintended target creation.
- Documentation markers are validated bidirectionally with canonical manifest
  containment, symlink/drive/UNC/traversal rejection and filesystem artifacts.
- Metadata runtime capabilities, categories, implementation, status and required
  operations are validated against compiler-supported contracts.
- DO019 report reconciliation distinguishes the original 608-test/14-example
  head from the actual 610-test/16-example baseline and its intermediate CI
  failures.

### Verified

- 627 tests pass, including 134 native execution tests, 8 advanced file-resource
  tests, 10 documentation tests and 16 C17 reference programs; formatting,
  clippy, workspace build and ASan/UBSan pass locally.
- Exact-commit gate CI and report CI `49086596393` are green; final evidence is
  recorded in the DO020 technical report and external delivery message.

## [Unreleased] — Development Order 019 (file operations and audit hardening)

### Added

- Canonical `elib.file` module with `fichier.eh`/`file.eh`, schema-v2 metadata,
  generated contract constants and standard-module resolution.
- Bilingual `ecrire(path, content)` / `write(path, content) -> boolean` path
  writing with explicit file-module import, create-or-truncate semantics,
  length-aware UTF-8 input, partial-write progress, checked close, empty-content
  support and recoverable false failures.
- One shared POSIX/Win32 native file runtime selected only by `elib.file`
  imports, including UTF-8 validation, embedded-NUL rejection and Windows
  wide-character path conversion.
- Deterministic internal fault hooks and tests for path allocation, open,
  partial progress, zero progress, write failure and close failure.
- French, English, mixed-language, reverse-language and traditional C17 file
  writing references, plus executable documentation manifest entries.
- File resource, mode, error-contract, standard-input and string-ownership
  proposals with a focused owner decision package.

### Fixed

- DO018 audit findings: duplicate metadata fields, documentation drift,
  required/typed metadata, collection-effect coverage, heap-initialization
  research claims and non-causal performance claims.
- Metadata schema v2 now requires explicit arguments/return contracts and
  rejects duplicate singleton/export fields and semantic contract mismatches.
- Documentation examples are manifest-owned, marked and strictly validated in
  source, profile and C17 form without duplicated complete programs.

### Deferred

- `File`/`Fichier`, `FileOpen`, `FileClose`, `FileWrite`, `FileExists`,
  `FileSize`, `FileRead`, `FileEnd`, file modes, path reading, standard input and
  dynamic strings remain unimplemented and are not frozen as signatures.

### Verified

- 608 tests pass, including 134 native execution tests and 14 documented
  examples; formatting, clippy, workspace build and ASan/UBSan pass locally.
- Gate A CI `49063389507`, Gate B CI `49065184856`, Gate C CI `49065327393`
  and Gate D CI `49066359668` are tri-platform green; report CI `49066599609`
  and final evidence CI `49066787262` are also tri-platform green; the
  current branch head, including post-report documentation corrections, is
  verified in CI before review.

## [Unreleased] — Development Order 018 (ELib stabilization and reliability foundation)

### Added

- Unified validated ELib metadata for `elib.memory` and `elib.collection`, with
  generated bilingual names, canonical exports, arity/return contracts,
  implementation classifications and runtime capabilities.
- Executable documentation manifest and test runner covering French, English,
  mixed, reverse and C17 collection/memory references.
- Native C interoperability and `elib.file` architecture proposals.
- Bounded heap-initialization investigation with static/bitmap/range/hybrid/
  debug-only analysis and an isolated benchmark prototype.

### Fixed

- Collection append/resize now recover from registry metadata, user allocation,
  native reallocation and range failures without changing descriptor state.
- Public allocation wrappers retain their established fatal registry behavior.
- Dynamic-array logical-range invalidation now propagates through recursive and
  cross-module effects (`E-T0075`).
- Documentation dynamic-array example narrowing was corrected and is executed
  in both modes.
- Windows metadata-fixture line-ending and C17 CRLF comparisons are normalized.

### Verified

- 589 tests pass, including 134 native execution tests; formatting, clippy,
  workspace build, sanitizers and all reference projects pass locally.
- Gates A–F tri-platform CI green.

## [Unreleased] — Development Order 017 (modular stabilization, dynamic arrays and extended memory)

### Added

- Public nominal structures in project headers with canonical cross-module type
  identity, private implementation structures and header dependency isolation.
- `elib.collection` with bilingual `TableauDynamique`/`DynamicArray` and the
  approved create/append/length/capacity/resize/free operations.
- Checked geometric growth, logical-length bounds, failure-atomic descriptor
  updates, explicit descriptor-pointer mutation and descriptor-copy rejection.
- `elib.memory` `MemorySize`, `MemoryCopy`, `MemoryMove` and `MemoryFill` with
  typed registered bases, checked ranges, overlap rules and typed fill.
- French, English and mixed-language public-structure and dynamic-array
  reference projects with traditional C17 equivalents.
- Deterministic collection and extended-memory runtime harnesses and ASan/UBSan
  coverage.

### Fixed

- Canonical containment now validates automatic root headers and sibling
  implementations, including symbolic-link targets.
- Module cycles use explicit visiting/completed states; topological sorting
  independently rejects cyclic graphs.
- Module diagnostics `E-M0010`–`E-M0025` are bilingual and follow the root
  language.
- Import depth counts one edge per dependency and validates cached subgraphs.
- Header and implementation dependency graphs are tracked separately.
- Project-wide token, declaration, edge, diagnostic, semantic and generated-C
  limits use checked arithmetic.
- Transitive function effects cover recursion, imports and argument-order
  invalidation (`E-T0065`).

### Verified

- 575 tests pass, including 130 native execution tests; formatting, clippy,
  workspace build, sanitizers and all reference projects pass locally.
- Phase A/Gate B/Gate C/Gate D tri-platform CI green.

## [Unreleased] — Development Order 016 (modular compilation and memory correctness)

### Added

- Quoted project-local `.eh` imports with relative resolution, canonical path
  deduplication, project-root containment and path-traversal rejection.
- Typed header function declarations and automatic sibling `.eh` → `.e`
  implementation discovery.
- Semantic dependency graph resolution with duplicate-import idempotence,
  deterministic dependency-first ordering and cycle diagnostics.
- Project-wide declaration/definition matching, private implementation
  functions, missing-definition diagnostics, ambiguous-name detection and
  multiple entry-point rejection.
- Module-aware canonical symbols/types, mixed French/English modules and
  per-file C17 source mapping in one generated translation unit.
- One shared native memory runtime across modules.
- French, English, mixed-language and cross-module-memory reference projects
  with traditional C17 equivalents.
- Reusable standard-module registry with `elib.memory` as its first entry.

### Fixed

- Aggregate-containing pointer arguments now participate in heap-index
  assignment invalidation.
- Index expressions and reallocation count expressions that may invalidate a
  captured pointer are rejected (`E-T0063`/`E-T0064`).
- Partial aggregate updates no longer overwrite a whole aggregate provenance
  summary.
- Reallocation validates element size and alignment as well as canonical
  identity, including zero-count release.
- Same-address reallocation tests are documented as deterministic bookkeeping,
  not native lifetime proof.

### Verified

- 513 tests pass, including 116 native execution tests; formatting, clippy,
  workspace build, ASan/UBSan and modular reference projects pass locally.

## [Unreleased] — Development Order 015 (checked pointer indexing and pointer arrays)

### Added

- Checked zero-based heap-pointer indexing `pointer[index]` for exact live
  registered allocation bases, with mandatory null, registry, canonical type,
  negative-index, bounds and offset checks in debug and release.
- Indexed element reads, writes and address-taking without reading uninitialized
  contents; interior-pointer derivation and restrictions.
- Fixed-size arrays of typed pointers with explicit null/pointer initialization
  and shallow-copy semantics, including nested arrays, structure fields,
  parameters and returns.
- Bilingual heap-array, pointer-array, indexed-element-address and pointer-array
  copy reference programs with traditional C17 pedagogical equivalents.
- Deterministic moving, same-address and forced-preparation-rehash reallocation
  tests; combined-occupancy, consistency and fixed-seed randomized registry
  model tests.
- Aggregate provenance through pointer arrays, element writes, aliases, copies
  and returns.

### Fixed

- Reallocation no longer reuses a stale registry index after a preparation
  rehash, evaluates the expired original pointer, or allocates metadata after a
  successful native realloc.
- Reserved registry insertion no longer invokes capacity preparation.
- Combined live+tombstone occupancy now enforces the documented 75% threshold.
- Expired-pointer double-release removed from mandatory portable guarantees and
  sanitizer gating; retained only as a non-portable observation.
- DO014 report implementation SHA corrected and its uncompleted Phase A CI gate
  recorded explicitly.

### Verified

- Phase A commit `5a523f0` passed independent tri-platform CI run `48919780139`.
- Feature commit `2698ad2` passed tri-platform CI run `48921159921`.
- Report commit `f3ade55` passed tri-platform CI run `48921256725`.
- 498 tests pass, including 110 native execution tests; fmt, clippy, workspace
  build and ASan/UBSan pass locally.

## [Unreleased] — Development Order 014 (memory architecture and recursive structures)

### Added

- Canonical runtime `TypeIdentity` values for allocation bookkeeping; recursive
  textual type signatures and hash-based identity are removed.
- Transactional open-addressing hash registry with collision handling, tombstone
  reuse, checked growth and pre-reallocation metadata preparation.
- Internal deterministic fault injection for registry growth/rehash, user
  allocation and user reallocation, with consistency and preservation tests.
- Exact `memoire.eh`/`memory.eh` standard-library imports in both languages.
- Single authoritative `elib/memory/module.toml` contract embedded at compiler
  build time.
- Typed pointer fields, self-referencing structures and mutually recursive
  structures with native forward declarations and layout assertions.
- Explicit pointer-field initialization; implicit default construction of
  pointer-containing aggregates remains rejected.
- Pointer field access, assignment and addressability with mandatory null checks.
- Aggregate pointer provenance across copies, parameters, returns, branches,
  loops, aliases, heap/caller storage and calls.
- Bilingual linked-list reference programs and a pedagogical C17 equivalent.
- Deterministic linked-list cleanup tests at the first, second and third
  allocation failure.

### Fixed

- Pointer provenance through direct and aliased pointer-to-pointer calls.
- Storing local addresses or local-containing aggregates into caller/heap
  storage.
- Leak-report byte-total overflow and localized record units.
- Registry metadata failure after a moved reallocation.

### Verified

- 484 tests pass, including 101 native execution tests; fmt, clippy, workspace
  build and ASan/UBSan pass locally.
- Tri-platform CI runs `48822609713` at `d1f6516` and `48824524957` at `c6795e9`
  are green on Ubuntu, macOS and Windows.
- Recursive by-value layouts, forward by-value embedding and pointer arrays are
  rejected with stable localized diagnostics.
- Linked-list examples execute bilingually with zero unreleased user allocations.

## [Unreleased] — Development Order 013 (dynamic memory and nullness hardening)

### Added

- Canonical `elib.memory` ELib module with French `memoire.eh` and English
  `memory.eh`, one shared native runtime and module metadata under
  `elib/memory/`.
- Restricted typed calls `MemoireAllouer<T>`/`MemoryAllocate<T>`,
  `MemoireLiberer`/`MemoryFree` and `MemoireReallouer<T>`/`MemoryReallocate<T>`.
  The names remain library exports, not lexer keywords.
- Checked element-count allocation for `byte`, `short`, `integer` and `long`
  counts; zero count returns null without allocation; storage is uninitialized.
- Native live-allocation registry active in debug and release; double free,
  interior release, release of automatic storage and unrecognized reallocation
  are controlled runtime errors.
- Transactional typed reallocation: null behaves like allocation, zero releases,
  and failure preserves the original allocation.
- Bounded debug leak reporting on stderr without changing exit status; release
  builds keep registry validation without the leak hook.
- Bilingual dynamic-memory examples and a pedagogical traditional C17
  reference, plus ASan/UBSan memory cases.

### Fixed

- Definite-null false positives in unreachable statements and branches;
  reachability-aware nullness merging, call-invalidated refinements and
  loop-carried nullness weakening.
- Parser bounds for function parameter and structure field counts; deep-nesting
  parser tests now use the CLI's stack headroom.

### Verified

- 461 tests pass, including 94 native execution tests; fmt, clippy, workspace
  build and ASan/UBSan pass locally.
- Implementation commits `da8fd0f` (Phase A corrections), `64d262b` (memory
  feature), `f919fe9` (sanitizer coverage) and `6492834` (report/status).
  Tri-platform CI run `48760684468` is green on Ubuntu, macOS and Windows. Dynamic
  memory is implemented for the documented subset; pointer arithmetic/indexing,
  pointer fields, pointer arrays, dynamic arrays, general generics and FFI
  remain deferred.

## [Unreleased] — Development Order 012 (null pointers and compiler hardening)

### Added

- Contextual `nul`/`null` pointer literal: declaration, assignment,
  `==`/`!=` with a typed pointer, typed arguments and pointer returns.
- Conservative static nullness refinement through branches and short-circuit
  expressions, with `E-T0047`–`E-T0049` diagnostics.
- Mandatory `ec_null_check` before every pointer dereference; `E-R0012` with
  localized file/line diagnostics and non-zero exit in debug and release.
- Typed null crossing function boundaries; null assignment does not free memory
  or invalidate aliases.
- Bilingual null reference programs and pedagogical C17 equivalent.
- Array-wrapper size, alignment and data-offset assertions for every generated
  wrapper; structure alignment assertions.

### Fixed

- Authoritative 64-bit native layout for pointers, `size_t` and strings; host
  `usize` is no longer used for language layout.
- Shared bounded generated-C writer; overflow aborts with `E-C0010` instead of
  building/joining large strings before checking.
- Block-scope lifetime defect: pointer parameters can no longer retain the
  address of a shorter-lived inner-block local (`E-T0010`).
- Function storage/index temporaries use authoritative native sizes.

### Verified

- 436 automated tests pass (404 baseline preserved): 82 native, 118 semantic,
  79 lexer, 46 parser, 36 codegen, 38 CLI integration, 12 diagnostics, 8 types,
  13 parity/integration tests.
- fmt, clippy, workspace build and ASan/UBSan pass locally.
- Tri-platform CI green on `1a0dc24` (Ubuntu, macOS, Windows). Independent
  review remains pending. Dynamic allocation is deferred to DO013; no merge,
  tag or release publication.

## [0.1.0-alpha.1] — 2026-12-11 (prepared, not tagged or published)

### Added

- **M05 — Native C17 backend (`ec-codegen`)**: deterministic lowering from
  typed HIR for primitives, pointers, functions/calls, arithmetic, conversions,
  display and the Prelude; stable generated names; prototypes; evaluation-order
  temporaries; `#line` source mapping.
- **Checked runtime**: add/subtract/multiply overflow, division/remainder by
  zero, signed-minimum `/-1` and `%-1`, unary negation and invalid explicit
  conversions; localized `E-R0001`…`E-R0009`; nonzero exit status.
- **Native ELib Prelude bootstrap**: `elib/prelude/arithmetic.e` is validated
  against metadata, analyzed without recursive Prelude injection and compiled
  from its typed HIR.
- **Native display**: integer, float (`%.9g`/`%.17g`), localized boolean,
  Unicode character and immutable UTF-8 string output; embedded NUL preserved;
  one newline per display.
- **CLI**: `ec build`, `ec run`, `ec translate --to c`, `-o`, `--keep-c`,
  `--debug`, `--release`; GCC/Clang and Microsoft `cl` detection; safe argument
  arrays; temporary cleanup; paths with spaces; executable existence checks.
- **Tests**: 20 native execution tests, 12 codegen unit tests and ASan/UBSan
  scripts covering builtin and portable checked arithmetic.

### Fixed — Development Order 006 audit corrections

- Floating-point-to-integer conversions use mathematically correct exclusive
  upper bounds and validate the truncated value before casting; `2^63` cannot
  enter `long`.
- Non-numeric types (boolean, string, character, pointer, void) can no longer
  enter arithmetic merely because their `TypeId`s match.
- `decimal` constant evaluation performs every operation at binary32 precision;
  native lowering uses `float` temporaries and disables FP contraction.
- Signed-minimum division/remainder by `-1` are explicit checked errors for every
  supported signed width (ADR-010).
- Literal operand typing is symmetric (`byteValue + 1` and `1 + byteValue`).
- Definition initializers cannot read the variable being defined; outer
  shadowed variables remain resolvable.
- Direct return of a local/parameter address is rejected (`E-T0010`).
- Contextual literal-typing retries no longer duplicate diagnostics.
- Float exponent literals (`1e300`, `1.5E-3`) are lexed.
- Prelude metadata is validated against the actual E implementation; mismatches
  fail compiler initialization.
- Only the active language mode's Prelude aliases resolve.

### Hardened — Development Order 007 (before M06)

- C17 escaping neutralizes all nine trigraph sequences with fixed octal `\077`;
  preserves quotes, backslashes, control bytes, embedded NUL and UTF-8; applies to
  strings, `#line` paths and runtime source locations.
- User-controlled paths are removed from generated C comments; comment text uses
  a conservative ASCII charset.
- Native artifacts compile in private staging directories, are verified, and are
  published with backup/rollback. Existing executables survive failed builds;
  success without a new artifact is rejected.
- Source protection rejects source/alias collisions (canonical, relative,
  symlink, Unix hard link), directories and `--keep-c` path collisions.
- Pointer provenance rejects local-address aliases, nested aliases and storing
  inner-scope addresses in outer-scope pointers while allowing caller-owned
  pointers.
- Private staging directories, real C17 compile/run toolchain validation,
  binary32-suffix floating literals, long-expression and identifier-collision
  tests.
- Tests at hardening gate: **279**.

### Added — M06 structured control flow (Development Order 007)

- `si`/`if`, optional `sinon`/`else`, recursive `sinon si`/`else if`; mandatory
  braces and boolean-only conditions.
- Comparisons `== != < <= > >=` for numeric operands, boolean equality and
  Unicode character code-point order; IEEE-754 NaN behavior.
- Named/symbolic logical operators `et`/`and`/`&&`, `ou`/`or`/`||`,
  `non`/`not`/`!` with left-to-right short-circuiting and exactly-once
  evaluation.
- `tantque`/`while`, `pour`/`for` with optional header clauses, and
  `faire`/`do ... tantque`/`while`.
- `arreter`/`break` and `suivant`/`continue`, targeting the nearest loop;
  for-continue runs the update, do-continue evaluates the condition, break skips
  both.
- Branch/loop lexical scopes, loop-scoped `for` initializers and definite-return
  analysis (conservative for while/for, branch-complete for if/else).
- Native factorial, Fibonacci, recursion and bilingual control-flow examples.
- Tests at M06 gate: **315**.

### Documentation

- ADR-010 revised; **ADR-021** added for the M05 backend/runtime; ADR-005/012
  lifetime and string implementation notes updated; **ADR-022** (generated C
  escaping), **ADR-023** (artifact publication/source protection),
  **ADR-024** (pointer lifetime policy), **ADR-025** (control-flow grammar),
  **ADR-026** (comparison semantics), **ADR-027** (logical operators) and
  **ADR-028** (loop lowering/definite returns), **ADR-029** (control-flow state
  analysis), **ADR-030** (rollback recovery), **ADR-031** (fixed arrays),
  **ADR-032** (structures), **ADR-033** (aggregate lowering/bounds),
  **ADR-034** (case sensitivity/registry), **ADR-035** (simplified range
  iteration), **ADR-036** (aggregate ABI), **ADR-037** (named initialization
  and addressability) and **ADR-038** (aggregate correctness/resource bounds)
  added.
- README, language specification, type system, architecture, status, M05 record
  and release preparation updated for native execution.

### Corrected — Development Order 008 (M06 correction gate)

- Conditional pointer provenance now captures, restores and merges only
  reachable branch states; `if` without `else` merges with incoming state.
- Loop provenance uses a bounded fixed point including continue/break states and
  body-before-update order for `for`; non-convergence becomes `MayLocal`.
- Structured control-flow outcomes (`normal`, `returns`, `breaks`, `continues`,
  `diverges`) now drive definite-return analysis and unreachable-code suppression;
  unreachable source remains typed and warns `E-S0007` but is not emitted.
- Publication rollback propagates restoration failures, preserves backups and
  staging, reports recovery paths, and never deletes the only recovery artifact.
- Fault-injection tests cover failed C publication, failed executable publication,
  failed restoration, commit cleanup failure and direct rollback failure.
- Tests at correction gate: **322**.

### Added — M07 fixed arrays and structures (Development Order 008, unreleased)

- Fixed-size arrays with dimensions after the name, positive compile-time
  lengths, nested row-major arrays, exact positional initializer lists and
  recursive default initialization; 1 MiB aggregate limit.
- Nominal structures declared at top level with primitive, string, array or
  previously declared structure fields; value copy/assignment, positional
  initialization and recursive zero defaults.
- Checked indexing: constant out-of-range indices are `E-T0027`; runtime indices
  use `ec_check_index` and report localized `E-R0010`.
- Typed HIR and C17 lowering for arrays, structures, nested initializers,
  member/index access and expression assignment targets; structure typedefs and
  declarator-aware emission.
- Pointer-to-structure member access through `PointerValue(pointer).field`.
- Bilingual student-management example with array-of-structure records.
- New diagnostics `E-T0024`…`E-T0037`.
- CLI compiler work runs on a 16 MiB worker stack for cross-platform safety on
  long expression chains.
- Tests at M07 local gate: **337**.

## [Unreleased]

### Fixed — DO011 pointer/resource/ABI hardening

- `pointer_origin_in` and local-escape analysis now use the supplied simulated
  pointer state rather than mutable analyzer state.
- Address-of validation rejects function/entry identifiers, temporaries,
  function-return temporaries, read-only loop counters and non-storage
  expressions while preserving variables, parameters, fields, elements and
  dereferences.
- Source files are read through a hard bounded reader; oversized/growing files
  cannot force unrestricted allocation.
- Generated C uses incremental function/aggregate output budgeting.
- Added token-count limit (1,000,000) and named-initializer element limit.
- Generated C enforces 64-bit pointer/size_t/alignment/string ABI assertions.

### Added — DO011 memory-model design (proposed, not implemented)

- Memory model, null pointer, dynamic allocation/ownership, pointer-containing
  aggregate, dynamic array/pointer arithmetic and native interop ADRs
  (ADR-039…044, marked proposed).
- Proposed ELib `memoire.eh`/`memory.eh` architecture and memory safety policy.
- Tests at DO011 local gate: **404**.

### Added — DO010 correctness recovery and aggregate completion

- Aggregate initializer expressions are zero-initialized then materialized
  left-to-right exactly once, independent of C17 initializer evaluation order.
- Indexed storage locations evaluate indices once, bounds-check immediately,
  resolve nested locations in order, and resolve assignment targets before RHS
  evaluation.
- Native aggregate layout now accounts for alignment and padding, with C17
  size/offset static assertions and a 64 KiB aggregate limit.
- Controlled compiler resource limits: 256 KiB function storage, 16 MiB source,
  64 MiB generated C, 192-level semantic expression depth, 256-operator binary
  chains, 4096 initializer elements, 200 retained diagnostics and truncated
  diagnostic source lines.
- Publication reports both executable and generated-C recovery artifacts when
  multiple recovery operations fail.
- Contextual vocabulary now uses registry identities (`RangeStart`, `RangeEnd`,
  `RangeStep`, `ImplicitCounter`) instead of parser/semantic spelling pairs.
- Fixed arrays and structures are by-value types: copy/assignment, by-value
  parameters and returns, including fixed-array parameters/returns.
- Named structure initialization `Point { x: 1, y: 2 }` with source-order
  evaluation and full-field validation.
- Addressable structure fields and array elements with aggregate pointer
  provenance and local-escape rejection.
- Native aggregate ABI documentation and bilingual aggregate examples/tests.
- Tests at DO010 local gate: **401**.

### Added — DO009 case sensitivity, registry and simplified iteration

- Full case-sensitive vocabulary: keywords, type names, intrinsics,
  identifiers, functions, structures, fields and Prelude exports. Canonical
  pointer capitalization is preserved; identifiers are never normalized.
- `E-P0112` localized incorrect-keyword-capitalization suggestions in
  keyword-required positions, without rejecting keyword-like identifiers.
- Centralized classified vocabulary registry covering reserved keywords,
  contextual words/identifiers, primitive types, intrinsics, Prelude functions,
  reserved future features and proposed vocabulary.
- Native `boucle`/`loop` range iteration with inclusive endpoints, automatic
  direction, positive custom steps, automatic or explicit integer counters,
  exactly-once range evaluation, read-only lexical counters and overflow-safe
  boundary termination.
- New diagnostics `E-T0038`…`E-T0042` and runtime `E-R0011`.
- Bilingual simplified-loop and simplified student-management examples.
- Tests at DO009 local gate: **372**.

### Added

- **M00 — Governance bootstrap**: README, GPL-3.0 license, contributing guide,
  code of conduct, security policy, changelog, `.gitignore`, CI workflow,
  Rust workspace, architecture decision records.
- **M01 — Specification drafts**: language specification v0.1 (draft), bilingual
  keyword blueprint, EBNF grammar, type system notes, pointer specification,
  bilingual parity rules, compiler architecture, roadmap and project status.
- **M02 — Compiler foundation (partial)**: `ec-diagnostics` (spans, source
  files, diagnostic rendering) and `ec-lexer` (bilingual lexer, keyword
  registry, language directive detection, include directives, literal and
  comment handling, lexical diagnostics with stable codes).
- **CLI skeleton**: `ec --version`, `ec --help`, `ec check <file>` with
  documented exit codes.
- **Tests**: French/English token parity fixtures, unit tests for directives,
  comments, literals, includes, error recovery and source positions, and CLI
  integration tests.
- **M03 — Parser and AST**: `ec-ast` shared AST and canonical bilingual
  rendering; `ec-parser` recursive-descent parser with error recovery, localized
  syntax diagnostics (`E-P` codes), pointer types/intrinsics, nested-pointer
  `>>` splitting, and bilingual AST-parity fixtures. `ec check` now validates
  lexical and syntax layers.
- **M03.1 — Language syntax refinement (Order 003)**: console output and file
  writing separated (`afficher`/`display` vs reserved `ecrire`/`write`,
  ADR-016); EC (Easy C) identity synchronized; approved mathematical function
  naming documented (ADR-017); ADR-009…015 revised; parser nesting guard
  (`E-P0110`); future arithmetic reference programs added; M04 semantic plan.
- **M04.1 — Semantic infrastructure (Order 004)**: `ec-types` (stable type IDs
  and pending type slots) and `ec-semantic` (symbol tables, program/function/
  block scopes, duplicate detection, identifier resolution, entry-point and
  signature validation, resolved HIR, localized `E-S` diagnostics). `ec check`
  now runs lexer → parser → semantic resolution.
- **Library architecture (Order 004)**: ADR-018 (Prelude/four-layer library
  architecture), revised ADR-017 (ELib Prelude primary, no intrinsic-first
  arithmetic), ELib architecture, include-resolution proposal and ADR-009…015
  approval package. Header-free Hello World and arithmetic references; future
  student-management reference programs.
- **Tests (M04.1)**: semantic symbol/scope/resolution/signature diagnostics,
  pointer resolution, type IDs, large symbol tables, determinism, CLI semantic
  errors, include retention, header-free parity.
- **M04.2 — Type system, arithmetic and compiler integration (Order 005)**:
  semantic primitive/pointer types with canonical IDs; typed HIR with literals,
  operators, calls, conversions and pointer operations; context-sensitive
  literals and boundary checks; checked constant integer arithmetic; explicit
  `convertir<T>`/`convert<T>` conversions; ordinary function calls with
  signature/argument/return checks; pointer compatibility, address/deref
  validation; integer ELib Prelude integration through a prelude scope with
  bilingual aliases; expanded localized `E-S`/`E-T` diagnostics.
- **Tests (M04.2)**: primitive types and boundaries, constant overflow,
  division/remainder by zero, float behavior, conversions, function calls,
  recursion/forward references, returns, Prelude availability/canonical aliases,
  shadowing/warnings, entry points, pointers, display, strings/characters,
  include warnings, bilingual parity and determinism.

### Changed (Development Order 005)

- ADR-009…018 approved; **ADR-019** (metadata-based bilingual exports) and
  **ADR-020** (scope/shadowing/entry policy) added and approved.
- Parser now supports `+ - * / %`, unary `+ -`, floating/boolean/character
  literals, function calls and explicit conversions; comparison/logical/bitwise
  operators remain explicit rejections.
- `ec check` performs full lexical, syntax and semantic/type checking for the
  supported subset; unresolved includes make the result explicitly partial.
- Keyword registry updated from 38 to **39** entries (conversion keyword).
- Prelude signatures are injected into a prelude scope; local declarations shadow
  them; French/English names share one canonical symbol.
- Header-free official type/function/arithmetic examples added and checked;
  student-management references remain future-only.
- M05 C17 backend architecture documented in
  `docs/development/M05_CODEGEN_PLAN.md`.

### Fixed (M04.2)

- Minimum signed literals (`-32768`, `-2147483648`,
  `-9223372036854775808`) are folded correctly after unary negation instead of
  being rejected as out-of-range positive literals.
- Unsupported operators and null now produce explicit parser diagnostics;
  floating literals were moved from rejected to supported.
- Include directives now emit a warning and a partial-check CLI message instead
  of being silently ignored.

### Changed (Development Order 004)

- **ADR-017 revised:** named arithmetic functions are provided by ELib Prelude,
  not primarily by compiler intrinsics. Core operators remain compiler semantics;
  one arithmetic engine; inlining allowed only with observable equivalence.
- Basic Hello World and arithmetic reference examples require **no include**;
  `lib.eh` is optional and the Prelude is automatically available once
  arithmetic is implemented.
- `ec check` now performs lexical, syntax and **symbol-resolution** validation;
  success wording explicitly avoids claiming type checking.
- `argumentC`/`argumentV` remain documentation conventions; entry-point
  signatures are validated when present.
- CLI semantic diagnostics reuse the localized catalog architecture.

### Changed (M03.1)

- Console output now uses `afficher` / `display`. `ecrire` / `write` are
  reserved for file writing and rejected with `E-P0109` until file I/O is
  specified; they are no longer console aliases.
- Keyword registry updated from 37 to **38** entries (display added; file
  writing retained as a distinct token).
- AST `WriteStmt` / `Stmt::Write` replaced by `DisplayStmt` / `Stmt::Display`;
  canonical AST renders `(display ...)`.
- Examples and fixtures migrated to display; new future-reference arithmetic
  programs live under `examples/reference/` and are explicitly not
  parser-supported.
- README identity updated to **E Language — EC (Easy C)**, reconciling the
  architect's direct `main` commits without history rewrite.

### Fixed (M03.1)

- Parser stack-safety: combined nesting limit of 128 across expressions, types
  and blocks reports localized `E-P0110` instead of risking stack exhaustion;
  deep-nesting and large shallow-program tests added.
- Keyword-collision audit: the new `display` keyword forced renaming a test
  function previously named `display`, demonstrating the reserved-word effect.

### Changed (Development Order 002)

- Project identity: primary name **E Language**, secondary name **EC (Easy C)**,
  compiler command `ec`.
- Official entry-point examples use `argumentC` / `argumentV` (documentation
  conventions, not keywords).
- ADR-009 revised for approval; ADR-010 … ADR-015 proposed for integer widths
  and overflow, floating point, immutable UTF-8 strings, literal typing,
  conversions, and evaluation order/precedence.
- Lexical diagnostics are now bilingual: one engine, stable codes, localized
  French/English messages and suggestions, identical spans and exit codes.
  `ec check --diag-lang fr|en` selects the diagnostic language explicitly when
  the `@lang` directive is missing or invalid.
- Malformed UTF-8 is a source error (`E-L0004`, exit status 1), not an I/O
  error.
- Keyword audit: 37 approved entries registered at the time (38 after M03.1); proposed and deferred
  vocabulary remains unregistered and test-enforced.

### Fixed (lexer audit)

- Regression coverage for hostile inputs, huge integer literals, unterminated
  strings/comments/includes, escape-at-EOF, duplicate directives, keyword case
  and accents, Unicode/CRLF positions, empty files and recovery.
- Documented and tested the `>>` lexer contract for nested pointer types
  (`Pointer<Pointer<integer>>`), to be split by the parser in type position.

### Notes

- Lexical analysis, bilingual diagnostics, parser/AST, M04.1 symbol resolution
  and M04.2 type checking are implemented for the supported subset. Runtime
  checks, include resolution, dynamic strings and C generation remain future
  work. The project is pre-alpha.
- Unsupported syntax is rejected explicitly with `E-P`/`E-S`/`E-T` diagnostics;
  recognition of a keyword does not imply support.
- ADR-009…020 are approved where recorded; implementation details still pending
  are documented in each ADR.
- Library functions are not lexer keywords; the integer Prelude is integrated
  through semantic metadata, with native source bootstrapping planned for M05.
- Includes are parsed but unresolved; `ec check` reports a partial semantic
  result (warning) rather than silently claiming full validation.
