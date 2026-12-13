# DO019 — File Operations and Audit Hardening

**Technical report · E Language / EC (Easy C)**

## 1. Report identity

| Item | Value |
|---|---|
| Development Order | DO019 |
| Branch | `feature/do019-file-operations` |
| Exact baseline | `e8d6db26be23687e2b156c58ccc4fe8c13772f78` |
| Baseline state | DO018 report head; 589 workspace tests and 134 native tests green |
| Implementation head | `03f311e` (this report precedes the report/evidence commits) |
| Report status | Final technical report for independent review |
| Release action | None: no merge, tag, publication or force-push |

This report is the authoritative DO019 delivery record. It separates the six
DO018 audit corrections, the hardened metadata/documentation foundation, the
implemented path-writing subset and the advanced file operations that remain
proposals. It also records every gate commit, CI run, local red/green cycle and
the exact evidence needed for independent review.

## 2. Executive summary

DO019 resolves the six findings from the DO018 audit, hardens ELib metadata to
schema v2, makes executable documentation manifest-owned and adds the first
approved file operation to E Language. The implemented operation is:

```c
ecrire(chemin, contenu) -> boolean   /* @lang fr; #inclure<fichier.eh> */
write(path, content) -> boolean      /* @lang en; #include<file.eh>    */
```

It creates or truncates the target, writes the exact UTF-8 byte length without
an implicit newline, accepts empty content, loops over partial writes, checks
close, rejects invalid UTF-8/embedded-NUL paths and returns `false` for
recoverable filesystem failures. One shared native implementation serves POSIX
and Windows; the runtime is emitted only when `elib.file` is imported.

The delivery includes canonical file metadata, bilingual headers, generated
contract constants, parser/semantic/codegen integration, French, English, mixed,
reverse and C17 references, deterministic fault injection, sanitizer coverage
and 608 passing workspace tests (134 native execution tests plus 5 dedicated
file-writing integration tests). Advanced file handles, reading, modes and
typed statuses are not implemented and are not frozen.

## 3. Scope and non-goals

In scope:

- Reproduction, disposition and regression evidence for the six DO018 findings.
- ELib metadata schema v2 and strict executable-documentation validation.
- Canonical `elib.file` module, headers, metadata and runtime capability.
- Bilingual boolean path writing with deterministic failure behavior.
- Shared native file runtime and internal fault hooks.
- French/English/mixed/reverse/C17 references and documentation entries.
- Status, roadmap, changelog, specification and ADR updates.

Out of scope and deliberately not implemented:

- `File`/`Fichier` as a language type or `TypeKind`.
- `FileOpen`, `FileClose`, `FileWrite`, `FileExists`, `FileSize`, `FileRead`,
  `FileEnd`, append mode or typed file modes.
- Path-based reading (`lire`/`read`), standard input and dynamic strings.
- FFI, packages, atomic replacement, durability synchronization, locking,
  directory management, deletion or renaming.
- Any merge, tag, release, force-push, extra worktree or duplicate project
  directory.

## 4. Baseline and branch provenance

The branch was created from the exact DO018 baseline:

```text
e8d6db26be23687e2b156c58ccc4fe8c13772f78
```

The feature history is intentionally linear and additive:

| Commit | Gate | Purpose |
|---|---|---|
| `c74be0b` | A | Six DO018 audit corrections and foundation hardening |
| `1493abf` | B | `elib.file` metadata, headers, architecture and decision package |
| `9d91d13` | C | Shared native file runtime and deterministic fault tests |
| `03f311e` | D | Parser/semantic/codegen path writing, references, docs and tests |
| report commit | Report | This report and status reconciliation |
| evidence commit | Final | Recorded report CI and final evidence |

No commit was amended after publication, no history was rewritten and no gate
was declared complete before its exact commit had a green tri-platform run.

## 5. Requirement traceability

| Requirement | Implementation | Evidence |
|---|---|---|
| Resolve six DO018 findings | Audit disposition document and code/docs changes | §6–§12, `DO019_AUDIT_DISPOSITIONS.md` |
| Metadata schema hardening | Schema v2, required/typed fields, duplicate rejection | §13–§14, semantic tests |
| Authoritative documentation | Manifest, `verified-example` markers, strict runner | §15–§16, 3 documentation tests |
| `elib.file` integration | Metadata, headers, generated constants, resolver | §21–§23, 2 module tests |
| `ecrire`/`write` path writing | Parser → semantic → HIR → codegen → runtime | §24–§35 |
| Create-or-truncate, length-aware UTF-8 | POSIX/Windows runtime | §25–§29 |
| Partial writes and checked close | Progress loop and close checks | §30–§31 |
| No implicit newline, empty content valid | Exact-length writes, open/truncate path | §25–§26 |
| Runtime capability selection | `uses_file` emission and dependency selection | §32 |
| Bilingual/mixed/reverse references | Six E projects plus C17 references | §37–§41 |
| Deterministic failure tests | Internal fault hooks and harness | §44 |
| Sanitizer coverage | File program in `scripts/sanitizers.sh` | §45 |
| Advanced APIs deferred | Proposal docs and tests rejecting them | §48–§53 |
| 67-section report | This document | §1–§67 |

