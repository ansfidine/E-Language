# Project Status

**Version:** 0.0.1 (pre-alpha) · **Date:** 2026-12-13
**Branch of record for this work:** `feature/do024-c-interoperability` from
`a7f8520` (DO023 final baseline; DO022 final baseline; DO021 final baseline; DO020 final baseline; DO019 final baseline; DO018 implementation; DO017 implementation; DO016 implementation; DO015 implementation;
DO014 implementation; DO013 implementation; DO012 implementation `1a0dc24`;
DO011 `7dd91df`; DO010 `12a8af1`; DO009 `537296a`; M07 `931157f`; M06
corrections `74b4d96`)
**Reporting cycle:** M00 + M01 + M02 foundation + Order 002 corrections + M03
(parser/AST) + M03.1 (display/file-write separation, identity, math naming) +
M04.1 (semantic infrastructure, ELib/ADR-018) + M04.2 (types, arithmetic,
conversions, calls, Prelude, typed HIR) + DO006 corrections + M05 (C17 backend,
checked runtime, native execution) + DO007 hardening + M06 (conditions,
comparisons, logical operators, loops, break/continue, definite returns) +
DO008 M06 corrections + M07 (fixed arrays, checked bounds, structures, nested
aggregates, student-management example) + DO009 (case-sensitive vocabulary,
centralized registry, simplified `boucle`/`loop` iteration) + DO010
(correctness recovery, aggregate initialization/storage/layout/resource
controls, by-value aggregate ABI, named initialization, addressable fields and
elements) + DO011 (state-aware pointer provenance, addressability validation,
bounded reading/generation, 64-bit ABI verification, memory-model design) +
DO012 (native ABI correction, bounded writer, block-scope lifetime fix,
contextual null pointers, mandatory runtime null checks) + DO013 (nullness
hardening, typed `elib.memory` allocation/release/reallocation, live registry
and debug leak reporting) + DO014 (canonical runtime identities, hash registry,
deterministic fault injection, exact imports, recursive structures, pointer
fields, aggregate provenance and linked-list examples) + DO015 (registry
transaction corrections, checked heap-pointer indexing, pointer arrays and
reference programs) + DO016 (aggregate invalidation, modular compilation, typed
headers, cross-module identities and mixed-language projects) + DO017 (DO016
audit corrections, public header structures, restricted dynamic arrays and
extended typed memory operations) + DO018 (recoverable collection failures,
stable contracts, unified ELib metadata, initialization investigation,
executable documentation and interoperability/file proposals) + DO019 (DO018
audit corrections, hardened metadata/documentation, canonical `elib.file`,
bilingual path-based UTF-8 writing, shared native file runtime and executable
file references) + DO020 (six DO019 audit corrections, opaque native file
resources, generation identities, typed modes/statuses, advanced file
operations, ownership/lifetime restrictions and string ownership foundations) +
DO021 (DO020 ratification and audit corrections, explicit owned dynamic UTF-8
strings, checked capacity/allocation, comparison, display and beginner/borrowed
architecture) + DO022 (eight DO021 audit corrections, approved UTF-8 file
reading/EOF, beginner path reading, approved beginner standard-input lines and
approved non-owning dynamic-text writing sources) + DO023 (runtime safety
stabilization, approved mathematical standard library, bilingual/mixed/C17
references and controlled verification) + DO024 (Stage A/B runtime safety and
performance consolidation; Gate C native C interoperability package prepared).

## 1. Snapshot

| Area | Status | Evidence |
|---|---|---|
| Repository and governance | Done — pending review | README, LICENSE (GPL-3.0), CONTRIBUTING, CODE_OF_CONDUCT, SECURITY, CHANGELOG, CI |
| Project identity | Updated | **E Language** (primary), **EC (Easy C)** (secondary), compiler `ec` |
| Console output vs file writing | Separated (ADR-016) | `afficher`/`display` own console output; `ecrire`/`write` are implemented file operations (DO019), never aliases |
| File library | Implemented subset (DO019/DO020/DO022) | `elib.file`, `fichier.eh`/`file.eh`, `ecrire`/`write` boolean helper plus opaque resources, modes, statuses, append, existence, size, UTF-8 reading/EOF and non-owning dynamic-text sources |
| File resource safety | Implemented (DO020/DO021) | non-copyable `Fichier`/`File`, generation registry, explicit close, fatal invariant validation, typed modes/statuses, checked progress |
| Dynamic string library | Implemented (DO021) | `elib.string`, `TexteDynamique`/`DynamicString`, eight approved operations, direct display, UTF-8/NUL preservation, checked growth, explicit free |
| File reading | Implemented (DO022/DO023) | `FileRead`, `FileEnd`, beginner `read`/`lire`, 64 KiB lossless recovery buffer, EOF, retry, destination-first validation, advanced unbounded policy |
| Standard input | Implemented (DO022/DO023) | `elib.input`, `saisir`/`input`, native Windows redirected byte handles, line replacement, UTF-8 validation, CRLF/CR/NUL/0x1A policy, 1 MiB limit |
| Mathematical library | Implemented (DO023/DO024) | `elib.math`, 14 beginner operations, `MathPi`/`MathE`, 5 statuses, 7 advanced recoverable operations, selective core/decimal runtime and library linkage |
| Native C interoperability | Implemented (DO024) | Scalar `extern "C"` declarations, fixed-width ABI, symbol aliases, trusted headers, native source/static-library linking, impure call semantics and bilingual/mixed/C17 references |
| Writable output provenance | Implemented (DO023/DO024) | Direct addresses + approved forwarded output parameters; output-parameter reassignment/address escape rejected (`E-T0105`); heap/indirect/member/index/null provenance rejected (`E-T0097`) |
| Library architecture | Approved (ADR-018/019) | Four layers, Prelude scope, metadata exports, include/native proposals |
| Rust workspace | Done | `cargo build --workspace` |
| Diagnostics infrastructure | Done, bilingual | `ec-diagnostics`, 12 unit tests |
| Bilingual lexer | Done (M02/M06/M07/DO009/DO012 vocabulary, 43 keywords) | `ec-lexer`, 80 unit tests + 5 parity tests; centralized classified registry; `nul`/`null` implemented |
| Bilingual diagnostics | Implemented (lexical + parser + semantic/type stages) | Localized FR/EN messages, stable codes, explicit `--diag-lang` fallback |
| Lexer audit + regressions | Done | Hostile input, UTF-8, CRLF, Unicode, EOF, duplicate directives… |
| CLI (`ec`) | Check + native build/run/translate + transactional publication | `ec --version`, `--help`, `check`, `build`, `run`, `translate`; 38 integration + 11 unit + 134 native + 8 modular-audit + 1 C17-reference + 2 memory-module + 2 file-module + 5 file-writing + 8 file-resource + 5 dynamic-string + 6 file-reading + 5 standard-input + 3 dynamic-text-writing + 5 math + 1 math-runtime-fault + 1 math-reference fixture + 7 native-interop + 1 native-reference + 1 string-runtime-fault + 1 file-runtime-fault + 1 input-runtime-fault + 1 memory-fault + 1 list-fault + 1 collection-fault + 1 extended-memory-fault + 10 documentation tests |
| Parser / AST (M03, M03.1, M04.2, M07, DO009, DO010, DO012, DO013, DO014, DO016, DO017, DO019, DO020) | **Implemented** | `ec-ast` + `ec-parser`; 50 unit tests + 9 bilingual AST parity tests; arithmetic/calls/conversions/aggregates/simplified iteration/aggregate ABI/null literal/restricted typed memory calls/pointer fields/header prototypes/quoted imports/restricted generic type syntax/bilingual file-write calls and ELib-resolved file operations |
| Types / semantic (M04.1/M04.2/DO006/M06/M07/DO009/DO010/DO012/DO013/DO014/DO015/DO016/DO017/DO018/DO019/DO020/DO021/DO022) | **Implemented (supported subset)** | `ec-types` (10 tests) + `ec-semantic` (204 tests): types, constants, calls, arrays/structures, loops, initialization, ABI/addressability, nullness, memory, recursive structures, pointer fields, provenance, indexing, pointer arrays, public modular structures, dynamic arrays, extended memory, transitive collection effects, validated ELib metadata, bilingual file writing, opaque resource ownership and dynamic-string ownership/query rules, file-reading pointer/status contracts, input destination contracts and `text_source` writing arguments |
| C17 backend (M05/M06/M07/DO009/DO010/DO012/DO013/DO014/DO015/DO016/DO017/DO019/DO020/DO021/DO022/DO023) | **Implemented (supported subset)** | `ec-codegen` (43 tests): deterministic C17, checked runtime, aggregate wrappers/ABI, ordered initialization, layout asserts, bounded writer, null guards, hash registry, memory runtime, collection runtime, shared file-resource runtime, owned-text, standard-input and mathematical runtimes, extended memory helpers, recursive layouts, indexing, pointer arrays, module source maps and one multi-file translation unit |
| Native execution | **Implemented and tested locally** | 134 native execution tests plus 5 beginner-file, 8 advanced-resource, 5 standard-input, 3 dynamic-text-writing and 5 mathematical integration tests: Hello, arithmetic/Prelude, functions, pointers, UTF-8, conversions, transactions, control flow, loops, recursion, aggregates, simplification, initialization, ABI/addressability, null safety, memory, registry errors, pointer fields, recursive trees, linked lists, heap indexing, pointer arrays, public structures, dynamic arrays, extended memory, path-based writing, explicit file resources, standard-input lines, dynamic-text writing, mathematical operations and modular French/English/mixed projects |
| Aggregates (M07) | **Implemented (fixed-size subset)** | Fixed arrays, structures, nested aggregates, positional/default initialization, checked bounds, pointer-member access |
| Case sensitivity / registry (DO009) | **Implemented and audited** | Exact case-sensitive matching, ADR-034 registry, `E-P0112` suggestions, bilingual tests |
| Simplified iteration (DO009) | **Implemented** | `boucle`/`loop`, automatic/explicit counters, auto direction, positive steps, overflow-safe bounds, read-only scope, ADR-035 |
| Aggregate correctness (DO010) | **Implemented** | Ordered initialization, lvalue location temporaries, native layout/limits, resource controls, recovery reporting, ADR-038 |
| Aggregate completion (DO010) | **Implemented under owner approval** | Array/structure by-value copy/params/returns, named init, addressable fields/elements, ABI docs, ADR-036/037 |
| Prelude | Compiled from actual E source | Five functions automatic in both modes; metadata validated; canonical bilingual aliases |
| Specification | Draft v1.5 + DO023 mathematics + DO024 native C interoperability | `docs/specification/` |
| ADRs | ADR-001 … ADR-132 (mixed accepted/pending status per ADR) | `docs/adr/` |
| Arithmetic / Prelude | Operators + Prelude execute natively | ADR-010/017/018/019/021; runtime checks M05 |
| Control flow | Conditions, comparisons, logical operators, loops, break/continue, definite returns | ADR-015/025/026/027/028; M06 |

