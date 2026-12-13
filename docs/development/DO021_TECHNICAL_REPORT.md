# DO021 — Dynamic Strings and Ownership Foundations

**Technical report · E Language / EC (Easy C)**

## 1. Report identity

| Item | Value |
|---|---|
| Development Order | DO021 |
| Branch | `feature/do021-dynamic-strings` |
| Exact baseline | `ff30392254a243a41576843f66236dd8863a4636` |
| Baseline verification | 627 tests, 24 documentation entries, 16 C17 references, CI `49086845700` green |
| Implementation head | `0b0bf3a` |
| Release action | None: no merge, tag, publication or force-push |

## 2. Exact baseline SHA

`ff30392254a243a41576843f66236dd8863a4636`

The reported counts were independently reconciled: 627 workspace tests,
134 native execution tests, 24 executable documentation entries and 16 C17
reference programs.

## 3. Final implementation SHA

`0b0bf3a` is the implementation head at report drafting. It corrects the GCC
dangling-pointer warning found on Ubuntu after the initial implementation head
`4cd1f84`.

## 4. Branch identity

`feature/do021-dynamic-strings`, created directly from the verified DO020
baseline. No additional repository, project directory or Git worktree was
created.

## 5. Owner-approved decisions

The owner approved the exact DO021 dynamic-string contract at the mandatory
Gate B checkpoint: creation, append, length, capacity, reserve, clear, free,
owned-vs-owned comparison, direct display of a identifier, negative/oversized
reserve returning false, invalid-UTF-8 append returning false, and fatal
descriptor invariants `E-R0030`–`E-R0033`.

The owner also ratified the DO020 file API and made future approval checkpoints
binding execution boundaries.

## 6. DO020 ratification evidence

`FILE_API_CONTRACT_DO020.md` now records explicit owner ratification of the six
English/French advanced file signatures, restricted resource/mode/status types,
ten statuses, status equality/inequality and typed output addresses. ADR-093
records that DO020 implemented the contract before explicit ratification; the
history is preserved rather than rewritten.

## 7. Focused DO021 approval evidence

The Gate B decision package is `STRING_API_CONTRACT_DO021.md`. The owner
explicitly approved the recommended contract, including owned-vs-owned-only
comparison and identifier-only query/display forms. The approved contract is
frozen; later changes require a new checkpoint.

## 8. Scope and non-goals

In scope: eight DO020 audit corrections, `elib.string`, owned dynamic UTF-8
text, explicit ownership, checked capacity/growth, mutation, comparison,
display, references, tests, sanitizers, benchmarks and beginner/borrowed-view
architecture.

Non-goals: borrowed public views, automatic conversion, runtime concatenation,
GC/automatic destruction, Unicode indexing/graphemes/normalization, formatting,
file reading, `FileEnd`, standard input, binary APIs, FFI exposure and OOP.

## 9. Requirement traceability

| Requirement | Evidence |
|---|---|
| Eight audit corrections | §10–§18, `DO021_AUDIT_DISPOSITIONS.md` |
| Ratification and checkpoint governance | §6–§7, ADR-093 |
| `elib.string` module/type | §20–§22, metadata/tests |
| Eight public operations | §36–§44 |
| Ownership/lifetime restrictions | §24–§26, semantic tests |
| Allocation/capacity safety | §27–§35, fault harness |
| UTF-8/NUL/comparison/display | §31–§32, §43–§44, integration tests |
| References and docs | §53–§56, §76 |
| Performance/reliability | §67–§69 |
| 86-section report | §1–§86 |

## 10. Eight audit dispositions

A1 ratified the DO020 API. A2 separated recoverable state errors from fatal
invariants. A3 centralized reset validation. A4 fixed the parenthesized output
address bypass. A5 bounded native write progress. A6 accounted for resolved and
unresolved close failure. A7 aligned Windows existence with resolved-target
semantics. A8 reconstructed DO019/DO020 benchmarks without worktrees.

Detailed reproduction, corrections and remaining limits are in
`docs/development/DO021_AUDIT_DISPOSITIONS.md`.

