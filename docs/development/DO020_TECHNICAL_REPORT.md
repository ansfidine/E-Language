# DO020 — Native File Resources and Ownership Foundations

**Technical report · E Language / EC (Easy C)**

## 1. Report identity

| Item | Value |
|---|---|
| Development Order | DO020 |
| Branch | `feature/do020-file-resources` |
| Exact baseline | `83ce067c4653cbf1ef8997d705625d25048713fa` |
| Baseline verification | 610 workspace tests, 16 documentation entries, CI `49069988113` green |
| Implementation head | `4247c4f` |
| Final report/evidence | recorded by the commits and runs listed in §64 |
| Release action | None: no merge, tag, publication or force-push |

This is the authoritative DO020 delivery report. It records the mandatory audit
corrections, the focused resource contract, implementation, references, tests,
performance measurements, CI evidence and deferred architecture decisions.

## 2. Exact baseline SHA

`83ce067c4653cbf1ef8997d705625d25048713fa`

This is the DO019 final baseline after the calculation-walkthrough correction and
Windows CRLF-safe documentation test. It is not the earlier `03f311e` report head.

## 3. Final implementation SHA

`4247c4f` is the implementation head at report drafting. It contains the
corrected POSIX symlink harness declaration. The report and final evidence
commits are recorded separately per §118 of the order; their exact CI runs are
given in §64.

## 4. Branch identity

`feature/do020-file-resources`, created directly from the exact baseline above.

No additional project directory, repository, worktree or alternative
implementation was created.

## 5. Owner-approved architecture decisions

The DO020 authorization approved the direction: opaque native file resources,
explicit initialization/closure, generation identities, restricted modes,
typed statuses, partial-progress reporting, existence/size queries, one shared
runtime, ownership/lifetime enforcement and hybrid string-ownership foundations.

Advanced reading, `FileEnd`, standard input and dynamic-string implementation
remain deferred.

## 6. Focused API approval evidence

The exact public contract is frozen in
`docs/architecture/FILE_API_CONTRACT_DO020.md`: `FileInit`, `FileOpen`,
`FileClose`, `FileWrite`, `FileExists`, `FileSize`, French equivalents, modes,
statuses, output-parameter rules and state transitions.

The DO020 order's recommended candidate signatures were adopted for
implementation. No additional public operation was introduced. Independent
review must confirm or revise the exact contract; this report does not claim
that later review already happened.

## 7. Scope and non-goals

In scope: six DO019 audit corrections, opaque resources, generation registry,
typed modes/statuses, advanced operations, ownership/lifetime restrictions,
references, tests, sanitizers, performance and string-ownership architecture.

Non-goals: public reading, `FileEnd`, standard input, dynamic owned strings,
borrowed public views, binary/streaming APIs, seeking, locking, atomic
replacement, durability synchronization, deletion, renaming, directory
management, general FFI, general enums, package management and OOP.

## 8. Requirement traceability

| Requirement | Evidence |
|---|---|
| Six audit corrections | §9–§10, `DO020_AUDIT_DISPOSITIONS.md` |
| Opaque resource and generation registry | §15–§18, runtime tests |
| Typed modes/statuses | §23–§24, semantic/runtime tests |
| Advanced operations | §26–§31, integration/C17 references |
| Ownership/lifetime restrictions | §19–§21, semantic and alias tests |
| Shared POSIX/Windows runtime | §32–§35, tri-platform CI |
| Partial progress | §29, fault harness |
| Existence/size | §30–§31, runtime/query tests |
| Bilingual/mixed/C17 references | §42–§45 |
| Deterministic faults, sanitizers | §46–§47, §53 |
| String ownership foundations | §56–§59 |
| 72-section report | §1–§72 |

## 9. Six audit dispositions

A1 open-failure injection now occurs before native open. A2 documentation
markers are validated in both directions. A3 manifest paths use canonical,
component-aware containment. A4 filesystem artifacts have exact manifest
contracts. A5 metadata runtime/shape consistency is validated. A6 the DO019
record is reconciled with its actual 610-test/16-example baseline.

The full reproduction, root cause, correction and before/after record is in
`docs/development/DO020_AUDIT_DISPOSITIONS.md`.