## 6. Audit findings overview

DO018 was accepted with six findings. Each finding received a reproduction or a
documented disposition before file functionality was implemented:

| # | Finding | Disposition |
|---:|---|---|
| 1 | Duplicate metadata fields | Corrected by schema v2 duplicate rejection |
| 2 | Documentation drift | Corrected by manifest-owned executable examples |
| 3 | Required/typed metadata | Corrected by explicit arguments/contracts |
| 4 | Collection effect coverage | Investigated; no new runtime defect reproduced |
| 5 | Heap-initialization research claims | Corrected limitations and evidence text |
| 6 | Performance causality | Corrected to non-causal measured comparison |

The detailed reproduction commands and before/after evidence are recorded in
`docs/development/DO019_AUDIT_DISPOSITIONS.md` and summarized below.

## 7. Finding 1 — duplicate metadata fields

The old metadata parser could accept duplicate singleton or export fields
because deserialization retained a value without checking whether the key had
already appeared. Schema v2 now parses the TOML source structurally and rejects:

- duplicate `[module]`, `[headers]`, `[types]` singleton fields;
- duplicate fields inside one export;
- duplicate export operation/canonical identities;
- duplicate module canonical identities across the registry.

Regression evidence is provided by schema-v2 unit tests that construct malformed
metadata and assert a diagnostic rather than silent acceptance. This is a
metadata-authoring failure, not a user-program runtime failure.

## 8. Finding 2 — documentation drift

The previous documentation duplicated complete programs that could drift from
the executable examples. DO019 makes the manifest authoritative:

- each documented complete program has a stable `id` and a
  `<!-- verified-example: id -->` marker;
- the runner verifies the marker, source mode, root file, supporting files,
  expected stdout/error, C17 reference and profile list;
- complete programs are not duplicated in prose when a manifest entry exists;
- malformed/unknown markers and manifest rows are rejected.

The 14 manifest entries cover the existing collection/memory examples plus six
new file-writing examples. All run in their declared profiles.

## 9. Finding 3 — required and typed metadata

Every export now requires an explicit `arguments` array, an explicit
`return_contract`, a canonical operation, a category, an implementation and a
runtime capability list. Arity is checked semantically, not inferred from a
human-readable description. `elib.memory`, `elib.collection` and `elib.file`
are migrated to this schema.

This prevents a future export from silently acquiring the wrong argument count
or a vague `boolean`/`void` contract. It also gives code generation and tests one
machine-readable source of truth.

## 10. Finding 4 — collection effect coverage

The audit asked whether collection invalidation (`E-T0075`) missed reachable
mutation forms. DO019 extended the matrix and tests across:

- direct append/resize/free in an assignment RHS;
- recursive and cross-module function effects;
- aliases and pointer-based collection mutation;
- nested lvalues and indexed assignment targets;
- initializer expressions;
- short-circuit logical expressions.

No new runtime defect was reproduced beyond the accepted conservative cases.
Safe target-index mutation and earlier-argument value evaluation remain accepted
where the language evaluation order makes them valid. The result is a coverage
extension, not a runtime semantic rewrite.

## 11. Finding 5 — heap-initialization research claims

The DO018 heap-initialization investigation overclaimed what its prototype
measured. DO019 corrects the limitations:

- heap storage remains uninitialized and untracked;
- 1,000-element timings are below the measurement resolution;
- benchmark ranges are capped and include allocation/cleanup;
- no production static/bitmap/range/hybrid/debug-only policy is approved.

The correction is documented in `HEAP_INITIALIZATION_TRACKING.md` and the ADR
record. No production initialization-tracking behavior was added.

## 12. Finding 6 — performance causality

The DO017/DO018 comparison did not establish that translation changes caused the
observed build differences. A controlled comparison now separates:

- generated-C size (+146 bytes for the tested corpus);
- translation time difference (about 1.7–1.9%, within noise);
- native compiler/build variance, which dominates wall-clock differences.

The correction explicitly labels the result non-causal. The comparison
methodology and raw measurements are in
`docs/development/DO019_PERFORMANCE_COMPARISON.md`.

## 13. Metadata schema v2

Schema v2 has three goals: complete declarations, typed contracts and canonical
identity. Mandatory module fields include schema version, canonical name,
version, kind and runtime requirements. Mandatory export fields include
operation, canonical name, bilingual names, type-argument count, argument
contracts, value-argument count, return contract, category, implementation,
status and runtime capabilities.

The parser validates the grammar before constructing Rust structs. Generated
constants are produced by `compiler/semantic/build.rs` and consumed by semantic
resolution and tests, so metadata cannot diverge from the compiled contract.

## 14. Canonical identity and duplicate rejection

Canonical identities are exact boundaries:

- modules: `elib.<module>`;
- exports: `elib.<module>.<operation>`;
- file type proposal: `elib.file.file-resource`.