Quality gates — all passing locally at the DO024 Gate H head:

```text
cargo fmt --all -- --check                              PASS
cargo clippy --workspace --all-targets -- -D warnings   PASS
cargo test --workspace                                  678 tests PASS
cargo build --workspace                                 PASS
scripts/sanitizers.sh                                   PASS
```

Test detail: 38 CLI integration, 11 CLI unit, 8 modular audit, 1 C17
reference test (33 reference programs), 10 documentation, 1 ELib runtime, 2 file-module, 5 file-writing,
8 file-resource, 5 dynamic-string integration, 6 file-reading, 5 standard-input
integration, 3 dynamic-text-writing integration, 5 mathematical integration,
1 math-runtime fault, 1 math-reference fixture, 7 native-interoperability,
1 native-reference, 1 string-runtime fault, 1 file-runtime fault, 1
input-runtime fault, 1 collection fault, 1 extended-memory fault, 2
memory-module contract, 1 memory-runtime fault, 1 linked-list fault, 134 native
execution, 44 codegen unit, 12 diagnostics unit, 80 lexer unit, 5 lexer parity,
52 parser unit, 9 parser bilingual parity, 205 semantic unit, 10 type-table
unit. Documentation entries: 63; C17 reference programs: 33.

### DO012 — Null pointers and compiler hardening (2026-12-12)

- Authoritative 64-bit native layout for pointers, `size_t`, strings and
  temporaries; host `usize` no longer affects semantics.
- Array-wrapper size/alignment/data-offset assertions and structure alignment
  assertions.
- Shared bounded generated-C writer; early `E-C0010`, no truncated success.
- Block-scope pointer-parameter lifetime defect fixed (`E-T0010`).
- Contextual `nul`/`null` with pointer-only context, `==`/`!=`, arguments,
  returns and alias-safe assignment.
- Conservative nullness refinement and static rejection (`E-T0047`–`E-T0049`).
- Mandatory `ec_null_check` before every dereference, debug and release
  (`E-R0012`), including writes/member/index/nested access with checks before
  RHS side effects.
- Bilingual null reference programs and ASan/UBSan cases.
- Gates: 436 tests, fmt, clippy, build and sanitizers locally; tri-platform CI
  green on `1a0dc24`. Independent review and owner merge authorization remain
  pending.

### DO013 — Dynamic memory and nullness hardening (2026-12-11)

- Phase A corrections: unreachable statements/branches no longer report
  definite-null dereferences or poison reachable merges; call-bearing
  conditions do not refine nullness; loop-carried state is weakened; parser
  parameter/field counts are bounded.
- Canonical `elib.memory` module with `memoire.eh` and `memory.eh`, language
  mismatch (`E-S0009`) and duplicate import (`E-S0008`) diagnostics.
- Restricted typed calls `MemoireAllouer<T>`/`MemoryAllocate<T>`,
  `MemoireLiberer`/`MemoryFree` and `MemoireReallouer<T>`/`MemoryReallocate<T>`;
  these are library exports, not keywords.
- Checked allocation-size arithmetic, zero-count null, integer count types,
  uninitialized storage, null-free no-op and controlled invalid-size errors.
- Native live-allocation registry active in debug and release; double free,
  interior release, release of automatic storage and unrecognized reallocation
  are caught.
- Transactional typed reallocation: null behaves like allocation, zero releases,
  failure preserves the original allocation.
- Bounded debug leak reporting on stderr without changing exit status; release
  keeps registry checks without the leak hook.
- Bilingual examples plus pedagogical traditional C17 reference; ASan/UBSan
  memory cases.