## 10. Additional audit findings

Boundary inspection covered interrupted POSIX close, invalid internal strings,
partial-write reporting, nonregular objects, Windows sharing, path conversion
failures and cleanup after native failures. No additional compiler/runtime
defect was confirmed. Dispositions are documented in the audit file: close is
not retried; invalid descriptors are rejected; nonregular size queries return
`FileInvalidKind`; Windows sharing maps to access denied; conversion failures
occur before native open; commit failure closes the handle and releases the
reservation.

## 11. Documentation validation architecture

The authoritative scope is `docs/**/*.md` plus `README.md`, explicitly excluding
`target`, `.git`, `node_modules` and `vendor`. Fenced code samples are ignored.
The runner validates exact marker syntax, unique identities, manifest ownership
and one marker per entry, then executes runnable/multi-file examples and checks
artifacts before deleting the temporary directory.

## 12. Canonical path containment

Manifest paths reject empty values, absolute paths, drive-qualified paths, UNC
paths, backslashes, `.`/`..` components and roots. Existing paths are
canonicalized and compared component-wise against the canonical repository
root; symlink escapes and wrong file/directory kinds fail. The same helper is
used for documentation, E sources, headers, C17 references and supporting files.

## 13. Filesystem artifact verification

The manifest's 12th column supports `bytes:HEX`, `empty`, `absent` and
`length:N`. Checks occur after process execution and before cleanup. Artifact
bytes are never newline-normalized. Missing files, wrong bytes, extra newlines,
changed UTF-8, nonempty empty files, unexpected existing files, wrong lengths
and traversal/symlink escapes are rejected.

## 14. Metadata validation

Schema v2 now validates each operation's required runtime capabilities,
implementation classification, category, implemented status and contract
arity/types against compiler-supported operation shapes. Duplicate capabilities,
missing/extra runtimes, wrong module kind, missing native/shared flags and
unsupported canonical identities fail the build. `elib.file` advanced exports
use the same registry; there is no second metadata registry.

## 15. Resource type architecture

`Fichier`/`File` is a restricted `TypeKind` with canonical identity
`elib.file.file-resource`. It is opaque, non-copyable and not a structure,
pointer, integer, C `FILE *` or OS handle. `FileInit()` creates the only valid
initial value. The internal C descriptor is a private 24-byte record with
magic, state, identity, mode and slot.

## 16. Resource state machine

```text
UNINITIALIZED -> FileInit -> CLOSED/RESET
CLOSED/RESET -> FileOpen -> OPEN
OPEN -> FileClose -> CLOSED/RESET
```

Failed open leaves a valid closed resource. Opening an already open resource is
unsupported and does not replace the handle. Repeated close of a valid reset
resource is a successful no-op. Close failure releases/resets the resource and
returns `FileCloseError`.

## 17. Resource registry

The native registry stores generation, state, mode, native handle and opening
source location. It grows geometrically, reuses empty slots, reserves metadata
before destructive native open, closes a handle if commit fails, releases
reservations on native-open failure and reports debug leaks with source/mode
information. Native handles never appear in E source.

## 18. Generation identity

Each reservation increments a slot generation; a resource stores that identity.
Slot reuse cannot revive a stale descriptor. `UINT32_MAX` retires a slot rather
than wrapping. Tests cover registration, closure, reuse, stale rejection,
expansion and forced generation exhaustion.

## 19. Ownership restrictions

The compiler rejects resource declaration copies, assignment, by-value
parameters, by-value returns, structures/fixed arrays/dynamic arrays containing
resources, raw memory operations over resources and integer/pointer conversion.
`File` is not a general aggregate or serializable value.

## 20. Lifetime restrictions

`Pointer<File>` is the only non-owning access form. Nested resource pointers,
resource-pointer aggregates/collections and resource-pointer returns are
rejected. Resource pointer parameters and cross-module access are supported.
The implementation is conservative and does not claim a general borrow checker.

## 21. Alias behavior

Two authorized references to the same resource variable are permitted through
pointers/function parameters. Closing through an alias resets the shared
resource variable; later writes/size/close through the original or alias return
`FileUnsupportedOperation` or a safe repeated-close success. Stale copied
descriptors are rejected. Reopening a reset resource is supported.