## 11. Additional audit findings

Boundary inspection found no additional compiler-language defect beyond the
documented close-ownership and Windows existence limitations. The string
implementation later exposed one local C17 warning (GCC dangling pointer) that
was corrected in `0b0bf3a`.

## 12. Resource invariant policy

File and string descriptors are validated by authoritative runtime validators.
Corrupted descriptors, stale identities, invalid generation/slot values and
impossible registry states are controlled fatal diagnostics (`E-R0026`–`E-R0028`
for files, `E-R0030`–`E-R0033` for strings). Valid closed-resource misuse,
already-open resources, read-only writes and expected filesystem failures remain
recoverable.

## 13. Reset-descriptor validation

A valid closed/reset file descriptor must have correct magic, closed state,
identity 0, mode 0 and slot -1. A malformed reset descriptor is never accepted
as a successful repeated close. Valid repeated closure remains a no-op. String
reset validation uses length/capacity/allocation-identity invariants.

## 14. Output-pointer safety

The file API unwraps nested parentheses recursively and requires an address of
an identifier lvalue (or an approved pointer parameter); member/index/heap
addresses are rejected. French and English share the same rule. String queries
and display require an existing variable identifier. DO021 does not claim a
general borrow checker.

## 15. Native write-progress validation

Every native write result is checked against the requested chunk and remaining
bytes, and accumulation is checked for `size_t` overflow. Impossible progress is
fatal `E-R0029`; valid partial progress remains available on recoverable
failure. A deterministic impossible-progress harness verifies the fatal path.

## 16. Native close-failure accounting

Close is never retried. The E resource is reset and removed from the registry on
every close error. A failure reported after actual native closure and a failure
where native ownership remains unresolved are distinguished internally for
debug diagnostics. Unresolved handles are never made available for normal use.

## 17. Cross-platform existence semantics

POSIX `stat` follows symlinks. Windows now opens the resolved target with
`FILE_READ_ATTRIBUTES`, share read/write/delete and
`FILE_FLAG_BACKUP_SEMANTICS`, supporting regular files and directories and
distinguishing missing targets from access/sharing failures.

## 18. DO019/DO020 performance reconciliation

Source archives were extracted under `target/do021-bench` and built with separate
target directories; no worktree was created. macOS 27.0.1 arm64, Apple clang
21.0.0, Rust 1.100.1, debug compiler binaries, five runs.

| Workload | DO019 | DO020 |
|---|---:|---:|
| 1,000 beginner writes | 132.74 ms | 91.00 ms |
| 1,000 advanced open/write/close | n/a | 97.02 ms |
| 10,000 writes through one resource | n/a | 40.38 ms |
| Beginner generated C | 35,671 B | 55,536 B |
| `ec check` | 7.21 ms | 5.93 ms |
| `ec translate` | 8.46 ms | 8.64 ms |

Filesystem/process variance dominates small runtime differences; generated C
grew with the resource runtime. No causal performance claim is made.

## 19. Official dual-interface principle

ELib may provide beginner-friendly and advanced explicit-control interfaces over
one runtime, with consistent UTF-8/allocation/error/resource semantics. There are
no separate language modes. Beginner APIs must not hide expected allocation
failure or introduce automatic ownership. DO021 implements only the approved
advanced string API and preserves the existing beginner file interface.

## 20. ELib string-module architecture

`elib.string` is a specialized native module with `texte.eh`/`string.eh`,
canonical type `elib.string.dynamic-string`, eight registered exports and a
`string` runtime capability. It depends internally on memory-runtime allocation
cores but does not expose public memory operations through the string header.

## 21. Owned text representation

The private C descriptor contains magic, state, allocation identity, byte
length, usable byte capacity and a private storage pointer. It is 40 bytes,
aligned to 8 and never a public ABI. E can only construct it through
`StringCreate`; storage is never exposed as an unrestricted pointer.

## 22. Immutable string compatibility

`texte`/`string` remains the immutable `{data, length}` representation used for
literals, parameters, paths and display. There is no implicit conversion,
implicit allocation or ownership transfer between immutable and owned strings.
Existing programs remain valid.