Schema v2 rejects duplicate module canonical names, duplicate export canonical
names and duplicate export operation names within a module. It also validates
that the generated `ElibModuleSpec` and `MemoryExportSpec`/`ElibExportSpec`
values match the parsed TOMLs. The metadata test asserts three modules, fourteen
exports, seven memory exports and six collection exports.

## 15. Documentation manifest

`tests/documentation/examples.tsv` has eleven columns:

```text
id  documentation  classification  mode  root  files  stdout  error  c17
c17_reason  profiles
```

The runner validates the header, unique IDs, known classifications
(`runnable`, `multi-file`), bilingual modes, root/file containment, expected
output/error, C17 reference existence and debug/release profile declarations.
Malformed rows are rejected in a dedicated negative test.

## 16. Executable documentation markers

Documentation files declare which examples they own:

```html
<!-- verified-example: file-fr -->
```

The runner checks that every manifest entry has a marker in its declared
documentation file and that every marker resolves to a manifest entry. This
keeps the prose and executable source synchronized without duplicating complete
programs. The file library and modular programming documents now carry their
file-writing markers.

## 17. Collection effect matrix

The DO019 matrix records, for each expression form, whether it can mutate a
collection descriptor or backing store. The implementation remains conservative:
unknown external/declaration-only calls are treated as potentially releasing
heap and mutating pointer targets. This avoids false negatives at the cost of
rejecting some safe programs.

The regression suite covers direct, recursive and cross-module calls, aliases,
nested lvalues/indexes, initializers and short-circuit expressions. Accepted
safe cases are documented so future tightening does not silently change them.

## 18. Heap research disposition

The heap-initialization document now states what was measured and what was not.
The prototype is not a production design, does not change allocation semantics
and does not claim to initialize heap memory. The only defensible conclusion is
that a bounded subset can be instrumented experimentally; production policy
remains an open owner decision.

## 19. Performance methodology

The controlled comparison uses the same source corpus, compiler flags,
translation driver and machine, alternating the DO017 and DO018-generated C.
It records translation wall time, generated-C size and native build time
separately. Multiple repetitions and noise bounds are reported. The methodology
does not attribute native-compiler variance to the E front end.

## 20. Performance results

The measured translation delta is approximately 1.7–1.9%, inside run-to-run
noise. Generated C increased by 146 bytes for the tested corpus. Native build
time varied more than the translation delta and is attributed to the native
compiler/toolchain, not to a reproducible E translation regression. No
performance optimization is claimed or required by DO019.

## 21. File library architecture

`elib.file` is a specialized native module with one shared implementation and
explicit runtime capability. It follows the same registry rules as
`elib.memory` and `elib.collection`: authoritative metadata, generated
constants, bilingual headers, standard-module resolution and a validated
operation contract.

The module currently exposes exactly one implemented operation, `write`. All
other names are documented as reserved proposals only.

## 22. Canonical module and headers

| Item | Value |
|---|---|
| Canonical module | `elib.file` |
| French header | `fichier.eh` |
| English header | `file.eh` |
| French type proposal | `Fichier` |
| English type proposal | `File` |
| Runtime capability | `file` |

Headers are documentation and import identity only; they contain no `#define`
or C includes. Header-language mismatches produce `E-S0011`. Standard headers
resolve only through the validated registry, not by filesystem guessing.

## 23. File metadata and registry integration

`elib/file/module.toml` declares schema 2, the canonical module, version
`0.1.0-draft`, `specialized-native` kind, native-runtime requirement, shared
implementation, bilingual headers/type names and the single `write` export:

```toml
operation = "write"
canonical = "elib.file.write"
french = "ecrire"
english = "write"
arguments = ["string", "string"]
return_contract = "boolean"
runtime = ["file"]
```

The semantic validator checks the same `(string, string) -> boolean` contract.
Adding an advanced export requires a matching semantic contract and owner
approval; it cannot be smuggled in through metadata alone.

## 24. Path-writing contract

`ecrire`/`write` are ordinary typed calls, not console statements. They require
an explicit `fichier.eh`/`file.eh` import. Calling them without the import
produces `E-T0076`; using the wrong language header produces `E-S0011`; using
the wrong language name produces an ordinary unresolved-name diagnostic.

The result is `boolean`: `true` only when the open, all writes and close succeed;
`false` for recoverable expected filesystem failures. The API does not expose a
cause, errno, partial byte count or errno-like status. That limitation is
deliberate and recorded for the advanced error-contract decision.

## 25. Create/truncate and empty content

The runtime opens with create-or-truncate semantics (`O_CREAT | O_TRUNC` on
POSIX, `CREATE_ALWAYS` on Windows). Existing content is discarded even when the
new content is empty. Empty content still opens and closes the file, producing a
zero-byte file. No newline or other byte is added implicitly.

A successful write of `"abc"` produces exactly three bytes. A successful write
of `""` produces zero bytes. If open/truncate fails, the previous file is left
as the operating system left it; no rollback is promised.

## 26. UTF-8 length and no implicit newline