## 22. Resource initialization

`FileInit()` returns a valid closed/reset resource. A `File` declaration requires
this initializer; `File file;` or `File f = other;` is rejected. Initialization
does not open a file, and no implicit native handle is created by declaration.

## 23. File mode contracts

`ReadMode`/`ModeLecture` opens an existing file without create/truncate.
`WriteMode`/`ModeEcriture` creates or truncates on open and permits subsequent
writes at the current position. `AppendMode`/`ModeAjout` creates when permitted
and writes at the native end. Modes are typed constants, not integers or a
general enum; no arithmetic/bitwise/integer construction is allowed. DO020
accepts only a direct approved mode constant at `FileOpen`.

## 24. Typed status contracts

Ten read-only bilingual statuses cover success, invalid path, not found, access
denied, resource exhaustion, I/O error, close error, unsupported operation,
invalid kind and size overflow. Statuses compare only with `==`/`!=`; they are
not truthy integers. Expected filesystem failures are recoverable; runtime
misuse returns `FileUnsupportedOperation` rather than fatal termination.

## 25. Native error mapping

POSIX maps missing/not-directory to not found, permission/read-only to access
denied, memory/descriptor exhaustion to resource exhausted, invalid/oversized
names to invalid path, directory kind to invalid kind and unknown failures to
I/O error. Windows maps the corresponding `GetLastError()` classes and sharing
violations. Native numbers are not public API; unknown errors fall back to I/O
error.

## 26. FileOpen behavior

`FileOpen` validates the resource pointer/magic/state/identity, mode and UTF-8
path; reserves registry metadata; converts the path; opens natively; commits the
registry entry; and only then transitions the resource to open. Failure leaves
the resource closed/reset. Opening an open resource is unsupported.

## 27. FileClose behavior

`FileClose` accepts null? No: a null/corrupted resource pointer is unsupported.
A valid reset resource returns success. An open resource is removed from the
registry, closed natively once, reset and returned with success or
`FileCloseError`. The failed handle is not retried or left available for normal
use.

## 28. FileWrite behavior

`FileWrite` requires a valid open write/append resource and a non-null progress
pointer. Read-mode writes and null progress return `FileUnsupportedOperation`.
It does not close or truncate on each call. Content length is explicit; embedded
NUL content is preserved.

## 29. Partial-progress accounting

The progress long is initialized to zero. Only confirmed native progress
increments it. It never exceeds the requested content length and remains
available after a partial failure. Zero progress with remaining data stops with
an I/O status. Counts are bytes, not Unicode characters. Success does not imply
durable storage.

## 30. FileExists behavior

`FileExists` initializes its boolean output to false. An existing object returns
success/true; a confirmed absent path returns success/false; invalid,
inaccessible or unclassifiable paths return an error status. Directories count
as existing; symlinks follow targets; dangling POSIX symlinks are absent.
Existence is not a reservation.

## 31. FileSize behavior

`FileSize` requires an open resource and non-null long output, which is
initialized to zero. POSIX uses `fstat`; Windows uses `GetFileSizeEx` plus file
type/directory checks. It preserves file position, rejects nonregular objects
with `FileInvalidKind` and returns `FileSizeOverflow` for unrepresentable sizes.

## 32. POSIX implementation

POSIX uses `open`, `write`, `close`, `fstat` and `stat`, with `O_APPEND` for
append and `O_CREAT|O_TRUNC` for write. `EINTR` is retried for writes, but close
is never blindly retried. Paths are UTF-8 bytes validated and copied into a
temporary NUL-terminated buffer. `S_ISREG` protects size queries.

## 33. Windows implementation

Windows uses `MultiByteToWideChar` and `CreateFileW`, `WriteFile`,
`CloseHandle`, `GetFileSizeEx` and `GetFileAttributesW`. Opens share read/write/
delete; append uses `FILE_APPEND_DATA`; `FILE_READ_ATTRIBUTES` is included for
queries. Conversion/allocation failures return a status before opening. The
wide-character path policy avoids ANSI code-page dependence.

## 34. Shared beginner/advanced runtime