## 23. Resource initialization

`StringCreate` returns a valid empty descriptor with length 0, capacity 0, no
storage and no allocation identity. A `DynamicString` declaration requires this
creation expression; default construction, copy initialization and assignment
are rejected. Empty creation performs no heap allocation.

## 24. Ownership restrictions

The compiler rejects dynamic-string declaration copies, assignment, by-value
parameters/returns, structures/fixed arrays/dynamic arrays containing dynamic
strings, raw memory operations and arbitrary construction. `Pointer<DynamicString>`
is the authorized non-owning mutation form. Query and display accept existing
variable identifiers only.

## 25. Resource lifetime restrictions

Local creation, explicit append/reserve/clear/free, non-owning pointer parameter
forwarding and cross-module mutation are supported. Pointer returns, nested
pointers, aggregate/collection storage and resource returns are rejected. This is
a conservative subset, not a general borrow checker.

## 26. Alias behavior

Valid pointers to the same dynamic-string variable are supported. A copied
internal descriptor is rejected on mutation by the owner identity check.
Queries may read a valid descriptor non-owningly. Free invalidates the storage
identity; stale descriptors are fatal `E-R0031`, not valid empty strings.

## 27. Allocation infrastructure

Text storage uses the existing recoverable memory allocation cores and registry,
with a distinct storage type tag and a dynamic-string identity/owner registry.
The runtime does not introduce a second allocator. Empty strings remain
allocation-free.

## 28. Allocation failure atomicity

All fallible registry metadata is prepared before text ownership changes. On
allocation/reallocation/registry failure, the original storage, bytes, length,
capacity, allocation identity and owner remain unchanged. A failed first append
leaves a valid empty string. Subsequent valid operations succeed.

## 29. Registry integration

The string registry maps allocation identity to base pointer, capacity and owner.
It grows with checked allocation and linear lookup. Token exhaustion returns a
recoverable failure; impossible registry state is fatal `E-R0032`.

## 30. Resource identity validation

Validation checks magic, state, nonnegative length/capacity, `length <= capacity`,
zero-capacity/storage/alidentity consistency, nonzero-capacity/storage/identity
consistency, registry record base/capacity and owner agreement for mutation.
Stale identities and corrupted states terminate before invalid memory access.

## 31. UTF-8 invariants

Append validates UTF-8 with an explicit validator: ASCII, two/three/four-byte
sequences, overlong rejection, surrogate rejection, continuation checks and
U+10FFFF bound. Invalid input returns false without mutation. No normalization
is performed.

## 32. Embedded NUL support

All operations use explicit byte lengths. Embedded NUL is logical content,
counts in length/comparison and is written by display. No `strlen` or
NUL-terminated comparison is authoritative. Reallocation/reserve preserve the
bytes and the internal terminator.

## 33. Capacity growth

Growth chooses `max(required, capacity * 2)` with checked arithmetic, then
allocates `capacity + 1` for the internal terminator. Reservation never shrinks;
satisfied requests succeed without allocation. Empty creation has capacity 0.
Clearing retains capacity.

## 34. Checked arithmetic

Length+append, required+terminator, capacity doubling, signed-to-size conversion,
allocation size and public `long` conversions are checked. Unsupported maximum
capacity or overflow returns false without mutation. The implementation never
relies on wrap-around.

## 35. Allocation limits

Public counts are signed 64-bit and internally limited to values that fit
`long`, `size_t` and the allocation core. Capacity `INT64_MAX` is not accepted
because the terminator/metadata cannot be represented safely. Tests use
deterministic overflow hooks rather than enormous allocations.

## 36. StringCreate contract

`StringCreate()`/`TexteCreer()` returns a valid empty owned string, performs no
heap text allocation, supports length/capacity/display/clear/free and later
mutation. Its result is only usable as a supported declaration initializer; it
does not enable general by-value ownership transfer.

## 37. StringAppend contract

`StringAppend(Pointer<DynamicString>, string) -> boolean` preserves existing
content, appends exact bytes including embedded NUL, validates UTF-8, checks
capacity/growth and returns false without mutation on failure. Empty append is
valid and does not allocate. No newline is added.