- Gates: 461 tests, fmt, clippy, build and sanitizers locally; tri-platform CI
  run [`48760684468`](https://github.com/ansfidine/E-Language/actions/runs/48760684468) is green on Ubuntu, macOS and Windows at `6492834`.

### DO014 — Memory architecture hardening and recursive structures (2026-12-12)

- Canonical runtime `TypeIdentity` values replace recursive textual allocation
  signatures; nominal structures remain distinct and recursive expansion is
  eliminated.
- Transactional open-addressing hash registry with tombstones, checked growth,
  collision handling and pre-reallocation metadata preparation.
- Internal deterministic fault injection for registry growth/rehash, user
  allocation and user reallocation; tests cover preservation and consistency.
- Exact `memoire.eh`/`memory.eh` standard-library imports; path-prefixed
  near-misses no longer resolve implicitly.
- `elib/memory/module.toml` is the single authoritative contract, embedded at
  compiler build time.
- Pointer provenance through calls hardened for direct and aliased
  pointer-to-pointer mutation.
- Typed pointer fields, self-referencing structures and mutually recursive
  structures; by-value forward references and recursive value layouts rejected.
- Explicit pointer-field initialization; implicit default construction of
  pointer-containing aggregates remains rejected.
- Aggregate pointer provenance across copies, parameters, returns, branches,
  loops, aliases, heap/caller storage and calls.
- Shallow-copy semantics and native recursive layout/code generation preserved.
- Bilingual linked-list examples plus pedagogical traditional C17; allocation
  failure cleanup verified at the first, second and third allocation.
- Gates: 484 tests, fmt, clippy, build and sanitizers locally; tri-platform CI
  runs [`48822609713`](https://github.com/ansfidine/E-Language/actions/runs/48822609713)
  at `d1f6516` and [`48824524957`](https://github.com/ansfidine/E-Language/actions/runs/48824524957) at `c6795e9` are green on Ubuntu, macOS
  and Windows.

### DO015 — Registry correctness, checked indexing and pointer arrays (2026-12-12)

- Reallocation now reacquires the registry record after preparation, never
  evaluates the expired original pointer and never allocates metadata after a
  successful native realloc.
- Registry insertion is separated from capacity preparation; reserved insertion
  is non-allocating.
- Combined live+tombstone occupancy is enforced at 75% of power-of-two capacity.
- Deterministic moving/same-address reallocation, forced preparation rehash,
  metadata failure and consistency harnesses added.
- Expired-pointer double-release removed from mandatory portable guarantees.
- Checked zero-based heap-pointer indexing implemented with null, exact-base,
  type/layout, negative, bounds and offset checks in debug and release.
- Indexed element reads, writes and address-taking implemented; interior pointers
  are not release or independent indexing bases.
- Fixed-size pointer arrays implemented with explicit initialization and shallow
  copies, including nested arrays, structure fields, parameters and returns.
- Aggregate provenance extended through pointer arrays, element writes, aliases,
  copies and returns.
- Bilingual heap-array, pointer-array, indexed-address and copy examples added
  with traditional C17 pedagogical equivalents.
- Gates: 498 tests, fmt, clippy, build and sanitizers locally; Phase A CI green
  at `5a523f0` run `48919780139`; feature CI [`48921159921`](https://github.com/ansfidine/E-Language/actions/runs/48921159921)
  is green at `2698ad2`; report CI [`48921256725`](https://github.com/ansfidine/E-Language/actions/runs/48921256725) is green at `f3ade55`.

### DO016 — Modular compilation and memory correctness (2026-12-12)

- Corrected aggregate-argument invalidation, index-expression invalidation,
  reallocation-count invalidation and partial aggregate provenance.
- Added reallocation element-size/alignment validation and deterministic
  mismatch tests; documented same-address bookkeeping versus native lifetime.
- Added quoted project-local `.eh` imports with relative resolution, canonical
  containment and path-traversal rejection.
- Added typed header function declarations and sibling `.eh` → `.e`
  implementation discovery.
- Added dependency graph resolution, idempotent duplicate imports, cycle
  diagnostics and deterministic dependency-first ordering.
- Added project-wide declaration/definition matching, private implementation
  functions, ambiguous-name diagnostics, missing-definition checks and multiple
  entry-point detection.
- Added module-aware canonical symbols/types and mixed French/English modules.
- Added one shared memory runtime across modules and per-file C17 source maps.
- Added French, English, mixed-language and cross-module-memory reference
  projects with traditional C17 equivalents.
- Gates: 513 tests, fmt, clippy, build and sanitizers locally. Phase A CI green
  at `2e24dee` run `48925398241`; Gate B green at `1b01828` run `48930054032`;
  report head green at `5c2d765` run `48930355570`; final evidence head green at
  `13dae62` run `48930846432`.

### DO017 — Modular stabilization, dynamic arrays and extended memory (2026-12-12)

- Corrected all seven DO016 audit findings: canonical containment, complete
  cycle detection, bilingual module diagnostics, single-edge import-depth
  accounting, header/implementation dependency isolation, cumulative resource
  limits and transitive function effects.
- Added conservative release/reallocation/write effects with a fixed-point call
  graph and post-HIR invalidation validation (`E-T0062`–`E-T0065`).
- Added public nominal structures in headers with canonical cross-module
  identity, header-only public visibility, private implementation structures,
  mixed-language signatures, recursive pointer layouts and native layout
  assertions.
- Added the restricted `elib.collection` module and bilingual dynamic arrays:
  zero-capacity creation, checked append/resize/free, logical bounds, geometric
  growth, failure atomicity and explicit descriptor-pointer mutation.
- Added typed `MemorySize`, `MemoryCopy`, `MemoryMove` and `MemoryFill` with
  registered bases, checked ranges, overlap rules, typed fill and controlled
  runtime diagnostics.
- Added French, English and mixed-language reference projects plus traditional
  C17 equivalents and deterministic allocator/runtime fault tests.
- Gates: 575 tests, fmt, clippy, build and sanitizers locally. Phase A CI green
  at `896cedf` run `48932902454`; Gate B green at `0f4fd99` run `48933742048`;
  Gate C green at `52433ad` run `48937492968`; Gate D green at `7f39842` run
  `48939040350`; report head green at `907ec73` run `48940907217`; final
  evidence head green at `31e14fb` run `48941104572`.

### DO025.2 — Final safety and architecture closure (in review, 2026-12-29)

- Closed R01–R06: OS-backed destination locks, canonical ABI/manifest
  fingerprints, test-support isolation, native object compilation, approved
  per-module/entry/runtime layout and expanded selected-backend verification.
- 699 ordinary tests and 707 controlled test-support tests pass; separate
  multi-unit ASan/UBSan passes.
- Exact-commit CI `52444825469` at `14307c9` green on Ubuntu, macOS and Windows.
- Cache reuse and public object/library formats remain deferred; report prepared
  for independent acceptance.

### DO025.1 — Separate-compilation correction (in review, 2026-12-29)

- Corrected eight independent findings: real `ec run` routing, explicit
  runtime boundaries/one registry, stable module symbols and visibility,
  content-hash manifest integrity, toolchain parity, destination locks,
  selected-backend/sanitizer/fault evidence and repeated benchmarks.
- 701 tests pass; ASan/UBSan includes actual separate multi-unit execution.
- Exact-commit CI `52414531535` at `7176972` green on Ubuntu, macOS and Windows.
- Cache reuse, public object/library formats and public `--separate` remain
  deferred; report prepared for independent acceptance.

### DO025 — Separate compilation and native objects (in review, 2026-12-18)

- Resolved eight DO024 audit findings: deterministic native library resolution,
  protected build inputs, platform-aware header paths, symbol namespace checks,
  executable math fixtures, exact-input reference generation, mandatory native
  tests and registry evidence.
- Stage B runtime identity reviewed; existing single-unit runtime remains one
  authoritative instance.
- Owner approved the Stage C contract (ADR-133). Internal
  `EC_SEPARATE_COMPILATION=1` backend generates module-specific C17 units, one
  shared runtime object, native objects and a validated `ec-manifest-v1`
  foundation. Single-unit backend remains the default.
- Cache reuse, public `.eo`/`.elib`, public `--separate` and static-library
  generation remain deferred.
- Gate H verified at `a42be56` / CI `50155621850`; Gate I report prepared.

### DO024 — Native C interoperability and runtime consolidation (in progress, 2026-12-15)

- Resolved eight DO023 audit findings: output-parameter reassignment/escape,
  nested forwarding normalization, selective math runtime emission,
  high-precision numerical fixtures, math-header documentation, benchmark
  evidence and final DO023 report reconciliation.
- Added safe offset-based read delivery (167.1 -> 680.9 MiB/s local) without
  weakening recovery guarantees.
- Implemented approved scalar `extern "C"` / `externe "C"` declarations, fixed-
  width ABI mapping, symbol aliases, trusted header verification, native source
  and static-library linking, impure call semantics, and bilingual/mixed/C17
  references.
- Gate H verification/benchmarks completed; Gate I report prepared for
  independent review.

### DO023 — Runtime safety stabilization and mathematics (in progress, 2026-12-14)

- Resolved eight DO022 audit findings: writable-output provenance, lossless
  native-read recovery, destination allocation-failure recovery, Windows
  redirected byte input, beginner 64 MiB ordering, destination-first validation,
  contract reconciliation and checked native size conversion.
- Added direct-address/output-parameter provenance analysis with `E-T0097`,
  per-resource 64 KiB read buffers, repeated-failure retry tests, exact-limit
  boundary coverage and native Windows `ReadFile` input.
- Gate C owner approval recorded; `elib.math`, `maths.eh`/`math.eh`, fourteen
  beginner operations, `MathPi`/`MathE`, five statuses and seven advanced
  recoverable operations are implemented with bilingual/mixed/C17 references.
- Gate D/E/F/G integration is implemented; Gate H records local/sanitizer/
  tri-platform CI evidence, mathematical and I/O benchmarks. The 120-section
  Gate I report is prepared for independent review.

### DO022 — File reading and input (in progress, 2026-12-13)

- Resolved eight DO021 findings: safe allocation-core pointer outputs,
  authoritative string logical length and owner validation, checked temporary
  Windows handle closure, full UTF-8 boundary matrix, native size checks,
  registry scalability measurement and pointer-provenance dispositions.
- Added approved `FileRead`, `FileEnd` and beginner `read`/`lire` with UTF-8
  pending-byte handling, EOF distinction, delivered/completed byte meanings,
  invalid-encoding and too-small-request statuses, and transactional beginner
  replacement.
- Added 50-entry executable documentation with input fixtures and 26 C17
  reference programs.
- Added approved beginner `saisir`/`input` line input with transactional
  replacement, delimiter/NUL policy, UTF-8 and over-limit recovery, persistent
  buffering, 1 MiB limit and Windows console/redirected handling.
- Added approved non-owning `DynamicString` sources for `write`/`ecrire` and
  `FileWrite`/`FichierEcrire`, with `text_source` metadata, exact-byte output,
  source-preserving failures and mutation-safe evaluation ordering.
- Gate H records local/sanitizer/tri-platform CI evidence and release I/O
  benchmarks; the 115-section Gate I report is prepared for independent review.

### DO021 — Dynamic strings and ownership foundations (2026-12-13)

- Ratified the DO020 file API and corrected eight independent audit findings:
  fatal resource invariants, authoritative reset validation, output-pointer
  parentheses, write-progress bounds, close-failure accounting, Windows
  existence and baseline benchmarks.
- Added `elib.string` with `TexteDynamique`/`DynamicString`, allocation-free
  creation, append, byte length/capacity, reserve, clear, free, comparison and
  direct display.
- Enforced non-copyable ownership, non-owning `Pointer<DynamicString>` mutation,
  identifier-only queries/display and rejection of aggregate/nested/return
  ownership escapes.
- Reused recoverable memory allocation cores and registry; allocation failure
  preserves content, length, capacity and allocation identity.
- Preserved UTF-8 validity and embedded NUL bytes; added checked growth and
  deterministic allocation/registry/capacity fault tests.
- Added French/English/mixed/reverse and C17 dynamic-string references,
  sanitizer coverage, executable documentation and beginner/borrowed-view
  architecture records.
- Gates: 636 tests, fmt, clippy, build and sanitizers locally; exact-commit CI
  and report run `49101828212` are recorded in the DO021 technical report.

### DO020 — Native file resources and ownership foundations (2026-12-13)

- Resolved all six independent DO019 findings: pre-native open failure injection,
  bidirectional documentation markers, canonical path containment, filesystem
  artifact verification, metadata runtime/shape consistency and report
  reconciliation.
- Added opaque `Fichier`/`File` resources with `FileInit`, generation-based
  registry identity, explicit `FileOpen`/`FileClose`, restricted modes and typed
  statuses.
- Added `FileWrite` with checked partial-progress output, `FileExists` and
  checked 64-bit `FileSize`, plus append/read/write mode semantics.
- Enforced non-copyable ownership, non-owning `Pointer<File>` access, rejection
  of resource aggregates, nested resource pointers, by-value parameters/returns
  and resource-pointer escape.
- Extended the shared POSIX/Win32 runtime, native error mapping, registry
  expansion/exhaustion, debug leak reporting and deterministic fault harnesses.
- Added French, English, mixed/reverse modular and traditional C17 references,
  filesystem artifact contracts and sanitizer coverage.
- Established the hybrid string ownership architecture and documented deferred
  reading, `FileEnd` and standard input.
- Gates: 627 tests, fmt, clippy, build and sanitizers locally; exact-commit CI
  results and report run `49086596393` are recorded in the DO020 technical
  report.

### DO019 — File operations and audit hardening (2026-12-13)

- Resolved six DO018 audit findings with reproduction/disposition evidence,
  metadata schema-v2 hardening and strict executable-documentation validation.
- Added canonical `elib.file` metadata, `fichier.eh`/`file.eh`, generated
  constants, standard-module resolution and bilingual header diagnostics.
- Implemented `ecrire(path, content)` / `write(path, content) -> boolean` with
  create-or-truncate, exact UTF-8 length, no implicit newline, empty-content
  support, partial-write progress, checked close and recoverable false failures.
- Added one shared native POSIX/Win32 file runtime, capability selection,
  UTF-8/NUL path validation, Windows wide-character conversion and deterministic
  internal fault hooks.
- Added French, English, mixed, reverse and C17 file references, 5 bilingual
  file-writing integration tests, 1 deterministic runtime-fault test, 2 module
  contract tests, documentation manifest entries and ASan/UBSan coverage.
- Advanced `File`/`Fichier`, open/close/read/write/exists/size/end, modes,
  path reading, standard input and dynamic strings remain unimplemented and are
  recorded only as proposals pending focused owner approval.
- Gates: 608 tests, fmt, clippy, build and sanitizers locally. Gate A CI green
  at `c74be0b` run `49063389507`; Gate B CI green at `1493abf` run
  `49065184856`; Gate C CI green at `9d91d13` run `49065327393`; Gate D CI green
  at `03f311e` run `49066359668`; report CI `49066599609` and final evidence CI
  `49066787262` are tri-platform green; the current branch head, including
  post-report documentation corrections, is verified in CI before review.

### DO018 — ELib stabilization and reliability foundation (2026-12-12)

- Made collection allocation/reallocation metadata failures recoverable while
  preserving the established fatal public memory wrappers.
- Stabilized collection and extended-memory contracts, including repeated
  release, exactly-once resize fill, null free, zero-count validation and
  maximum-count range behavior.
- Unified memory and collection metadata into one validated ELib schema with
  generated module identities, bilingual exports, arity/return contracts,
  implementation classifications and runtime capabilities.
- Added transitive collection logical-range effects (`E-T0075`) and descriptor
  lifetime/aliasing restrictions.
- Investigated bounded heap initialization tracking with static/bitmap/range/
  hybrid/debug-only models, an isolated benchmark and no production policy.
- Added executable bilingual documentation verification and stabilized French/
  English/mixed/reverse modular collection references plus C17 equivalents.
- Added native C interoperability and file-library architecture proposals.
- Gates: 589 tests, fmt, clippy, build and sanitizers locally. Audit CI green at
  `ff69a9e` run `48946631933`; contract CI green at `e47b8b4` run `48946933352`;
  metadata CI green at `8037567` run `48948716408`; initialization CI green at
  `330fc90` run `48949138853`; documentation CI green at `96cc4e0` run
  `48949623703`; interoperability/file CI green at `1b95d37` run `48949895742`;
  report head green at `6fad6ae` run `48950316504`.

## 2. Delivered in this cycle

### M00 — Project foundation

- GPL-3.0 repository initialized with the official structure.
- Governance documents and conventional commit/branch workflow.
- Rust workspace with three crates and workspace-level lints
  (`unsafe_code = "forbid"`).
- CI workflow: fmt, clippy, test and build on Ubuntu, macOS and Windows.

### M01 — Specification drafts

- `LANGUAGE_SPEC.md` v0.1 draft (approved subset, explicit PENDING markers).
- `KEYWORDS.md` with Approved / Proposed / Deferred vocabulary.
- `GRAMMAR.ebnf` (approved rules; PENDING sections marked).
- `TYPE_SYSTEM.md`, `POINTERS.md`, `BILINGUAL_RULES.md`.
- `COMPILER_ARCHITECTURE.md`, this status document, `ROADMAP.md`.
- ADR-001 … ADR-018 (ADR-009 revised; ADR-010…015 proposed; ADR-016…018
  added later).

### M02 — Compiler foundation (lexer portion)

- Language directive detection with bilingual diagnostics and recovery.
- Shared lexer with two keyword dictionaries (38 at M03.1, 39 after the M04.2
  conversion keyword; parity enforced by tests).
- Tokens with byte spans; `SourceFile` line/column mapping (UTF-16-safe
  rendering for diagnostics; columns count characters).
- Comments, string/character literals with escapes, integers/floats,
  punctuation and the C-family operator symbols.
- Include directives (`#inclure` / `#include`) with malformed-path diagnostics.
- `ec check <file>` performing lexical analysis with exit codes 0/1/2.

### Development Order 002 corrections (foundation)

- **Identity:** primary name E Language, secondary name EC (Easy C), compiler
  command `ec`; README, docs and repository description updated.
- **Entry-point convention:** official examples use `argumentC` / `argumentV`
  (documentation conventions, not keywords).
- **Bilingual diagnostics:** one engine, stable codes, localized FR/EN messages
  and suggestions; source mode selects the locale; `--diag-lang fr|en` selects
  it explicitly when the directive is missing/invalid. Identical spans,
  severities and exit codes in both modes.
- **UTF-8 handling:** malformed input is a source error (`E-L0004`, exit 1),
  not an I/O error.
- **Lexer audit:** regression coverage for panics, hostile input, numeric
  literal size, unterminated strings/comments/includes, duplicate directives,
  keyword case/accents, Unicode positions, CRLF, EOF, recovery, nested pointer
  closers (`>>` contract) and memory-linear behaviour.
- **ADR-009 revised** for approval; **ADR-010…015** added as proposed
  type-system defaults (integers/overflow, floats, strings, literal typing,
  conversions, evaluation order/precedence).
- **Keyword audit:** 37 approved entries registered at the time (38 after
  M03.1); proposed/deferred vocabulary remains unregistered and test-enforced.

### M03 — Parser and AST

- **`ec-ast`:** shared AST for programs, includes, functions/entry points,
  parameters (including arrays), types (including nested pointers), blocks,
  definitions, assignments, output/return statements and expressions; every
  node carries source spans; `Program::canonical` renders a span-free,
  language-free form for parity tests.
- **`ec-parser`:** recursive-descent parser with syntax error recovery,
  localized FR/EN diagnostics under stable `E-P` codes, explicit rejection of
  every unsupported feature, and the `>>` type-close split for nested pointer
  types.
- **Bilingual AST parity:** French and English fixtures produce identical
  canonical ASTs; invalid pairs produce equivalent diagnostic codes.
- **CLI:** `ec check` now performs lexical **and syntax** validation; it still
  does not claim semantic validation (M04 not implemented).

### M03.1 — Language syntax refinement and architectural consolidation

- **Repository synchronization:** merged the architect's direct `main` README
  commits (`42b811d`, `a72e5c5`) into the lexer and parser branches without
  rewriting history; the merged README keeps the latest identity and examples.
- **Identity:** primary name **E Language**, secondary name **EC (Easy C)**,
  compiler `ec`; README heading and repository description synchronized.
- **Console output vs file writing (ADR-016):** `afficher`/`display` now own
  console output; `ecrire`/`write` were reserved at M03.1 and rejected with
  `E-P0109` (the approved path helper is implemented in DO019). Token kinds,
  registry, AST
  (`DisplayStmt`/`Stmt::Display`), canonical AST (`(display ...)`), parser,
  examples and fixtures updated. No silent console fallback.
- **Mathematical naming (ADR-017):** approved `addition`, `soustraction`/
  `subtraction`, `multiplication`, `division`, `modulo`; superseded verb names
  are not registered. Traditional operators remain specified. No arithmetic
  implementation yet; reference programs stored under `examples/reference/`.
- **ADR revisions:** ADR-009 clarified (fallback locale never validates a
  directive); ADR-010 overflow model reopened (checked arithmetic recommended);
  ADR-011 special values/division by zero defined; ADR-012 ownership/lifetime
  clarifications; ADR-013 defaults and integer-boundary rules; ADR-014 proposed
  `convertir`/`convert` syntax (not approved); ADR-015 C-lowering requirements.
- **Reliability:** parser nesting guard (`E-P0110`, limit 96 across
  expressions/types/blocks) with deep-nesting and large shallow-program tests.
- **Keyword audit:** registry 38 at M03.1 (39 after the M04.2 conversion
  keyword); proposed/deferred vocabulary remains unregistered and test-enforced.

### M04.1 — Semantic infrastructure

- **`ec-types`:** stable `TypeId`, `TypeTable`, `TypeSlot::PendingSyntax`; every
  written type occurrence receives an ID while semantic type kinds stay gated.
- **`ec-semantic`:** symbol table with stable `SymbolId`/`ScopeId`, program /
  function / block scopes, symbol categories, declaration spans and type IDs;
  duplicate declaration detection per scope; identifier resolution through
  parent scopes; undefined identifier diagnostics; entry-point and function
  signature validation; resolved HIR with symbol/scope/type IDs and expression
  categories; localized semantic diagnostics (`E-S0001`–`E-S0004`).
- **CLI:** `ec check` runs lexer → parser → semantic analysis and reports
  "no lexical, syntax or symbol-resolution errors" (it does not claim type
  checking).
- **Entry-point validation:** zero parameters, `vide`/`void`, or exactly two
  parameters with `entier`/`integer` and `texte`/`string[]` types; invalid counts
  and types produce localized diagnostics. `argumentC`/`argumentV` remain
  conventions, not keywords.
- **Preserved:** pointer syntax, nested pointers, display, file-writing
  rejection, parser nesting guard and all existing tests.
- **Deferred (documented):** shadowing policy (currently allowed), missing-entry
  requirement for library-style files (currently allowed), include/module
  resolution, type checking (M04.2), ELib Prelude and arithmetic.
- **Architecture:** ADR-017 revised (Prelude primary, no intrinsic-first
  arithmetic); ADR-018 created; ELib, include-resolution and approval-package
  documents added; Hello World and arithmetic references are header-free.
- **Reliability:** deterministic symbol/type IDs, large symbol-table test,
  parser nesting guard retained; fuzz/limits remain future work.

### M04.2 — Type system, arithmetic and compiler integration

- **Primitive types:** byte/short/integer/long (fixed widths), decimal/double
  (IEEE-754), boolean, Unicode-scalar character, immutable UTF-8 string with
  explicit length, void, typed pointers; canonical type IDs and interned pointer
  structural identity.
- **Typed HIR:** resolved symbols, semantic types, literal values, binary/unary
  operations, calls, explicit/implicit conversions, pointer operations,
  assignment targets, display/return expressions and spans.
- **Arithmetic:** C17 precedence for `+ - * / %` with unary `+ -`; checked
  constant overflow, division/remainder by zero, `INT_MIN / -1`, unary overflow;
  integer division truncates toward zero; runtime checks were deferred to M05 (now implemented in DO006).
- **Literals:** context-sensitive typing, range validation, minimum-value unary
  folding; floats default to double, integer literals default to integer.
- **Conversions:** value-preserving implicit widening only; explicit
  `convertir<T>`/`convert<T>` with truncation and range/NaN/infinity checks;
  boolean/pointer conversions rejected.
- **Functions:** calls with argument count/type validation, return-type checks,
  forward references, recursion, duplicate detection; missing-return checks for
  the supported subset.
- **Prelude:** integer arithmetic functions injected into a dedicated prelude
  scope through metadata (ADR-019); both language names map to one canonical
  symbol; local declarations shadow Prelude names; source reference validated.
- **Pointers:** address-of variable/parameter, typed pointer construction,
  writable dereference, nested pointers, incompatible assignment and temporary
  address rejection.
- **Diagnostics:** localized `E-S`/`E-T` codes for types, literals, arithmetic,
  conversions, calls, returns, pointers and display; unresolved includes are
  explicit warnings with a partial-check CLI message.
- **Tests at the M04.2 baseline:** 205 total (now 337); new suites cover boundaries, constant overflow,
  conversions, functions, Prelude, pointers, display, strings/characters,
  localization and determinism.
- **M05 preparation:** C17 backend plan documented (lowering, checked runtime,
  dependencies, toolchain, bootstrap, testing, non-goals).

### DO008 — M06 correction gate (before M07)

- **Conditional provenance:** branches capture/restore incoming state and merge
  only reachable normal states; no-else merges with incoming.
- **Loop provenance:** bounded fixed point over initializer/condition/body/update,
  continue and break states; `for` follows body-then-update execution order;
  32-iteration cap becomes `MayLocal`.
- **Control-flow model:** shared `Flow` outcomes (`normal`, `returns`, `breaks`,
  `continues`, `diverges`); definite returns and codegen reachability use the
  same model. Unreachable source is typed and warned (`E-S0007`) but not emitted.
- **Rollback recovery:** rollback errors are propagated; failed restoration
  preserves staging and the backup recovery path; commit cleanup failures warn
  without deleting artifacts.
- **Tests:** 322 total at the correction gate.

### DO011 — Pointer provenance, bounded reading and memory-model design

- **Pointer provenance:** `pointer_origin_in` now uses the supplied simulated
  state; `escapes_local_address_in` is state-aware. Tests cover local
  fields/elements, caller-owned pointers, conditional reassignment, nested
  loops, loop-carried aliases, dereference+member/index chains and local/caller
  returns.
- **Addressability validation:** address-of now accepts only valid writable
  lvalues; functions/entry points, temporaries, function-return temporaries,
  read-only counters and non-storage expressions are rejected.
- **Bounded source reading:** inputs are read through a hard `MAX_SOURCE_BYTES`
  limit without trusting metadata.
- **Bounded C generation:** function writers and aggregate emission enforce the
  output budget incrementally, not after rendering.
- **Resource limits:** token cap (1,000,000), parser chain/initializer limits,
  semantic expression depth, named-initializer cap, structure nesting, layout
  limits, diagnostic cap/truncation.
- **Native ABI:** supported targets are explicitly 64-bit Linux/macOS/Windows;
  generated C statically asserts pointer/`size_t` widths and alignments,
  primitive alignments, string layout and aggregate layouts.
- **Function storage:** 256 KiB budget counts parameters/locals/temporaries but
  is documented as a budget, not a stack-overflow guarantee.
- **Memory model:** proposed storage-duration/pointer-class model, null
  semantics, allocation/ownership alternatives, pointer-containing aggregate
  design, dynamic-array/pointer-arithmetic proposals and safety policy.
- **ADRs:** 039–044 proposed; no memory feature is implemented.
- **Tests:** 404 total; all 401 DO010 tests preserved.
- **CI:** run `48648784700` is green on Ubuntu, macOS and Windows.

### DO010 — Correctness recovery and aggregate completion

- **Scope reconciliation:** the exact owner answer “M07 aggregates satisfy
  Phase B (Recommended)” is recorded; it did not cancel mandatory corrections
  or aggregate sections 9–20. See `DO009_SCOPE_RECONCILIATION.md`.
- **Ordered initialization:** aggregate declarations zero-initialize, then
  materialize each initializer left-to-right exactly once; named fields use
  source order.
- **Storage locations:** index expressions evaluate once into temporaries,
  bounds checks are immediate, nested indices resolve inner-to-outer, and
  assignment targets resolve before RHS evaluation.
- **Layout/limits:** native size/alignment/padding, C17 static asserts, 64 KiB
  aggregate limit, 256 KiB function storage (`E-C0009`), resource caps and
  truncated diagnostics.
- **Artifact recovery:** both executable and generated-C recovery paths reported.
- **Vocabulary hardening:** contextual identities (`RangeStart`, `RangeEnd`,
  `RangeStep`, `ImplicitCounter`) retrieve spellings from the registry.
- **Aggregate completion:** array/structure value copy, by-value parameters and
  returns, named initialization and addressable fields/elements under explicit
  owner approval.
- **Tests:** 401 total; all 372 DO009 baseline tests preserved.
- **CI:** run `48640195529` is green on Ubuntu, macOS and Windows.

### DO009 — Case sensitivity, keyword registry and simplified iteration

- **Case sensitivity (ADR-034):** exact matching for keywords, type names,
  intrinsics, identifiers, functions, structures, fields and Prelude exports.
  `define`/`Define`/`DEFINE` are distinct; pointer capitalization is preserved.
- **Intelligent diagnostics:** `E-P0112` localized capitalization suggestions
  in keyword-required positions without rejecting keyword-like identifiers;
  unknown type variants add a suggestion to `E-T0028`.
- **Centralized registry:** one classified `REGISTRY` table covering reserved
  keywords, contextual words, contextual identifiers, primitive types,
  intrinsics, Prelude functions, reserved future features and proposed
  vocabulary (ADR-034, `KEYWORDS.md`).
- **Simplified iteration (ADR-035):** native `boucle`/`loop` range loops with
  inclusive endpoints, automatic direction, positive custom steps, automatic
  `compter`/`counter` or explicit typed counters, exactly-once range
  evaluation, read-only lexical counters, checked step errors and
  overflow-safe boundary termination. Traditional loops remain unchanged.
- **Contextual vocabulary:** `de`/`from`, `a`/`to` and `pas`/`step` remain
  ordinary identifiers outside loop headers; `a` is explicitly tested as a
  variable.
- **Diagnostics:** `E-T0038`…`E-T0042` for counter/step/read-only/address
  errors and runtime `E-R0011`.
- **Examples:** bilingual simplified-loop and simplified student-management
  references; traditional examples retained.
- **Tests:** 372 total: 76 lexer, 5 lexer parity, 44 parser, 8 parser parity,
  102 semantic, 24 codegen, 59 native, plus diagnostics/types/CLI suites.
- **CI:** run `48633061527` is green on Ubuntu, macOS and Windows; owner review
  remains pending.

### M07 — Fixed arrays and structures

- **Arrays (ADR-031):** dimensions after the name, positive compile-time
  constant lengths, nested row-major arrays, exact positional initializer lists,
  recursive default initialization, 1 MiB aggregate limit. No VLAs, dynamic
  arrays, array assignment/decay, array parameters or array returns.
- **Structures (ADR-032):** top-level `structure`/`struct`, nominal identity,
  primitive/string/array/struct fields, unique fields, declaration-before-use,
  value copy/assignment, positional initializer lists and recursive zero
  initialization. Pointer fields, structure parameters/returns and structure
  comparison remain rejected.
- **Bounds (ADR-033):** constant negative/out-of-range indices are `E-T0027`;
  runtime indices use `ec_check_index` and terminate with localized `E-R0010`.
- **Typed HIR/backend:** `HirInitializer`, index/member expressions, expression
  assignment targets, structure typedefs, C declarators, brace initialization,
  struct assignment and pointer-member dereference lowering.
- **Diagnostics:** `E-T0024`…`E-T0037` and `E-R0010`, bilingual.
- **Example:** bilingual `examples/{en,fr}/student_management.e`, native-tested
  with deterministic output `102` / `80`.
- **Tests:** 337 total: 38 parser, 7 parser parity, 92 semantic, 23 codegen,
  46 native, plus lexer/diagnostics/types/CLI suites.
- **CLI stack safety:** compiler work runs on an explicit 16 MiB worker stack,
  avoiding the 1 MiB Windows main-thread default for long expression chains.
- **CI:** tri-platform verification recorded in the DO008 report; local
  fmt/clippy/test/build and ASan/UBSan pass.

### DO007 — M05 hardening (before M06)

- **C17 escaping:** every question mark is emitted as `\077`, neutralizing all
  nine C17 trigraph sequences; quotes, backslashes, control bytes, embedded NUL,
  UTF-8 and source-location strings use fixed-width octal/short escapes.
- **Comment safety:** user-controlled paths are no longer placed in generated C
  comments; function comments use a conservative ASCII charset.
- **Transactional native publication:** compile in a private staging directory
  beside the destination, verify the artifact, publish with backup/rollback,
  preserve existing executables on failure, and reject success without an
  artifact. Simulated-compiler tests cover no output, partial failure, valid
  replacement, existing destination and directory destinations.
- **Source protection:** reject output paths that are the source through
  relative/absolute aliases, symlinks or Unix hard links (dev/ino), plus
  directory destinations and executable/C path collisions.
- **Pointer lifetime:** provenance tracking rejects local-address aliases,
  nested pointer aliases and storing an inner-scope address in an outer-scope
  pointer; caller-owned pointers remain valid. Full aliasing/branch analysis is
  still not claimed.
- **Additional hardening:** private 0700 staging directories, actual C17
  compile/run detection for auto-detected toolchains, binary32-suffix literal
  emission without double rounding, exact trigraph/path tests, long arithmetic
  chains and helper-name collision tests.
- **Tests:** 279 total at the hardening gate.

### M06 — Structured control flow

- **Conditions:** `si`/`if`, optional `sinon`/`else`, recursive `sinon si`/
  `else if`; curly braces mandatory; boolean-only conditions (`E-T0020`).
- **Comparisons:** `== != < <= > >=` yield boolean; numeric widening rules,
  boolean equality, Unicode character order, IEEE-754 NaN behavior; strings and
  pointers deferred.
- **Logical:** `et`/`and`/`&&`, `ou`/`or`/`||`, `non`/`not`/`!`; boolean operands,
  named/symbolic parity, left-to-right short-circuiting and exactly-once
  evaluation.
- **Loops:** `tantque`/`while`, `pour`/`for` (optional header clauses),
  `faire`/`do ... tantque`/`while`; loop conditions re-evaluated every iteration;
  for-continue runs the update; do-continue runs the condition; break skips
  update/condition.
- **Break/continue:** nearest enclosing loop; outside-loop rejection `E-T0021`.
- **Scopes:** branch bodies and loops introduce lexical scopes; `for` initializer
  variables remain loop-scoped.
- **Definite returns:** last-statement analysis; `if` requires all branches,
  `do` inherits its body, `while`/`for` are conservative.
- **Native lowering:** structured C17 with re-evaluated conditions, unique
  continue labels only when needed, guarded short-circuit blocks, checked
  arithmetic retained.
- **Examples:** native factorial, Fibonacci, recursion and bilingual control-flow
  examples.
- **Tests (M06 baseline):** 315 total; native, ASan/UBSan, debug/release and bilingual evidence.
- **DO008 corrections:** conditional/loop provenance, shared structured-flow
  outcomes, unreachable-code suppression and rollback recovery at `74b4d96`
  (322 tests).
- **CI:** hardening head `be3c276` run `48604628402` and M06 code head
  `ae544ef` run `48605742373` are green on Ubuntu, macOS and Windows.

### DO006 — Independent audit corrections and M05 native backend

- **Audit correction A (float→integer):** mathematically correct exclusive upper
  bounds; `2^63` cannot enter `long`; truncated values validated before casting;
  boundary/NaN/infinity/negative-zero tests for every integer target.
- **Audit correction B (non-numeric arithmetic):** numeric-category validation
  before common-type selection; boolean/string/character/pointer/void arithmetic
  rejected with bilingual regression tests.
- **Audit correction C (binary32):** constant evaluation performs each decimal
  operation at binary32 precision; codegen materializes `float` temporaries;
  native regression produces `0` for the 16777216 + 1 − 16777216 case.
- **Audit correction D (signed minimum remainder):** `MIN / -1` and `MIN % -1`
  are checked errors in constants and runtime for every signed width; ADR-010
  updated.
- **Additional audit fixes:** operand-order-independent literal typing;
  definition initializers cannot read the variable being defined; direct return
  of a local/parameter address rejected; contextual retry diagnostics deduplicated;
  float exponent literals (`1e300`, `1.5E-3`) lexed.
- **Prelude integrity:** metadata is validated against the actual
  `elib/prelude/arithmetic.e` implementation; missing/mismatched signatures,
  duplicate canonical identities and keyword collisions fail initialization.
- **Language-mode audit:** only the active mode's public Prelude alias resolves;
  French and English aliases map to one canonical implementation.
- **M05 backend:** `ec-codegen` consumes typed HIR; deterministic C17; prototypes
  and recursion; checked integer helpers (builtin + portable fallback); safe
  conversions; explicit evaluation-order temporaries; Prelude source compiled
  from HIR; typed pointers; immutable UTF-8 strings; Unicode characters;
  localized runtime diagnostics; `#line` source mapping.
- **CLI/toolchain:** `build`, `run`, `translate --to c`; `-o`, `--keep-c`,
  `--debug`, `--release`; GCC/Clang/MSVC detection; safe argument arrays;
  compiler diagnostics captured; temporary cleanup; executable existence check;
  paths with spaces tested.
- **Tests (baseline):** 259 total (from 205), including native execution and sanitizer
  coverage for builtin and portable arithmetic.
- **Evidence:** local macOS fmt/clippy/test/build pass; sanitizer script passes;
  CI results are recorded in the DO006 technical report after the branch push.

## 3. Environment (verified)

| Tool | Version / status |
|---|---|
| OS | macOS 27.0.1 (arm64) |
| Rust | rustc/cargo 1.100.1 (stable, installed via rustup during this cycle) |
| C compiler | Apple clang 21.0.0 (native builds and ASan/UBSan verified) |
| Git | 2.15.0 — **outdated**; upgrade recommended, no system changes made |
| GitHub CLI | 2.98.0, authenticated as `ansfidine` |
| Git identity | Ansfidine Youssouf `<ansfidine@hotmail.fr>` |

**Git upgrade path (recommendation only, not executed):** install a current Git
via Homebrew (`brew install git` and ensure it precedes `/usr/bin` on `PATH`) or
update Xcode Command Line Tools. A modern Git provides `git switch`,
`git restore`, `init -b`, `branch --show-current`, worktrees and safer branch
protection workflows. No system-wide change was made under this order.

## 4. Open questions (require owner/architect decision)

No implementation may silently resolve an open question. Each entry names the
affected area.

**Order 007 status update:** OQ-05 → textual logical operators approved and
implemented · OQ-15 → structured control-flow grammar approved and implemented
(switch deferred) · OQ-09 → comparison/logical precedence implemented ·
OQ-02/11/28/29 remain implemented as of DO006. OQ-01/13/16/17/24/27/30 remain the
main native/library limitations. Remaining OQs stay open.

| ID | Question | Blocks |
|---|---|---|
| OQ-01 | `string`/`texte` representation: immutable UTF-8 with explicit length is preserved; owned `DynamicString` create/append/length/capacity/reserve/clear/free/compare/display is implemented in DO021. Borrowed views, runtime concatenation, formatting and Unicode indexing remain pending. | Implemented subset / views milestone |
| OQ-02 | Numeric widths/overflow: fixed widths + checked constants and runtime helpers implemented; wrapping operators remain future work. | Wrapping operators |
| OQ-03 | Approve or amend ADR-009 lexical defaults (comments, escapes, char literals). | Lexical stability |
| OQ-04 | Missing-directive recovery: is English fallback acceptable for diagnostics, or should compilation stop at the directive? | Error recovery policy |
| OQ-05 | Textual logical operators: approved DO007; named and symbolic forms share token kinds. | No longer blocking |
| OQ-06 | Untyped entry-point parameters `principal(argc, argv)`: approve the special case? | Parser, entry-point analysis |
| OQ-07 | `fixe`/`const` declaration grammar; const-correctness and const pointers. | M07+ |
| OQ-08 | `lire`/`read` statement syntax and semantics. | I/O statements |
| OQ-09 | Operator precedence: arithmetic, comparisons and logical operators implemented; bitwise/shift/conditional remain deferred. | Bitwise/shift operators |
| OQ-10 | Integer literal formats (hex/binary/digit separators) and float exponent notation. | Lexer extensions |
| OQ-11 | Display format: M05 freezes one newline, localized booleans, `%.9g`/`%.17g`, explicit-length strings; multiple operands remain unsupported. | Multiple display operands |
| OQ-12 | Are top-level `definir` declarations allowed? (The §9 pointer example shows them; §6 wraps declarations in `principal`.) | Parser, semantic scopes |
| OQ-13 | Include path validation and search rules; angle vs quoted forms, cycles, visibility, path traversal (`docs/architecture/INCLUDE_RESOLUTION.md`). | Include resolution, security |
| OQ-14 | Grammar for `structure`, `enumeration`, `union`, `alias`. | M09 |
| OQ-15 | Control-flow grammar: conditionals, else-if, while/for/do, break/continue implemented; switch deferred. | Switch statements |
| OQ-16 | Pointer details: arithmetic, comparisons, casts, void pointers, nested `Pointer<Pointer<T>>` parsing strategy (`<` disambiguation). | Parser, M10 |
| OQ-17 | Resolved in DO012: contextual null typing, equality, static rejection and mandatory runtime guards implemented. Pointer defaults remain under OQ-26. | Closed except defaults |
| OQ-18 | Character semantics: approved Unicode scalar value; implemented for literals/conversions. | Pending string indexing only |
| OQ-19 | Confirm identifier rules: Unicode letters, case sensitivity, accent handling in French identifiers. | Lexer |
| OQ-20 | Bilingual diagnostics: when must messages be available in French and English? | UX, tooling |
| OQ-21 | Documentation language policy: English-only drafts now, bilingual later? | Docs workflow |
| OQ-22 | Resolved in DO013: memory API names are ELib exports (not keywords); allocation, release and typed reallocation are implemented. | Closed for implemented subset |
| OQ-23 | **E Language** and **EC (Easy C)** are confirmed; component names (ELib, ELS, EDB, EPM, EF, E Studio, E Academy) remain proposals. | Branding, docs |
| OQ-24 | Header (`.eh`) semantics: prototypes, include guards, separate compilation model. | M11 |
| OQ-25 | License expression: `GPL-3.0-only` (current) vs `GPL-3.0-or-later`. | Licensing metadata |
| OQ-26 | Scalar declarations require initializers; aggregate defaults are implemented. Pointer and pointer-field defaults remain pending. | DO013+ |
| OQ-27 | File and input semantics: boolean path writing, explicit `File` resources, typed modes/statuses, partial progress, existence, size, UTF-8 reading/EOF, standard-input lines and non-owning dynamic-text writing sources are implemented. Pointer-form writer sources remain deferred. | Implemented subset |
| OQ-28 | Arithmetic semantics: operators and integer Prelude execute natively; overloads remain pending. | Overloads |
| OQ-29 | ELib Prelude bootstrap: actual `arithmetic.e` is validated, analyzed and compiled; package metadata format remains proposed. | Package metadata |
| OQ-30 | Include/module resolution, build-file selection, path security, native dependency manifest and FFI boundary. | Library/build milestone |

## 5. Known limitations

- `ec check` performs lexical, syntax and semantic/type checking for the
  supported subset. `ec build`/`run` compile native executables for that subset;
  unsupported features are rejected by the front end or backend.
- Type checking covers primitives, pointers, arithmetic, comparisons, logical
  operators, conversions, literals, function calls, returns, control flow,
  display, null pointers, the integer Prelude, file operations, file reading,
  standard input and owned dynamic strings. Unsupported features are explicit
  parser/backend rejections: switch (`E-P0101`), constants (`E-P0103`),
  bitwise/shift operators (`E-P0106`), top-level declarations (`E-P0108`) and
  nesting beyond the guard (`E-P0110`). Boolean path writing, explicit file
  resources, public reading, `FileEnd`, standard input and dynamic strings are
  implemented for the documented subset.
- Arithmetic and the Prelude execute natively. Runtime overflow, division/remainder
  by zero, signed-minimum `/-1` and negation errors terminate with localized
  `E-R` diagnostics inside conditions, loops and function calls.
- Structured conditions, comparisons, short-circuit logical operators, loops,
  break/continue, recursion, definite-return analysis, file reading, standard
  input and owned dynamic strings are implemented. Switch, unions/enums,
  pointer-form writer sources, borrowed views and general package
  management remain deferred.
- Strings support static literals, initialization, assignment, function values
  and native display with explicit byte lengths, embedded NUL and UTF-8.
  `DynamicString` adds explicit allocation, ownership, length/capacity and
  mutation. Concatenation, indexing and automatic conversion remain deferred.
- Shadowing is allowed; the optional warning is available but off by default.
  `ec check` does not require an entry point; `ec build`/`run` require exactly
  one no-argument entry point. Entry-point argument forms are rejected (`E-C0003`).
- Unresolved includes are warnings (`E-S0005`) and `ec check` reports a partial
  semantic result. Native builds reject them (`E-C0001`). The built-in
  `elib.memory` module is resolved; general include/module/package resolution is
  not implemented; `lib.eh` is not required for basic programs.
- Null pointers, mandatory runtime guards, `elib.memory`, typed pointer fields,
  recursive structures, shallow copies, pointer arrays, checked exact-base heap
  indexing, project-local headers and multi-file native builds are implemented.
  Unrestricted pointer arithmetic/ordering/subtraction/casts, array decay,
  general interior-pointer indexing, public file reading, packages and general
  generics are not implemented. Public structures/constants/aliases in headers,
  package metadata and physical separate compilation remain pending.
- File resources are non-copyable and protected by conservative compiler rules,
  but DO020 is not a general borrow checker. Native resource identity checks,
  generation retirement and explicit close are implemented; no sandbox, atomic
  replacement, durability sync, locking or TOCTOU protection is claimed.
- The parser has a 96-level nesting guard; semantic tests cover large tables and
  deterministic analysis. Resource-exhaustion safety is not formally proven;
  fuzzing and memory-limit harnesses remain future work.
- ELib includes the compiled Prelude and the built-in `elib.memory`,
  `elib.collection` and `elib.file` modules for their approved subsets;
  packages, general modules and FFI do not exist yet.
- `.eo`/`.elib`/`.epkg` formats are documented as intended extensions only.

## 6. Recommended next actions

1. Independent review of DO022 audit corrections, file reading and standard
   input, including UTF-8 boundaries, delimiter policy, recovery and limits.
2. Verify tri-platform CI on the DO022 gate commits. No merge has been
   performed.
3. Complete Gate H integrated verification/benchmarks and the Gate I technical
   report with independent review.
4. Review/merge only after independent verification and explicit owner
   authorization; retarget each stacked branch in order and re-run CI.
5. Publish/tag `v0.1.0-alpha.1` only after owner authorization.
6. Obtain owner decisions for remaining deferrals: pointer-form writer sources,
   advanced typed-status input, borrowed text views, pointer/default
   initialization and pointer arithmetic.
7. Resolve remaining gated items: borrowed text views/runtime concatenation
   (OQ-01), general include resolution (OQ-13/30), pointer arithmetic/casts
   (OQ-16), overloads (OQ-28), switch statements and package metadata.
8. Recommend upgrading the local Git (2.15) via Homebrew or Xcode CLT; no
   unauthorized system change was made.