The beginner `ecrire`/`write` helper creates an internal temporary resource and
uses the same open/write/close primitives and registry as the advanced API. It
returns the same boolean behavior as DO019 and never exposes the resource.
Runtime emission is selected by `elib.file` and is not duplicated.

## 35. Native path conversion

Paths are validated as UTF-8, rejected if empty or containing NUL, and converted
per platform. Relative paths resolve against the application working directory,
not source/project/compiler directories. Absolute paths are passed through. No
sandbox, path allow-list, symlink protection or TOCTOU protection is claimed.

## 36. Failure atomicity limitations

Registry reservation occurs before destructive open where possible, and commit
failure closes the acquired handle. A native open may still create or truncate a
file before a later failure; that operating-system side effect cannot be rolled
back. Writes may leave a completed prefix. No transactional filesystem behavior
is promised.

## 37. Compiler integration

`file.rs` centralizes bilingual operation/type/constant identities. TypeTable
adds restricted File/FileMode/FileStatus kinds. The parser uses ordinary calls;
the analyzer intercepts file-module operations, validates types/ownership/
output pointers and lowers canonical HIR. Codegen emits the shared runtime calls.

## 38. Semantic restrictions

The analyzer rejects missing imports (`E-T0077`/`E-T0078`), resource copies
(`E-T0079`), aggregate resource placement (`E-T0080`), resource-pointer
placement (`E-T0081`), resource returns (`E-T0082`), invalid output pointers
(`E-T0083`), mode invalid (`E-T0084`), read-only constants (`E-T0085`) and
invalid resource aliases (`E-T0086`). Existing diagnostics remain stable.

## 39. HIR integration

HIR variants `FileInit`, `FileOpen`, `FileClose`, `FileWrite`, `FileExists`,
`FileSize`, `FileModeConstant` and `FileStatusConstant` preserve canonical
operation identity, resource reference, argument order, mode/status identity and
source span. Effect scans visit all child expressions.

## 40. Native C17 generation

Generated C remains one readable translation unit. Type rendering uses
`ec_file`, `ec_file_mode` and `ec_file_status`; operations call the shared
runtime once. The internal descriptor is not exposed as a stable external ABI.
Strict GCC/Clang and MSVC builds pass in CI.

## 41. Bilingual diagnostics

Missing module, invalid type, copy/aggregate/pointer/return restrictions,
invalid output pointer, invalid mode, read-only constant and invalid operation
have French/English messages and stable codes. Runtime statuses have equivalent
bilingual names. Native errors are mapped to portable statuses, not localized
platform text.

## 42. French reference programs

`examples/fr/fichiers_ressources.e`, `ajout_fichier.e` and
`interrogations_fichier.e` cover resource writing, append, existence and size.
The beginner `ecriture_fichier.e` remains valid. All are manifest-executed with
exact artifacts and C17 associations.

## 43. English reference programs

`examples/en/file_resources.e`, `file_append.e` and `file_queries.e` mirror the
French flows. The beginner `file_writing.e` remains unchanged semantically.
They execute in debug and release through the documentation runner.

## 44. Mixed-language reference programs

`examples/modular/mixed/file_resources/` has an English consumer of a French
module receiving `Pointer<Fichier>` and `Pointeur<long>`.
`examples/modular/mixed/file_resources_reverse/` has the reverse direction.
Both produce `Bonjour Easy C` (14 bytes) and print `14`; the resource remains
owned by the caller.

## 45. Traditional C17 references

`examples/reference/c17/file_resources/` contains basic, append, existence,
size and query programs; `examples/reference/c17/modular/file_resources/`
contains the modular equivalent. They demonstrate explicit acquisition, writes,
progress checks, error propagation, close and platform-specific metadata
queries. They do not reproduce the E registry.

## 46. Fault-injection tests

`file_runtime_faults.rs` covers open failure before native open, existing-byte
preservation, absent-target preservation, retry, path allocation/conversion
failure, partial writes, zero progress, write failure after progress, close
failure, registry reservation/growth/commit failure, metadata failure, size
overflow, stale generation, registry expansion, null/corrupt resources and
nonregular POSIX objects. Hooks exist only under `EC_FILE_TEST_FAULTS`.