The runtime receives `ec_string` values with explicit byte length and writes
that length, not a NUL-terminated length. This preserves embedded UTF-8
multibyte sequences and avoids accidental truncation at an interior NUL. The
path is separately validated as UTF-8 and rejected if it contains an embedded
NUL.

Content is not normalized, re-encoded or newline-translated. POSIX writes the
UTF-8 bytes directly. Windows writes the same UTF-8 bytes through a native
handle; path conversion uses wide characters, but file content remains UTF-8.

## 27. Path policy and validation

Paths resolve against the application's current working directory. There is no
compile-time project-root containment for runtime paths and no sandbox. Absolute
paths are passed to the operating system. POSIX uses the UTF-8 bytes; Windows
converts with `MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS)`.

The runtime rejects an empty path, an embedded NUL, malformed UTF-8 and an
unrepresentable Windows path. It does not normalize separators, resolve
symlinks, prevent traversal or guarantee that a path still refers to the same
object between validation and open. Those are operating-system/filesystem
concerns for this subset.

## 28. POSIX runtime

The POSIX implementation:

1. validates the path and copies it into a temporary NUL-terminated buffer;
2. opens with `O_WRONLY | O_CREAT | O_TRUNC`, mode `0666`;
3. writes in bounded chunks, retrying only on `EINTR`;
4. stops on negative/zero progress and records failure;
5. closes the descriptor and treats a close failure as overall failure;
6. returns `true` only if every step succeeded.

The temporary path buffer is freed on all paths. No global state is used outside
the test-only fault hooks.

## 29. Windows runtime

The Windows implementation converts the validated UTF-8 path to a wide string
with `MultiByteToWideChar`, opens with `CreateFileW(... CREATE_ALWAYS ...)`,
writes bounded chunks with `WriteFile`, checks zero progress and `CloseHandle`,
and returns the same boolean contract. Path conversion/allocation failures
return `false` without opening a file.

The implementation is compiled in the Windows CI job. The C17 test harness also
defines `_CRT_SECURE_NO_WARNINGS` for its own `fopen`/`snprintf` usage so strict
MSVC `/W4 /WX` remains meaningful for the runtime under test.

## 30. Partial writes

Both platforms loop until the full content length is written. Each iteration
uses the remaining length and a bounded chunk. A negative result is fatal unless
it is an interrupted POSIX call; zero progress is fatal to avoid an infinite
loop. The completed prefix may remain on disk when a later write fails.

The deterministic harness forces two-byte chunks and verifies that `"abcdef"`
still becomes six bytes, then forces a failure after three bytes and verifies
that the file contains exactly `"abc"` and the operation returns `false`.

## 31. Close and recoverable failure contract