## 38. StringLength contract

Returns logical bytes as signed 64-bit `long`; excludes terminator and unused
capacity; does not count scalars/graphemes. Empty/reset returns zero. Query
requires an existing dynamic-string identifier.

## 39. StringCapacity contract

Returns usable bytes, excluding terminator. Maintains `0 <= length <= capacity`.
Cleared strings retain capacity; freed/recreated strings return zero. Query
requires an existing identifier.

## 40. StringReserve contract

Reserves at least the requested capacity, preserves content/length, never
shrinks, treats satisfied requests as success and returns false without mutation
for negative/unsupported requests or allocation failure. Zero reserve succeeds.

## 41. StringClear contract

Sets logical length to zero while retaining valid capacity/storage/identity.
The string remains reusable and displays empty. Clearing is not secure erasure.

## 42. StringFree contract

Releases owned storage through the memory registry, removes the string registry
entry and resets the descriptor to valid empty with zero capacity. Repeated
valid free is safe. Invalid/stale descriptors are fatal. A reset string may be
appended again.

## 43. StringCompare contract

Compares two owned dynamic-string identifiers using unsigned-byte lexicographic
order, length-aware and case-sensitive, with embedded NUL significant. Returns
exactly -1/0/1. No normalization, locale collation or mixed immutable/owned
overload is implemented.

## 44. Direct display behavior

`display message`/`afficher message` accepts an existing `DynamicString`
identifier. It validates the descriptor, writes exact bytes including embedded
NUL, allocates no immutable temporary, transfers/releases nothing and preserves
the normal one-newline console behavior. Temporaries/copies are rejected.

## 45. Metadata integration

`elib/string/module.toml` registers schema-v2 module/header/type metadata and
eight exports with typed argument/return contracts, implementation, category,
status and runtime capabilities. The registry validates runtime/shape
consistency; there is no second metadata authority. `ELIB_EXPORTS` is 28 across
four modules.

## 46. Semantic type integration

`TypeKind::DynamicString` has canonical identity `elib.string.dynamic-string`.
French/English names resolve to the same type. Immutable strings remain distinct.
Length/capacity/comparison/display lower through compiler-assisted non-owning
descriptor access, never a resource copy.

## 47. Pointer validation

Mutable operations require `Pointer<DynamicString>` from `PointerAddress` of an
identifier or an approved pointer parameter. Nested pointers, aggregate fields/
elements and pointer returns are rejected. Parentheses are handled recursively
and do not bypass restrictions.

## 48. Mutation effects

HIR effect scanners visit append/reserve/clear/free children and queries/
comparison operands. Left-to-right/evaluate-once lowering is preserved. Public
views do not exist, so no view invalidation is exposed; unsupported alias
descriptors are fatal at runtime.

## 49. HIR integration

Canonical HIR variants cover create, append, length, capacity, reserve, clear,
free and compare. They preserve argument order, source span, operation identity
and return type. French and English share the same lowering.

## 50. Native C17 generation

Generated C uses `ec_dynamic_string`, `ec_string_*` calls and the shared memory
runtime. It is one translation unit, readable and strict-C17 compilable. The
descriptor is not a stable external ABI.

## 51. Runtime capability emission

String imports emit memory and string runtimes; memory/collection/file imports
remain independent at source-name level. Programs without `elib.string` do not
receive string runtime. Tests cover neither, string only, string+memory,
string+collection, string+file and all four modules.

## 52. Bilingual diagnostics

Missing module/type, copy, by-value transfer, aggregate/pointer placement,
return escape, query/display expression, file invariant and string invariant
diagnostics have French/English forms and stable codes (`E-T0087`–`E-T0093`,
`E-S0012`, `E-R0030`–`E-R0033`). Existing diagnostic identities remain.

## 53. French reference programs

`examples/fr/textes_dynamiques.e`, `reservation_texte.e`,
`comparaison_texte.e`, `longueurs_utf8.e`, `texte_nul.e`,
`reutilisation_texte.e` and `elib_combine.e` cover creation, append, reserve,
clear, compare, UTF-8, NUL, reuse and combined ELib use.