## 47. Resource lifetime tests

Integration tests cover valid initialization, open, multiple writes, size,
close, repeated close, reopen, aliases, close-through-alias, access after
close, null output pointer parameters, read-mode rejection, missing targets,
append, empty files, UTF-8 paths and embedded NUL content. Compiler tests cover
copy/parameter/return/aggregate/nested-pointer rejection.

## 48. Registry failure tests

The harness forces reservation failure (no native open), growth failure (no
new file), commit failure (handle closed, active count zero) and generation
exhaustion (slot retired, new slot used). Active counts return to zero after
close. Debug leak reporting is tested separately from release behavior.

## 49. UTF-8 tests

Paths cover ASCII, accented French, Chinese, Arabic and emoji where supported;
content covers multibyte text, explicit LF/CRLF, empty content and embedded NUL.
Invalid UTF-8 and embedded-NUL paths are rejected by the runtime; E string
length is byte-explicit. No filename normalization is performed.

## 50. Filesystem artifact tests

Manifest artifacts verify exact bytes for beginner, advanced, append, query and
modular examples. Negative tests cover missing, wrong bytes, CRLF/newline drift,
changed UTF-8, nonempty empty files, unexpected absent-file presence, wrong
length and traversal. Artifact checking occurs before cleanup.

## 51. Large-file tests

A Unix sparse-file test checks a size above 2^31 bytes through `FileSize`
without physically writing the data. The fault harness simulates size overflow;
INT64_MAX-scale physical allocation is not required. The report distinguishes
real filesystem sizes from simulated boundaries.

## 52. Debug and release parity

Advanced success, failure, append, existence, size, empty/UTF-8 content and
repeated-close behavior are exercised in debug and release. Debug-only leak
diagnostics are intentional and tested to be absent in release. Public file
behavior is profile-independent; compiler assertions are not used as runtime
semantics.

## 53. Sanitizer results

`scripts/sanitizers.sh` translates and compiles both beginner and advanced file
programs with ASan/UBSan, runs them in dedicated directories and checks stdout
and file bytes. The script passes locally and on Linux/macOS CI. ASan/UBSan do
not prove absence of every resource or initialization defect.

## 54. Performance methodology

`scripts/file_resource_benchmark.py` translates fixed E workloads once,
compiles with `cc -std=c17 -O2`, and times five release executions, excluding
translation/compilation. Workloads: 1,000 beginner writes; 1,000 advanced
open/write/close cycles; 10,000 writes through one resource; 1,024 × 1 KiB
writes; 10,000 query/open/size/close cycles. Generated C and executable sizes
are recorded. Filesystem variability is kept separate from compiler timing.

## 55. Performance results

Local macOS results (median of five runs; outliers excluded from the headline):
beginner 1,000 writes ≈ 83.0 ms; advanced 1,000 open/write/close ≈ 112.3 ms;
10,000 writes through one resource ≈ 37.5 ms; 1 MiB in 1,024 writes ≈ 9.0 ms;
10,000 queries ≈ 390.0 ms. Generated C ≈ 55–60 KB; executable ≈ 34.7–35.0 KB.
The DO019 baseline binary was not rebuilt, so no causal before/after claim is
made; filesystem and process-start variance dominate small differences.

## 56. String ownership architecture

`STRING_OWNERSHIP_MODEL.md` preserves the immutable UTF-8 `texte`/`string`
value, adopts a future hybrid of immutable values, explicitly owned dynamic
storage and bounded borrowed views, and rejects automatic GC, reference counting,
implicit move/destruction and general lifetime annotations. No public owned or
view type is implemented in DO020.

## 57. Borrowed-view research

Views have pointer/length and a source-lifetime constraint; they do not own or
release backing storage. Copying a view copies a borrow; a view must not outlive
its storage. Substring/index boundaries, UTF-8 validity and ownership transfer
remain unresolved. DO020 implements none of these as public syntax.

## 58. Future file-reading contract

The design compares caller buffers, owned strings, borrowed views, chunks and
whole-file reading. It must cover empty files, EOF versus zero-byte reads,
invalid UTF-8, partial reads, allocation failure, large files, embedded NULs,
maximum sizes and release. A bounded caller-provided buffer is the recommended
first subset. No reading API is implemented.