Open failure, allocation failure, write failure, zero progress and close failure
all return `false`. Close failure is never masked by an earlier successful
write. A failed open creates no file (except for operating-system side effects
outside the runtime's control). The operation is not transactional: a partial
file may remain after a mid-write failure.

No fatal runtime diagnostic is used for expected filesystem failures. This keeps
missing files, permissions and disk errors recoverable in normal E control flow.

## 32. Runtime capability selection

Code generation inspects the program's HIR modules. If `elib.file` is present,
it emits the shared file runtime and adds `string.h`; otherwise it does not
emit the file functions. A program importing `file.eh` but not calling `write`
still receives the runtime because the module import is the capability
declaration. Programs importing only memory/collection do not receive file code.

The ELib runtime test verifies:
- file-only programs contain `ec_file_write_text`;
- memory+file programs contain both runtimes exactly once;
- all three modules contain each runtime exactly once and no duplicate symbols.

## 33. Parser changes

`ecrire`/`write` remain reserved `TokenKind::Write` tokens. The parser now:

- accepts a write statement as an expression statement;
- accepts a write call in expression position (conditions, initializers,
  arguments and returns);
- requires `(` after the keyword and reports a normal syntax diagnostic
  otherwise;
- no longer emits the old unsupported-feature `E-P0109`.

`lire`/`read` remain explicitly unsupported with `E-P0104`. Parser tests cover
both language spellings, expression-position use and the read rejection.

## 34. Semantic analysis

The analyzer tracks `file_module` per source module, set only by a successful
standard `fichier.eh`/`file.eh` import. In a file-importing module, a write call
must have exactly two arguments, each coercible to `string`; the result type is
`boolean`. Argument-order evaluation is preserved.

Diagnostics:

- missing file import: `E-T0076` (bilingual);
- wrong header language: `E-S0011` (bilingual);
- wrong argument count: `E-T0005`;
- wrong argument type: `E-T0002`;
- ignored boolean result: the existing ignored-value diagnostic `E-T0053`.

The new HIR node is `HirExprKind::FileWritePath { path, content }`. Effect
analysis visits both children so collection/memory invalidation rules still
apply to expressions inside file calls.

## 35. HIR and code generation

The backend lowers `FileWritePath` to:

```c
ec_file_write_text(path, content, "source.e", line)
```

Both operands are lowered and spilled before the call, preserving evaluation
order and avoiding temporary lifetime surprises. The call returns `int`, which
maps to the E `boolean`. Source file/line metadata is available to the runtime
signature for future diagnostics; the current path helper does not print them.

The generated C remains one translation unit and uses the same `ec_string`
representation as display and collection code.

## 36. Generated C17 inspection

A representative English program generates readable C containing one file
runtime block, one `ec_file_write_text` call and no collection/memory runtime.
The generated code includes `string.h`, the checked runtime preamble and the
standard headers required by the fixed-width/format contracts. The runtime
function is `static inline` on GCC/Clang and external-linkage on MSVC to avoid
unreferenced-static warnings.

The generated C compiles with `-std=c17 -Wall -Wextra -Werror -pedantic
-ffp-contract=off -O2` under clang and GCC, and with MSVC `/std:c17 /W4 /WX`.

## 37. French reference

`examples/fr/ecriture_fichier.e` imports `fichier.eh`, writes
`rapport.txt` with `"Bonjour le monde !\n"`, prints `Fichier enregistre.` on
success and returns 1 with `Erreur d'ecriture.` on failure. The executable
documentation entry `file-fr` runs it in debug and release and checks the exact
stdout and file bytes.

## 38. English reference

`examples/en/file_writing.e` is the exact English counterpart, writing
`report.txt` with `"Hello, World!\n"`. It prints `File saved.` and returns 1 with
`Unable to write the file.` on failure. The `file-en` manifest entry runs it in
debug and release.

## 39. Mixed-language modular reference

`examples/modular/mixed/student_report/` contains an English `main.e` that
imports a French `rapport.eh`/`rapport.e` module. The French module owns the file
call and exposes `enregistrerRapport(texte, texte) -> booleen`; the English
caller uses the French export name without translation. The test writes
`students.txt` and prints `Report saved.`.

## 40. Reverse-language modular reference

`examples/modular/mixed/student_report_reverse/` contains a French `principal.e`
that imports an English `report.eh`/`report.e` module and calls `saveReport`. It
writes `etudiants.txt` and prints `Rapport enregistre.`. This proves the module
boundary is independent of the root language.

## 41. Modular C17 reference

`examples/reference/c17/modular/student_report/` provides `report.h`,
`report.c` and `main.c`. It creates/truncates `students.txt`, writes the exact
content length, checks `fwrite`/`ferror`/`fclose` and prints `Report saved.`.
The C17 reference harness compiles it with strict flags and runs it in a
dedicated temporary directory.

## 42. Documentation integration

`docs/architecture/FILE_LIBRARY.md` documents the module, implemented API,
separated console output, vocabulary status matrix, native mapping and security
boundary. `docs/development/MODULAR_PROGRAMMING.md` documents the four modular
file projects. Both carry `verified-example` markers. The manifest runner
executes the examples and verifies output, not just compilation.

## 43. Native integration tests

`compiler/cli/tests/file_writing.rs` adds five tests:

1. French and English programs produce matching specified bytes.
2. Existing files are truncated; empty content produces zero bytes; no newline
   is added.
3. UTF-8 paths and content (`café 文件.txt`, `héllo 😀`) survive exactly.
4. Missing parent directories and POSIX read-only directories return `false`
   without creating the target; the program remains recoverable.
5. Relative paths use the application working directory, absolute paths work,
   and debug/release profiles produce the same bytes.

The tests use dedicated temporary directories and clean them up.

## 44. Deterministic runtime fault tests

`compiler/cli/tests/file_runtime_faults.rs` compiles a generated file program
with `EC_FILE_TEST_FAULTS=1` and includes a C harness that calls the runtime
directly. It covers:

- basic create/write;
- truncation;
- empty content;
- UTF-8 content length;
- forced two-byte partial writes;
- failure after three bytes (partial file remains);
- zero progress;
- close failure;
- open failure;
- path-allocation failure;
- embedded-NUL path rejection;
- invalid UTF-8 path rejection.

The hooks are compiled only under the test macro. Production code has no
environment-variable fault switch.

## 45. Sanitizer coverage

`tests/native/sanitizer_file.e` imports `file.eh`, writes
`sanitizer-output.txt` and prints `file ok`. `scripts/sanitizers.sh` translates,
compiles with ASan/UBSan, runs in a dedicated directory, checks stdout and checks
the file content. The full sanitizer script passes locally and in CI on Linux
and macOS.

## 46. Debug/release parity

The file-writing integration test runs the same relative/absolute path program
with `--debug` and `--release`, comparing exit status, stdout and file bytes.
The implementation has no profile-dependent file behavior. Debug checks and
release checks use the same native runtime and the same boolean contract.

## 47. Failure matrix

| Condition | Result | File state |
|---|---|---|
| Valid path/content | `true` | exact bytes |
| Existing file, shorter content | `true` | truncated to new length |
| Empty content | `true` | zero bytes |
| Missing parent directory | `false` | no target created |
| Permission denied | `false` | no new target |
| Partial native write | `false` | completed prefix may remain |
| Zero write progress | `false` | completed prefix may remain |
| Close failure | `false` | bytes may be present but success is not claimed |
| Invalid UTF-8 path | `false` | no file opened |
| Embedded NUL path | `false` | no file opened |
| Path allocation failure | `false` | no file opened |
| Missing `file.eh` import | compile error `E-T0076` | no program |

## 48. Opaque file resource proposal

`docs/architecture/FILE_RESOURCE_MODEL.md` proposes an opaque descriptor with a
generation identity, registry slot, mode and state. Native handles stay in a
separate registry and are never exposed in E source or public ABI. The proposal
rejects copying, aggregate storage, memory copy/fill, unapproved returns and
lifetime escapes. It proposes reset descriptors and repeated-close no-op
semantics, but does not implement or freeze them.

## 49. File modes proposal

`ModeLecture`/`ReadMode`, `ModeEcriture`/`WriteMode` and
`ModeAjout`/`AppendMode` are proposed typed constants, not global keywords or a
general enum. No values or ABI are frozen. Integer-to-mode conversion and user
construction are not approved.

## 50. File error contract proposal

`docs/architecture/FILE_ERROR_CONTRACT_PROPOSAL.md` compares:

- boolean plus explicit error output;
- a typed status return;
- resource-scoped status query.

The recommendation is a restricted typed status plus explicit progress where
partial writes matter. A global unqualified last-error is rejected as unsafe
without strong threading/reentrancy rules. The implemented path helper remains
boolean and does not adopt any proposal.

## 51. Standard input proposal

`docs/architecture/STANDARD_INPUT_PROPOSAL.md` records that standard input is
not implemented. It lists the required decisions: line/bounded/numeric input,
EOF versus empty input, invalid UTF-8, numeric conversion, interactive versus
redirected input, maximum size and console encoding. Reusing `lire`/`read` for
console input is not authorized; a bounded caller-provided buffer is the least
risky initial subset.

## 52. String ownership proposal

`docs/architecture/STRING_OWNERSHIP_PROPOSAL.md` compares owned strings, views,
caller buffers and a hybrid model. It records that the current `texte`/`string`
is immutable UTF-8 with explicit byte length and static-literal lifetime; there
is no mutable/owned dynamic string, concatenation, formatting or automatic
garbage collection. No ownership model is authorized by DO019.

## 53. Deferred API register

The following names are documented as reserved/pending, not implemented:

```text
Fichier / File
FichierOuvrir / FileOpen
FichierFermer / FileClose
FichierLire / FileRead
FichierEcrire / FileWrite
FichierExiste / FileExists
FichierTaille / FileSize
FichierFin / FileEnd
ModeLecture / ReadMode
ModeEcriture / WriteMode
ModeAjout / AppendMode
lire / read
```

Tests assert that `File` is still an unknown type and that `FileOpen`/`FileRead`
are unresolved names. This prevents proposal text from being mistaken for a
frozen public API.

## 54. Security boundary

Runtime file access follows operating-system permissions. There is no sandbox,
project-root containment, capability list or path allow-list for file
operations. Compile-time containment applies only to source/header imports.

No atomic replacement, durability `fsync`, locking, symlink resolution, TOCTOU
protection, directory management, deletion or renaming is provided. Callers
must treat paths as untrusted operating-system inputs. The runtime rejects
malformed paths early but does not claim to make filesystem access safe against
concurrent modification.

## 55. Backward compatibility

Existing `afficher`/`display`, memory, collection, modular and null semantics
are unchanged. Programs that do not import `file.eh`/`fichier.eh` do not receive
the file runtime. The old parser rejection `E-P0109` is retired for
`ecrire`/`write`; this is an intentional source-compatibility extension, not a
silent reinterpretation of console output.

The baseline suite grew from 589 to 608 tests. No existing test was weakened;
the CLI file-writing test was updated from expecting rejection to expecting the
implemented module requirement, and parser/semantic expectations were updated
for the new operation.

## 56. Quality gates

| Gate | Result |
|---|---|
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS |
| `cargo test --workspace` | 608 passed, 0 failed |
| `cargo build --workspace` | PASS |
| `scripts/sanitizers.sh` | PASS |
| C17 references (strict) | PASS |
| Documentation examples (14) | PASS |
| Tri-platform CI | Gates A–D green (see §57–§60) |

Local evidence was produced on macOS with the project toolchain. CI covers
Ubuntu, macOS and Windows independently.

## 57. Gate A evidence

Commit `c74be0b` — six DO018 audit corrections and foundation hardening.

Run `49063389507`:

- Ubuntu: success
- macOS: success
- Windows: success

Evidence includes `DO019_AUDIT_DISPOSITIONS.md`,
`DO019_PERFORMANCE_COMPARISON.md`, ADR-074/075/076, metadata schema v2,
documentation manifest hardening and the collection effect matrix.

## 58. Gate B evidence

Commit `1493abf` — `elib.file` metadata, headers, architecture and decision
package.

Run `49065184856`:

- Ubuntu: success
- macOS: success
- Windows: success

Evidence includes `elib/file/module.toml`, `fichier.eh`, `file.eh`, generated
`FILE_*` constants, `StandardModule::File`, `E-S0011`, two module contract
tests, ADR-077–081 and the file/input/string proposals.

## 59. Gate C evidence

Commit `9d91d13` — shared native file runtime and deterministic fault tests.

Run `49065327393`:

- Ubuntu: success
- macOS: success
- Windows: success

Evidence includes the POSIX/Windows runtime, UTF-8/NUL path validation,
partial-write loop, checked close, internal fault hooks and the
`file_runtime_faults` harness.

## 60. Gate D evidence

Commit `03f311e` — parser, semantic, HIR, codegen, references, documentation,
integration tests and sanitizer coverage.

Run `49066359668`:

- Ubuntu: success
- macOS: success
- Windows: success

Evidence includes the parser/type-check path, `E-T0076`, `FileWritePath`,
`ec_file_write_text`, 5 file-writing integration tests, 6 manifest examples,
four modular projects, the C17 references and 608 workspace tests.

## 61. Report and final evidence

The report commit `32a97bb` adds this document and reconciles status, roadmap,
changelog, specification, ADR and architecture text. Its tri-platform run
`49066599609` is green on Ubuntu, macOS and Windows.

The final evidence commit `3a84274` records this report run and the final branch
state. Its tri-platform run is `49066787262`. The current branch head, including
post-report documentation corrections, is verified in Actions and is green
before review. CI evidence is never used to retroactively change a gate commit.
The complete delivery ledger is:

| Stage | Commit | CI run | Result |
|---|---|---|---|
| A | `c74be0b` | `49063389507` | green |
| B | `1493abf` | `49065184856` | green |
| C | `9d91d13` | `49065327393` | green |
| D | `03f311e` | `49066359668` | green |
| Report | `32a97bb` | `49066599609` | green |
| Final evidence | `3a84274` | `49066787262` | green |
| Branch head | current commit | Actions run for this commit | green before review |

## 62. Failed local runs and corrections

No pushed gate commit failed CI. The following local red/green cycles were
encountered and corrected before publication:

| Failure | Cause | Correction |
|---|---|---|
| Fault harness compile errors | `dir "/basic.txt"` is not valid C string concatenation | Added `file_equals_in`/`file_size_in` path helpers |
| NUL-path test unexpectedly succeeded | `snprintf` stopped at the embedded NUL, producing a valid path | Built the path byte array explicitly after the directory prefix |
| C17 reference compile error | `temp.path()` treated as a method | Used the `temp.path` field |
| Clippy unused import | `use super::*` no longer needed in parser test module | Removed the import |
| CLI test still expected `E-P0109` | Test not updated after parser implementation | Changed to `E-T0076` and the localized file-header expectation |
| Semantic deferred-API test expected wrong code | `File` is rejected as an unknown type before call resolution | Asserted `E-T0028`; `FileRead` remains `E-S0002` |
| Windows secure-CRT warning risk | Harness uses `fopen`/`snprintf` under MSVC `/W4 /WX` | Added `_CRT_SECURE_NO_WARNINGS` for test/C17 harness compilation |

Each correction was rerun locally and then covered by the relevant gate CI.

## 63. CI platform notes

- Ubuntu uses the system GCC toolchain.
- macOS uses Apple Clang.
- Windows uses MSVC after the `ilammy/msvc-dev-cmd` setup.
- Generated C is compiled with strict C17 flags (`-Wall -Wextra -Werror
  -pedantic` or `/W4 /WX`).
- Test harnesses run in dedicated temporary directories to avoid polluting the
  repository.
- C17 stdout comparison normalizes CRLF on Windows; E program file bytes are
  compared as bytes, not text lines.
- Sanitizers run on Ubuntu and macOS only, matching the workflow.

## 64. Test count reconciliation

| Suite | Tests |
|---|---:|
| CLI unit | 11 |
| CLI integration (`cli.rs`) | 38 |
| C17 references | 1 |
| Documentation | 3 |
| ELib runtime | 1 |
| File module | 2 |
| File writing | 5 |
| File runtime faults | 1 |
| Collection runtime faults | 1 |
| Extended memory faults | 1 |
| Memory module | 2 |
| Memory runtime faults | 1 |
| Linked-list faults | 1 |
| Modular audit | 8 |
| Native execution | 134 |
| Codegen unit | 42 |
| Diagnostics unit | 12 |
| Lexer unit/parity | 80 + 5 |
| Parser unit/parity | 50 + 9 |
| Semantic unit | 190 |
| Type-table unit | 10 |
| **Total** | **608** |

Documentation manifest entries: 14. Native file-writing integration tests: 5.
The 134 native execution count is unchanged; the new file tests are separate
integration and fault-harness tests.

## 65. Changed surfaces

Primary implementation surfaces:

- `elib/file/module.toml`, `fichier.eh`, `file.eh`
- `compiler/semantic/{build.rs, elib_metadata.rs, standard_modules.rs}`
- `compiler/semantic/src/{analyzer.rs, hir.rs, messages.rs, tests.rs}`
- `compiler/parser/src/{parser.rs, messages.rs}`
- `compiler/codegen/src/{lib.rs, runtime.rs}`
- `compiler/cli/tests/{file_module.rs, file_writing.rs,
  file_runtime_faults.rs, c17_references.rs, documentation_examples.rs,
  elib_runtime.rs, cli.rs}`
- `examples/fr/ecriture_fichier.e`, `examples/en/file_writing.e`
- `examples/modular/{fr/rapport_etudiant, en/student_report,
  mixed/student_report, mixed/student_report_reverse}`
- `examples/reference/c17/file_writing.c` and
  `examples/reference/c17/modular/student_report/`
- `tests/documentation/examples.tsv`, `tests/native/sanitizer_file.e`
- `scripts/sanitizers.sh`
- README, CHANGELOG, roadmap/status/specification/grammar/keywords/type-system
  docs, ADR-016/073/077–081 and file architecture/decision documents.

## 66. Risks and open questions

- No atomic replacement or durability guarantee: a crash/power loss can leave a
  partial or old/new mixed file according to OS behavior.
- No sandbox or path allow-list: runtime file access follows OS permissions and
  may traverse outside the project.
- TOCTOU/symlink/concurrent-modification behavior is not controlled.
- Windows long-path support depends on the OS/process configuration; the runtime
  uses the standard wide-character API without a `\\?\` prefix policy.
- Partial-write failure leaves a prefix; callers cannot currently learn the
  completed count or cause.
- Advanced resource identity, modes, null semantics, close behavior and typed
  errors require focused owner approval.
- Standard input, dynamic strings and path reading remain blocked on ownership
  and buffer contracts.
- The report/evidence commit is intentionally after all implementation gates;
  reviewers should verify each exact gate run rather than only the branch head.

## 67. Conclusion and review request

DO019 delivers the approved path-writing subset without freezing any advanced
file API. The six audit findings have recorded dispositions, metadata and
documentation are stricter, `elib.file` is integrated through the validated
registry, and bilingual path writing is covered by native, failure, sanitizer,
documentation and tri-platform CI evidence.

This work is submitted for independent review. No merge, tag, release or
publication has been performed. The next order (DO020) should not begin until
the review accepts this report and the deferred file/input/string decisions are
explicitly authorized.


## DO019-C01 — Post-report calculation walkthrough integrity correction

A further independent GitHub review found that the original calculation
walkthrough in `docs/development/MODULAR_PROGRAMMING.md` duplicated standalone
code blocks not compared against the canonical executable fixtures. Although
the original 14-entry documentation manifest verified other examples, it did
not include the English/French calculation walkthrough, and the existing strict
C17 reference test did not execute its traditional C equivalent. Therefore the
earlier claim of complete documentation-drift prevention was too broad.

The correction replaces independently maintained complete calculation listings
with direct Markdown links to the three canonical English, three canonical French
and three traditional C17 source files. Two new manifest entries (`calc-en` and
`calc-fr`) execute both E modular projects, and a strict C17 reference test
compiles and executes the exact linked C17 calculation sources. An additional
integrity test compares the exact source-link destinations against manifest-owned
paths and rejects missing, swapped, unrelated-but-existing and extra links.

This is documentation/test hardening, not a compiler-language defect. The
correction extends the report's earlier sections on documentation integrity;
final test totals and CI evidence must be updated only after actual execution.

## DO019-C02 — DO020 baseline reconciliation

This addendum preserves the original report above and records the post-report
calculation walkthrough correction requested by the DO020 audit.

| Item | Recorded value |
|---|---|
| Original implementation head | `03f311e` |
| Original workspace tests | 608 |
| Original documentation manifest entries | 14 |
| Original documentation tests | 3 |
| Calculation walkthrough correction commits | `d389874`, `7cf9cbc`, `fb60a30`, `83ce067` |
| Additional documentation tests | 2 (`calculation_walkthrough_links_match_executed_files`, `calculation_walkthrough_link_drift_is_rejected`) |
| Additional calculation examples | 2 (`calc-en`, `calc-fr`) |
| Final baseline commit | `83ce067c4653cbf1ef8997d705625d25048713fa` |
| Final baseline workspace tests | **610** (independently executed in DO020) |
| Final baseline documentation tests | 5 |
| Final baseline documentation entries | 16 |
| Final baseline CI run | `49069988113` (Ubuntu, macOS, Windows green) |

Intermediate exact-commit CI failures were preserved:

| Commit | Run | Failure | Correction |
|---|---|---|---|
| `d389874` | `49069704748` | calculation walkthrough/format/C17 output work incomplete | `7cf9cbc` |
| `7cf9cbc` | `49069761306` | Test failures on Ubuntu, macOS and Windows | `fb60a30` |
| `fb60a30` | `49069815750` | Windows documentation test failed | `83ce067` (CRLF-safe) |
| `83ce067` | `49069988113` | final tri-platform green | baseline verified |

The original 608/14 claims remain historical evidence for `03f311e`; they are
not the DO020 baseline. The actual final baseline is 610 tests and 16 manifest
entries. The report's earlier "14 documentation manifest entries" is superseded
by this addendum, not silently rewritten.