## 54. English reference programs

English counterparts cover the same operations and exact outputs. Beginner file
writing remains available and separate; owned text is not passed to file APIs
without a future contract.

## 55. Mixed-language reference programs

`examples/modular/mixed/dynamic_strings/` has an English consumer of a French
module appending into caller-owned text.
`examples/modular/mixed/dynamic_strings_reverse/` has the reverse direction.
Both produce `Bonjour Easy C` / 14 and return ordinary results, never the owned
resource.

## 56. Traditional C17 references

`examples/reference/c17/dynamic_strings/` covers create/display, reserve/clear,
comparison, UTF-8 byte lengths, embedded NUL and reset/reuse. The modular C17
reference is under `examples/reference/c17/modular/dynamic_strings/`.
`combined_elib.c` covers the combined workload. C17 references do not reproduce
E's compiler ownership enforcement.

## 57. Allocation fault tests

`string_runtime_faults.rs` deterministically injects first-allocation,
reallocation, registry and capacity-overflow failures, plus impossible progress
for files. It verifies false/error results, unchanged content/length/capacity/
identity and successful retry.

## 58. Failure atomicity tests

Before injected failure, tests capture bytes, length, capacity and allocation
identity; after failure they verify all are unchanged. First-allocation failure
leaves a valid empty descriptor. Reallocation failure preserves the old buffer.
Registry failure leaves no active record.

## 59. Resource identity tests

Fatal modes cover invalid magic, invalid length/capacity, invalid identity,
registry mismatch, zero-capacity-with-storage, null descriptor, stale storage and
duplicate owner. Valid empty/allocated/reset descriptors and repeated free remain
accepted.

## 60. UTF-8 tests

Coverage includes ASCII, French accents, Chinese, Arabic, emoji, combining
sequences, empty text, explicit LF/CRLF, embedded NUL, invalid continuation,
truncated/overlong/surrogate/out-of-range internal fixtures (via native fault
tests where E source cannot construct them).

## 61. Embedded NUL tests

Append/length/comparison/display/reallocation preserve `41 00 42` as three
logical bytes. Exact stdout bytes include the NUL and the normal newline.
Manifest decoding supports `\0` for expected output.

## 62. Comparison tests

Equal/different/prefix/empty/embedded-NUL and case differences are tested.
Canonically equivalent but differently encoded sequences are not normalized.
Mixed immutable/owned comparison is rejected at the semantic boundary.

## 63. Capacity boundary tests

Zero reserve, satisfied reserve, below-capacity reserve, growth, negative
reserve, simulated maximum/overflow, terminator overflow and size conversion are
covered. No enormous physical allocation is attempted.

## 64. Console-output tests

Empty, ASCII, multibyte UTF-8, embedded NUL, explicit newline, cleared and reused
strings are displayed with exact byte comparison. The one-newline rule remains.

## 65. Debug and release parity

Creation, append, reserve/clear, comparison, display, free/reuse and UTF-8/NUL
output run in debug/release. Debug text-storage leak reporting is present;
release is quiet. Mandatory invariants remain in release.

## 66. Sanitizer results

`scripts/sanitizers.sh` compiles/runs beginner/advanced file and dynamic-string
programs with ASan/UBSan, checking exact stdout and storage content. The script
passes locally and on Linux/macOS CI. Sanitizers do not prove all ownership
safety.

## 67. Performance methodology

`scripts/string_benchmark.py` translates fixed workloads once, compiles with
`cc -std=c17 -O2`, runs five times and reports medians, min/max, generated C and
executable size. Workloads: 100k allocation-free create/free, 10k/100k appends,
1 MiB construction, pre-reserved 100k appends, 10k comparisons and a combined
append/compare workload. `tests/research/string_benchmark.c` is the C17
comparison.

## 68. Performance results

macOS 27.0.1 arm64, Apple clang 21, Rust 1.100.1, five-run medians:

| Workload | Median |
|---|---:|
| 100k create/free | 5.65 ms |
| 10k appends | 7.48 ms |
| 100k appends | 7.97 ms |
| 1 MiB (1,024 × 1 KiB) | 6.52 ms |
| 100k pre-reserved appends | 5.67 ms |
| 10k comparisons | 4.82 ms |
| 100k append + 10k compare | 9.36 ms |
| C17 equivalent combined | 4.18 ms |

The C17 workload is less checked; E includes registry/ownership/UTF-8/capacity
validation. Differences are workload-specific and not presented as a general
performance claim.

## 69. Resource reliability

The string registry and memory registry are checked after each fault cycle:
active counts return to zero, failed operations preserve identity/storage, and
clear/reuse/free cycles remain stable. Debug leak reporting identifies
`DynamicString storage`; process termination is not treated as explicit release.

## 70. Beginner text-interface proposal

`BEGINNER_ADVANCED_LIBRARY_MODEL.md` preserves the beginner file API and studies
literal-only concatenation, runtime concatenation, simplified length/join/search
APIs and explicit error handling. No beginner text operation is implemented or
frozen in DO021.

## 71. Borrowed-view research

`BORROWED_TEXT_VIEW_PROPOSAL.md` defines backing identity, byte offset/length,
lifetime/epoch, mutation/reallocation/free invalidation and UTF-8 boundary
questions. No public view type is implemented.

## 72. Future file-reading architecture

Reading may target caller buffers, owned strings, views, chunks or whole files.
Empty/EOF/partial/invalid UTF-8/allocation/large/NUL/cleanup/failure-atomicity
questions are recorded. File reading remains deferred.

## 73. Future standard-input architecture

Console input remains separate from file reading. Owned-string input, bounded
buffers, terminals, redirected input, EOF, empty input, encoding and conversion
remain unresolved. No public input syntax is implemented.

## 74. Deferred feature register

Borrowed views, runtime concatenation, automatic conversions, GC/automatic
destruction, Unicode indexing/graphemes/normalization, locale collation,
formatting, file reading, `FileEnd`, standard input, binary APIs, new beginner
file operations, FFI, packages, general enums/generics and OOP remain deferred.

## 75. Backward compatibility

Immutable strings, beginner/advanced file APIs, memory, collections, modular
projects and existing diagnostics remain operational. Existing file tests were
strengthened, not weakened. Dynamic strings are additive and explicit.

## 76. Documentation integrity

All 40 manifest entries are bidirectionally marker-checked, canonically
contained and artifact-verified where file-producing. Complete dynamic-string
examples are canonical files with exact stdout, including embedded NUL. No
unverified duplicate complete programs were added.

## 77. Local quality-gate evidence

```text
cargo fmt --all -- --check                              PASS
cargo clippy --workspace --all-targets -- -D warnings   PASS
cargo test --workspace                                  636 tests PASS
cargo build --workspace                                 PASS
bash scripts/sanitizers.sh                              PASS
```

## 78. Exact-commit CI evidence

| Gate | Commit | Run | Result |
|---|---|---|---|
| Baseline | `ff30392` | `49086845700` | green |
| A | `97605b3` | `49095103813` | green |
| B | `b712851` | `49095438238` | green |
| C–G initial | `4cd1f84` | `49100616588` | failed Ubuntu GCC dangling pointer |
| C–G corrected | `0b0bf3a` | `49101329520` | green Ubuntu/macOS/Windows |
| Report | report commit | report run | recorded by final evidence |
| Final evidence | evidence commit | evidence run | recorded in delivery message |

## 79. Failed attempts and corrections

- DO020 approval implementation preceded ratification; preserved historically and
  corrected by explicit DO021 approval/ADR-093.
- DO020 corrupted descriptors were recoverable statuses; corrected to fatal
  invariants.
- Parenthesized member output addresses bypassed validation; corrected.
- DO021 initial CI `4cd1f84` failed Ubuntu `-Wdangling-pointer` because the
  string registry stored a local descriptor pointer. Storing the owner as
  `uintptr_t` corrected it in `0b0bf3a`; Windows/macOS already passed.

## 80. Test-count reconciliation