## 59. Future standard-input contract

Console input remains separate from file reading. Line/bounded/numeric input,
interactive versus redirected input, EOF, empty input, invalid UTF-8, conversion
failure, Windows console encoding and POSIX terminal behavior remain open.
`lire`/`read` must not be reused for console input without approval.

## 60. Deferred feature register

Deferred: `FichierLire`/`FileRead`, `FileEnd`/`FichierFin`, `lire`/`read`,
standard input, dynamic owned strings, public views, concatenation/formatting,
binary APIs, seeking, locking, atomic replacement, durability sync, deletion,
renaming, directory management, general FFI/enums/generics, packages, automatic
ownership transfer/GC and OOP.

## 61. Security boundaries

Runtime paths follow OS permissions. There is no sandbox, project-root
confinement, allow-list, symlink protection, TOCTOU protection, atomic replace
or durability promise. Existence is not a reservation. Resource descriptors do
not expose native handles. Documentation containment is not runtime sandboxing.

## 62. Backward compatibility

Beginner `ecrire`/`write` behavior is preserved: boolean, create/truncate,
exact UTF-8 bytes, no implicit newline, empty content, checked close and
recoverable false failures. Existing memory/collection/modular semantics and
diagnostics remain. The old advanced file proposal names are now implemented for
the approved subset; reading/input names remain reserved.

## 63. Local quality-gate evidence

```text
cargo fmt --all -- --check                              PASS
cargo clippy --workspace --all-targets -- -D warnings   PASS
cargo test --workspace                                  627 tests PASS
cargo build --workspace                                 PASS
bash scripts/sanitizers.sh                              PASS
```

Local platform: macOS. C17 references and documentation artifacts also pass.

## 64. Exact-commit CI evidence

| Gate | Commit | Run | Result |
|---|---|---|---|
| A initial | `5a153fe` | `49085077948` | failed Windows documentation test |
| A corrected | `c0b7e59` | `49085341375` | green Ubuntu/macOS/Windows |
| B | `7a64bc0` | `49085554462` | green Ubuntu/macOS/Windows |
| C–G initial | `f6bdeb4` | `49085872678` | failed Ubuntu harness `symlink` declaration |
| C–G corrected | `4247c4f` | `49086231013` | green Ubuntu/macOS/Windows |
| Report | `f71615f` | `49086596393` | green Ubuntu/macOS/Windows |
| Final evidence | evidence commit | evidence run | recorded in external delivery message |

The A failure was a test-root canonicalization issue; the C–G failure was a
strict-C17 POSIX feature-macro issue. Both corrections are normal new commits,
not force-pushes or amended history.

## 65. Failed attempts and corrections

- A Windows negative test passed a non-canonical root; canonical paths use a
  verbatim prefix, so containment rejected valid docs. Corrected by
  canonicalizing once inside `validate_example`.
- C–G Ubuntu strict C17 hid the `symlink` declaration. Corrected by defining
  `_POSIX_C_SOURCE 200809L` before harness includes.
- Earlier local cycles included the open-fault harness compile fixes, NUL-path
  test construction, C17 `current_dir` field usage, clippy unused import and
  expected-diagnostic updates; these are recorded in the DO019/DO020 audit
  history and were resolved before gate publication.

## 66. Test-count reconciliation

| Suite | Tests |
|---|---:|
| Baseline workspace | 610 |
| Added documentation tests | +5 |
| Added semantic tests (metadata + resource ownership/modes/statuses) | +4 |
| Added advanced resource integration tests | +8 |
| **Final workspace** | **627** |

Final detail: 38 CLI integration, 11 CLI unit, 8 modular audit, 1 C17 reference
test (16 reference programs), 10 documentation tests, 1 ELib runtime, 2 file
module, 5 beginner file-writing, 8 advanced file-resource, 1 file-runtime fault,
1 collection fault, 1 extended-memory fault, 2 memory module, 1 memory-runtime
fault, 1 linked-list fault, 134 native execution, 42 codegen unit, 12 diagnostics
unit, 80 lexer unit, 5 lexer parity, 50 parser unit, 9 parser parity, 194
semantic unit and 10 type-table unit. Documentation entries: 24. Native count
remains 134; advanced file tests are separate integration/fault tests.