| Suite | Count |
|---|---:|
| DO020 baseline | 627 |
| A output-pointer regression | +1 |
| DO021 semantic ownership/query tests | +2 |
| Dynamic-string integration tests | +5 |
| String runtime fault test | +1 |
| **Final workspace** | **636** |

Final detail: 38 CLI integration, 11 CLI unit, 8 modular audit, 1 C17 test
(24 reference programs), 10 documentation tests, 1 ELib runtime, 2 file module,
5 beginner file-writing, 8 advanced file-resource, 5 dynamic-string, 1 string
runtime fault, 1 file runtime fault, 1 collection fault, 1 extended-memory
fault, 2 memory module, 1 memory-runtime fault, 1 linked-list fault, 134 native,
42 codegen, 12 diagnostics, 80 lexer, 5 lexer parity, 50 parser, 9 parser
parity, 197 semantic and 10 type-table. Documentation entries: 40. C17 programs:
24. Native count remains 134.

## 81. Changed source surfaces

`compiler/types`, `compiler/semantic/{string.rs,analyzer.rs,hir.rs,messages.rs,
build.rs,elib_metadata.rs,standard_modules.rs,tests.rs}`, `compiler/codegen/
{lib.rs,runtime.rs}`, `compiler/cli/tests/*`, `elib/string/*`, sanitizer/benchmark
scripts, documentation/specs/ADRs/status, 40-entry manifest, French/English/
mixed/reverse/C17 examples and research benchmark.

## 82. Architecture decision records

ADR-093 DO020 ratification/checkpoint governance; ADR-094 owned string
architecture; ADR-095 ownership/lifetime; ADR-096 UTF-8/NUL; ADR-097 recoverable
allocation; ADR-098 clear/free/reuse; ADR-099 comparison/display; ADR-100
beginner/advanced principle; ADR-101 deferred views/input. ADR-091/092 are
refined accordingly.

## 83. Known limitations

No public borrowed views, runtime concatenation or automatic conversion. No
Unicode indexing/grapheme/locale collation. Query/display accept only existing
identifiers. Mutable pointer forwarding is a conservative subset, not a general
borrow checker. Fatal descriptor invariants terminate the process. Capacity is
bounded by checked signed/native limits and physical allocation. C17 comparison
workloads are less validated than E. Performance is workload-specific.

## 84. Open owner decisions

Borrowed-view type/name/lifetime policy, runtime concatenation ownership,
beginner text API/error model, Unicode indexing boundaries, file-reading result
ownership, standard-input vocabulary/buffering, FFI/ABI exposure and maximum
text sizes beyond the internal checked limit.

## 85. Final acceptance checklist

- [x] Eight DO020 findings documented/corrected.
- [x] DO020 API ratification recorded without rewriting history.
- [x] Gate B owner checkpoint respected and approved.
- [x] `elib.string`, `texte.eh`/`string.eh`, `DynamicString` implemented.
- [x] Eight approved operations implemented.
- [x] Empty creation allocation-free.
- [x] Ownership/aggregate/return restrictions enforced.
- [x] Checked allocation/capacity/growth and failure atomicity.
- [x] UTF-8 and embedded NUL preserved.
- [x] Clear retains capacity; free resets; repeated free safe.
- [x] Length-aware comparison and direct display.
- [x] Shared memory infrastructure reused.
- [x] French/English/mixed/C17 references verified.
- [x] Executable documentation/artifacts preserved.
- [x] Beginner/borrowed architecture documented.
- [x] Public views/reading/input deferred.
- [x] Local gates and sanitizers pass.
- [x] Ubuntu/macOS/Windows exact-commit CI green.
- [x] 86-section report complete.
- [x] No merge, tag, release or force-push.

## 86. Independent review request

DO021 is submitted for independent architectural and implementation review. Focus
areas: invariant classification, string registry ownership/identity, allocation
failure atomicity, UTF-8/NUL behavior, capacity boundaries, direct display,
metadata shape validation and the deferred borrowed-view design. No merge, tag,
release or publication has been performed. DO022 must not begin automatically.