## 67. Changed source surfaces

Primary surfaces: `compiler/types`, `compiler/semantic/{file.rs,analyzer.rs,
hir.rs,messages.rs,symbols.rs,tests.rs,elib_metadata.rs}`, `compiler/codegen/
{lib.rs,runtime.rs}`, `compiler/cli/tests/*`, `elib/file/*`,
`scripts/{sanitizers.sh,file_resource_benchmark.py}`, documentation architecture/
ADRs/specs/status, 24-entry manifest, French/English/mixed/C17 examples and
`tests/native/sanitizer_file_resources.e`.

## 68. Architecture decision records

ADR-082 audit corrections; ADR-083 opaque resource model; ADR-084 generation
identity; ADR-085 restricted ownership; ADR-086 modes; ADR-087 statuses;
ADR-088 shared runtime; ADR-089 partial progress; ADR-090 existence/size;
ADR-091 hybrid string direction; ADR-092 deferred reading/input. ADR-079/080/081
are superseded/refined accordingly.

## 69. Known limitations

No general borrow checker; resource lifetime patterns outside the approved subset
are conservatively rejected. No sandbox/atomic replace/durability/locking/TOCTOU
protection. Windows directory-open/size behavior can differ from POSIX. Mode
variables are conservatively rejected at `FileOpen`. Artifact checks are
point-in-time. Performance comparisons are workload-specific and not causal.
Native handles are not exposed as a stable ABI or FFI surface.

## 70. Open owner decisions

Approval/confirmation of the frozen exact signatures and status vocabulary;
public reading result ownership; `FileEnd`/EOF semantics; standard-input
vocabulary and buffering; owned-string/view type names and release syntax;
UTF-8 validity policy for owned text; maximum file/string sizes; resource
pointer escaping beyond the conservative subset; FFI exposure; Windows long-path
policy; atomicity/durability requirements.

## 71. Final acceptance checklist

- [x] Six DO019 audit findings resolved with evidence.
- [x] Documentation markers bidirectional; paths contained; artifacts verified.
- [x] Open failure occurs before native open.
- [x] Focused API contract documented and implemented.
- [x] Opaque resources, generation identities and explicit initialization.
- [x] Copying/ownership duplication rejected.
- [x] Typed modes/statuses implemented and validated.
- [x] Advanced write reports partial progress.
- [x] Close resets; repeated valid close safe.
- [x] Existence/size explicit and checked 64-bit.
- [x] Beginner/advanced share one runtime.
- [x] French/English/mixed/C17 references execute.
- [x] String ownership foundations documented.
- [x] Public reading/standard input deferred.
- [x] Existing functionality preserved.
- [x] Local quality gates pass.
- [x] Ubuntu/macOS/Windows exact-commit CI green for the implementation head.
- [x] 72-section report complete.
- [x] No merge, tag, release or force-push.

## 72. Independent review request

DO020 is submitted for independent architectural and implementation review. The
review should focus on generation/registry atomicity, output-parameter rules,
resource lifetime/alias boundaries, Windows sharing/append semantics, status
mapping and the exact public contract. No merge, tag, release or publication has
been performed. DO021 must not begin automatically.


## DO020-R1 — DO021 ratification and invariant correction

Development Order 021 ratified the exact DO020 file API: the six English and
six French advanced signatures, restricted resource/mode/status types, status
equality/inequality and typed output-address rules. The original DO020
implementation preceded explicit focused ratification; DO021 records this
history without rewriting it.

DO021 also corrects subsequent audit findings: corrupted/stale resource
descriptors are controlled fatal diagnostics rather than ordinary unsupported
operations; reset descriptors use one authoritative validator; parenthesized
member/index output addresses are rejected; native write progress is checked
against requested/remaining bytes; close-failure accounting distinguishes
resolved closure from unresolved native ownership; Windows existence follows
the resolved target with directory support; and DO019/DO020 benchmark baselines
were reconstructed under `target/do021-bench` without worktrees. Details are in
`docs/development/DO021_AUDIT_DISPOSITIONS.md`.
