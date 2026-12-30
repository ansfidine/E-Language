# DO025.2 — Final Safety and Architecture Closure Report

**Order:** DevBridge `DO025.2 final safety and architecture closure`, plan version 1, Phase 2
**Branch:** `feature/do025-separate-compilation`
**Accepted starting baseline:** `57c489ff6d8dd98120cd7f0f385ad8bf89831c16`
**Scope:** corrective implementation of C01 (lock resource and interrupted
publication safety), C02 (authoritative manifest and build-input validation),
C03 (two-backend runtime verification)
**Author:** OpenCode (implementation engineer)
**Status:** implementation complete, locally verified, **awaiting independent
architectural review**. Phase 2 is **not** declared accepted and Phase 3 is not
started.

This report distinguishes throughout:

| Label | Meaning |
|---|---|
| **Implemented** | Code exists in the working tree and compiles. |
| **Locally verified** | Executed here, on this machine, with retained raw logs. |
| **Independently verified** | Verified by the architect or by exact-commit remote CI. **Nothing in this report carries that label except where an external run is named.** |
| **Awaiting remote CI** | Correctness depends on an exact-commit CI run that this execution could not obtain. |
| **Unresolved** | Known, reproduced, and not corrected. |
| **Deferred** | Deliberately out of scope, recorded for a later order. |

---

## 1. Starting baseline and working-tree preservation

| Item | Value |
|---|---|
| Branch | `feature/do025-separate-compilation` |
| HEAD at start and end | `57c489ff6d8dd98120cd7f0f385ad8bf89831c16` |
| Tracked files modified before this order | none (working tree clean apart from untracked files) |
| Untracked user files before this order | 124 entries: `E Language Promo/`, `E Language Report/`, `reports/`, `docs/development/evidence/devbridge-phase01/`, Phase 1 documents |
| Files this order modified | `compiler/fslock/src/lib.rs`, `compiler/cli/src/driver.rs`, `compiler/cli/tests/separate_compilation.rs`, `compiler/cli/tests/publication_safety.rs` (new), `scripts/sanitizers.sh`, `docs/development/DEVBRIDGE_PHASE01_TECHNICAL_REPORT.md`, `docs/development/PHASE01_ARCHITECT_HANDOVER.md` |
| Files this order created | `docs/development/DO0252_FINAL_CLOSURE_REPORT.md`, `docs/development/DO0252_FINAL_CLOSURE_TRACEABILITY.md`, `docs/development/evidence/do0252-final-closure/`, the consolidated PDF |
| Commits, pushes, merges, tags, releases | none |
| Existing user files deleted or rewritten | none |

No Phase 1 work was repeated. The Phase 1 evidence-review limitation authorised in
§2 of the order is now recorded in
`DEVBRIDGE_PHASE01_TECHNICAL_REPORT.md` §31 and in
`PHASE01_ARCHITECT_HANDOVER.md`; both additions are append-only and preserve every
historical statement.

Incremental cache reuse remains **disabled**: no manifest is read, no object is
reused, no cache directory is created. `build_separate_artifact` still performs a
complete clean build and writes the manifest as a *record*, not as a reuse key.

---

## 2. Defects confirmed, and the one risk that stayed unreproducible

Phase 1 (`DO025_FINAL_CLOSURE_FINDINGS.md`) reported three concerns. This order
re-examined each against the baseline and produced executable evidence.

| # | Concern | Phase 1 class | Class after this order |
|---|---|---|---|
| C01-a | A compiler output destination can be another build's lock resource (`.NAME.ec-lock`), which replaces the inode a live process holds and defeats mutual exclusion for `NAME` | confirmed defect (reproduced by hand) | **confirmed defect**, now reproduced by an automated compiler-level test and fixed |
| C01-b | A symlinked destination is locked through its target but published by replacing the link, so the lock and the written object are different | confirmed behaviour, owner decision requested | **confirmed defect**, fixed by resolving the destination before locking (see §4.3) |
| C01-c | Interruption between "preserve previous executable" and "install replacement" can leave the destination missing | unconfirmed risk (no injection point) | **confirmed defect**, reproduced with deterministic test instrumentation and fixed (see §4.4) |
| C02-a | Manifest fields validated for presence/format only, never against authoritative build inputs | confirmed verification gap | **confirmed defect** for the purpose of trustworthy prerequisites: any future reuse would trust unverified metadata. Now fixed and enforced |
| C02-b | Source/native inputs can change after the analysis snapshot without the build noticing | confirmed gap, asymmetric between backends | **confirmed defect**, fixed for both backends (see §5.4) |
| C03-a | Separate-compilation sanitizer matrix incomplete; dynamic-string fixture omitted | confirmed coverage gap | **confirmed coverage gap**, now closed by the differential matrix (see §6) |
| C03-b | Sanitizer harness was flag-asymmetric between backends (N08), so "differential" cases compared two different programs | confirmed harness inconsistency | **confirmed defect in the verification apparatus**, fixed |

### 2.1 The C01 lock-resource defect, as reproduced by the baseline

Baseline behaviour (Phase 1, macOS arm64, retained in
`DO025_FINAL_CLOSURE_FINDINGS.md` §1.4):

```text
$ ec build prog1.e -o out          # creates out and .out.ec-lock (inode A)
$ flock(.out.ec-lock)              # holder alive, inode A
$ ec build prog2.e -o .out.ec-lock # rc=0: the lock resource is replaced
$ ec build prog3.e -o out          # rc=0 while the holder is still alive
```

Root cause: the lock path is derived from the destination name, but nothing
reserved the `.<name>.ec-lock` namespace. `validate_output_target` and
`reject_protected_collision` protect build *inputs* only, and
`DestinationLock::acquire` resolved only the lock path of the *second*
destination (`..out.ec-lock.ec-lock`). The replacement created a new inode, the
old holder kept a lock on an unreachable inode, and the next build of `out`
acquired a fresh lock on the new file.

### 2.2 The C01 publication-window defect, as reproduced by the baseline

`publish_file` performed two renames:

```text
1. rename(destination  -> staging/previous-<name>)
2. rename(staged       -> destination)
```

Between step 1 and step 2 the destination did not exist and the only copy of the
previous executable was inside a staging directory named
`ec-build-<pid>-<nanos>-<attempt>`, with no marker and no recovery path. The new
test `process_killed_during_install_preserves_the_previous_executable` kills the
publisher exactly between those steps (deterministic pause marker, then
`SIGKILL`). Against the baseline protocol that test observes a **missing**
destination; it is the reproduction Phase 1 could not obtain.

### 2.3 Risk investigated and not reproduced

- **Network filesystems.** `flock` semantics over NFS/SMB are not uniform. No
  network filesystem was available in this environment; the implementation keeps
  the OS lock as the only arbiter and adds identity re-verification, but no claim
  is made for network mounts. **Not reproduced, not claimed.**
- **Simultaneous hostile filesystem mutation.** The compiler detects changes to
  its own inputs and to its lock resource, and refuses to publish. It does not
  claim to prevent an attacker from mutating paths after the final check and
  before the rename. See §8.
- **Windows replacement semantics.** Windows behaviour is implemented against the
  documented `FILE_SHARE_DELETE` rule but could **not** be executed here (no
  Windows host). See §7.3 and §9.

---

## 3. Root causes

| Defect | Root cause |
|---|---|
| C01-a | The lock namespace was implicit. Any destination name was accepted, including a name in the reserved `.<name>.ec-lock` space, so publication could write over another build's lock resource. |
| C01-b | The lock identity and the publication identity were computed by different rules: `canonical_lock_target` followed symbolic links, `fs::rename` did not. |
| C01-c | Publication used *rename away → rename in*, a two-step protocol with an observable absence window, instead of an atomic replacement. |
| C02 | The manifest was written from the same in-memory values that were then validated, and validation only checked shape. Nothing derived an independent expectation from the analysed program and the actual build configuration, so a well-formed but wrong value was indistinguishable from a correct one. |
| C02-b | `verify_source_snapshot` ran once, before code generation on the separate backend only, and never again before publication. |
| C03-b | `scripts/sanitizers.sh` compiled backend A with `-O1` and without `-DEC_DEBUG=1`, while backend B (`ec build`, debug) uses `-O0 -g -DEC_DEBUG=1`. Every differential case therefore compared two different programs. |

---

## 4. C01 — corrective implementation

### 4.1 Lock-resource identity policy (documented in `compiler/fslock/src/lib.rs`)

- A destination `D` is protected by `.<file name of D>.ec-lock` in the canonical
  parent directory of `D`.
- The resource is held by an open handle; the OS releases it on drop or process
  death. File age, mtime and recorded PIDs are **never** consulted.
- The resource is **never unlinked and never truncated** by the compiler.
- Acquisition binds the lock to the object it opened: `LockIdentity` is
  `(st_dev, st_ino)` on Unix and `(volume serial, file index)` on Windows. The
  binding is re-checked immediately after acquisition and again immediately
  before publication. A mismatch aborts publication.

### 4.2 Reserved lock namespace

`is_reserved_lock_resource` rejects any destination whose final component starts
with `.` and ends with `.ec-lock` (with at least one character of name). The check
runs in `validate_output_target`, so it applies to the executable, the
`--keep-c` generated C destination and `ec translate -o`, and again in
`DestinationLock::acquire` as defence in depth.

Consequence: the exact baseline scenario now fails with
`refusing to publish '.out.ec-lock' as the executable: the name is reserved for
compiler lock resources`, the resource keeps its device/inode, the live holder
still blocks `out`, and no artifact is produced.

### 4.3 Destination aliases, symbolic links and hard links

`resolve_publish_target` resolves a symlinked destination once, before locking and
before staging. Publication therefore writes the same object the lock protects:
`ec build -o link` updates the link target and leaves the link in place (matching
`cc -o link`). A broken symlink is refused. Hard-linked **inputs** are still
detected through device/inode identity in `paths_refer_to_same_file`, so a
destination that is a hard link to a build input is still rejected.

`publish_file` additionally refuses a destination that *became* a symbolic link
during the build, so a link installed mid-build cannot be silently replaced.

### 4.4 Crash-recoverable executable replacement

Publication is now:

```text
1. hard_link(destination -> staging/previous-<name>)     # destination stays
   (fallback: fs::copy when the filesystem has no hard links)
2. rename(staged -> destination)                          # single atomic step
3. commit: remove the backup link
```

The destination entry is never removed before the replacement exists. An
interruption therefore leaves either the previous or the new executable, never
neither. Rollback (used when the generated C succeeded but the executable did
not) removes the newly published file and renames the backup back.

Documented guarantees and limits (also in ADR-023/ADR-030 terms, see §10):

- interruption before step 2 → destination = previous executable; the only
  leftover is an orphaned `ec-build-*` staging directory containing a hard link
  to the previous executable;
- interruption between step 2 and step 3 → destination = new executable; leftover
  backup link, no recovery needed;
- no marker or journal is required because there is no intermediate state in
  which the destination is missing. Recovery is therefore "nothing to recover",
  which is deterministic by construction;
- on Windows the replacement rename uses `MoveFileExW(MOVEFILE_REPLACE_EXISTING)`
  through `std::fs::rename`. If the destination is in use, the rename fails and
  the previous executable is preserved with a diagnostic.

### 4.5 Lock verification before publication

`BuildLayout::publish` calls `verify_locks()` before writing anything, and
`ec translate` verifies its lock before publishing. A lock resource that was
unlinked, replaced or re-pointed fails with
`destination ... is no longer protected by an authoritative lock ...; refusing to
publish`.

### 4.6 Platform differences

| Aspect | Unix | Windows |
|---|---|---|
| Lock primitive | `flock(LOCK_EX \| LOCK_NB)` on the open handle | `LockFileEx(LOCKFILE_EXCLUSIVE_LOCK \| LOCKFILE_FAIL_IMMEDIATELY)`, one byte at offset 0 |
| Protection against replacement | advisory only: detection via device/inode re-check | OS-enforced: handle opened **without** `FILE_SHARE_DELETE`, so delete/rename/re-point is refused while held |
| Identity | `st_dev` + `st_ino` | volume serial number + file index |
| Replacement protocol | `rename(2)` (atomic) | `MoveFileExW(MOVEFILE_REPLACE_EXISTING)` via `std::fs::rename` |
| Backup | hard link, copy fallback | hard link (`CreateHardLinkW`), copy fallback |

The Windows paths compile but were **not executed** in this environment; AC17
(Windows regression preservation) rests on the existing Windows CI suite plus the
new cross-platform tests, which are platform-agnostic except where marked.

### 4.7 C01 regression evidence

`compiler/cli/tests/publication_safety.rs` — 12 tests, all passing
(`08-publication-safety.log`):

| Test | Property proved | Result |
|---|---|---|
| `compiler_refuses_to_publish_over_a_lock_resource` | the exact baseline defect: `-o .program.ec-lock` is refused; the resource keeps its device/inode; the live holder still blocks `program`; restart works | pass (Unix) |
| `competing_compiler_processes_cannot_publish_concurrently` | three real `ec` processes are refused while a fourth holds the lock, for **both** backends; a different destination builds independently | pass |
| `lock_resource_replacement_is_detected_before_publication` | a lock resource unlinked and recreated behind a paused publisher aborts publication and preserves the previous executable | pass (Unix) |
| `process_killed_during_install_preserves_the_previous_executable` | `SIGKILL` between backup and install leaves the destination present and equal to the previous executable; the next build succeeds | pass (Unix) |
| `process_killed_while_holding_the_lock_allows_a_restart` | OS releases the lock on process death; restart succeeds | pass (Unix) |
| `symlinked_destination_is_published_through_the_link` | link and target serialise on one lock; the link survives publication; the target becomes the executable | pass (Unix) |
| `failed_builds_preserve_the_previous_executable` | semantic failure preserves the previous executable and its output | pass |
| `separate_link_failure_preserves_the_previous_executable` | link failure preserves the previous executable | pass (controlled) |
| `rejected_manifest_never_publishes_an_executable` | three manifest corruptions are rejected before publication; previous executable byte-identical and runnable | pass (controlled) |
| `source_change_during_the_build_is_refused` | source edited during a paused build is refused on **both** backends | pass (controlled) |
| `native_input_change_during_the_build_is_refused` | native header edited during a paused build is refused | pass (controlled) |
| `paths_with_spaces_and_unicode_publish_atomically` | spaces and Unicode paths build and rebuild, both backends | pass |

Retained and still passing: `competing_builds_are_locked_out_without_replacing_the_previous_output`,
`killed_lock_holder_releases_the_destination_for_restart`,
`destination_locks_serialize_the_same_output_and_clean_up`,
`inert_lock_metadata_is_never_used_to_steal_a_lock`, and the DO025.2 manifest tests.

**Before/after demonstration.** The guard was temporarily disabled and the test
re-run: `10-before-fix-c01.log` shows
`publishing over a lock resource must fail` → test FAILED; after restoring the
guard the same test passes. The publication protocol was likewise reverted to
rename-away: `11-before-fix-c01-interruption.log` shows
`the destination must never disappear` → test FAILED; after restoring the atomic
protocol it passes. Both logs and the restoration hashes are retained.

---

## 5. C02 — corrective implementation

### 5.1 One value type for expectation and evidence

`BuildManifest` (in `compiler/cli/src/driver.rs`) represents both the
authoritative expectation and the parsed on-disk manifest. `expected_manifest`
derives the expectation from:

| Bound item | Source of the authoritative value |
|---|---|
| Compiler identity | `ec-<CARGO_PKG_VERSION>` of the running compiler |
| Runtime ABI identity | `RUNTIME_ABI_VERSION` constant (`1`) |
| Target | `std::env::consts::OS`/`ARCH` of the running compiler |
| Native toolchain and version | the compiler object actually used for this build, plus its banner |
| Build profile | the requested `BuildProfile` |
| Source content digests | the **analysed snapshot text**, not a re-read of the filesystem |
| Native source and header digests | content of every declared native input |
| Dependency fingerprint | sources ⊕ native sources ⊕ native headers ⊕ declared libraries |
| Capabilities | the semantic program's selected runtime capability set |
| Module identity, object, source/header digests | analysed module set and the exact files it was built from |
| Canonical interface fingerprint | `ec_codegen::canonical_module_abi` + SHA-256 |
| Objects | name, size and SHA-256 of every produced object |
| Ordered link inputs | the exact object order passed to the linker |
| Mathematics libraries | the libraries requested by code generation |
| Native libraries | resolved file path and content digest, or an explicit `default-search` record |

`unavailable` is no longer accepted anywhere: a module source or native input that
cannot be hashed fails the build instead of being recorded as evidence.

Transient type-table indices are not used; the interface fingerprint is the
canonical ABI text produced from the module's public surface.

### 5.2 Strict validation

`BuildManifest::parse` rejects unknown keys, duplicate singleton fields,
malformed rows, unsafe identities/object names, non-digest values, unsupported
`format` values and missing required fields. `compare_build_manifest` then
compares every scalar and every structural field with the expectation and reports
which class of metadata differs. `verify_manifest_objects` re-inspects each
referenced object (existence, non-empty, size, digest).

Native library records are now authoritative: a library found in exactly one
declared directory is bound to its path and digest; a name with no explicit
search directory is recorded as `default-search`; a missing or ambiguous library
is an error. The old `name#unresolved` record can no longer be produced *or*
validated.

### 5.3 Determinism and field boundaries

Rows are fixed-arity tab-separated fields; list fields repeat one key per row;
scalars appear exactly once; the module and object order is canonical; line
endings are `\n`; paths are normalised to `/`. Identities are the module's
canonical identity, never an index.

### 5.4 Build-input consistency boundary

```text
analysis ──► snapshot check ──► codegen ──► objects ──► manifest ──► link ──►
   ──► input re-verification (sources vs snapshot, native inputs vs manifest,
       module sources vs manifest, manifest vs analysed sources) ──► publish
```

Both backends verify inputs immediately before publication:

- single-unit: `verify_build_inputs` (snapshot + native fingerprint);
- separate: `verify_build_inputs` **and** `verify_manifest_against_inputs`
  (module source digests recomputed from disk and compared with the manifest).

Documented limit: a modification that lands after the final verification and
before the atomic rename is not detected, and concurrent hostile filesystem
mutation is not prevented. That boundary is stated here and in the code comment
on `native_input_fingerprint`; nothing stronger is claimed.

### 5.5 Rejected manifests cannot publish

`validate_build_manifest` runs before linking; a rejected manifest returns before
`toolchain::link_objects` and therefore before `layout.publish`. The end-to-end
test `rejected_manifest_never_publishes_an_executable` corrupts the manifest of a
real separate build through a test-only hook and observes: build fails,
diagnostic names the mismatched metadata class, previous executable byte-identical
and still runnable.

### 5.6 Incremental compilation restriction

No manifest is read after it is written, no object is reused, no cache lookup is
implemented, no persistent cache directory is created, and DO026 functionality is
not enabled. The manifest is a validated record only.

### 5.7 C02 regression evidence

| Test | Property proved | Result |
|---|---|---|
| `driver::tests::build_manifest_round_trips_and_rejects_valid_looking_but_incorrect_metadata` | round trip without loss, plus 28 rejection classes: missing/duplicate/empty object, reordered and extra link input, unsafe identity, profile, completeness overclaim, non-digest and `unavailable` evidence, duplicate scalar, unknown key, wrong compiler, wrong runtime ABI, wrong toolchain and version, wrong source digest, wrong dependency fingerprint, wrong module source digest, wrong ABI fingerprint, capability mismatch, unexpected math library, unresolved native library, unsupported version, missing field, malformed native record, object size and digest mismatch; plus on-disk emptiness, corruption and deletion; plus resolved-vs-`unresolved` native library records | pass |
| `manifest_interface_fingerprint_covers_ordered_parameter_types` | same-arity parameter type change alters the canonical ABI | pass |
| `manifest_interface_fingerprint_covers_return_types_and_structure_layouts` | return-type change and structure-layout change alter the canonical ABI | pass |
| `manifest_content_and_interface_fingerprints_distinguish_change_classes` | implementation-only change alters the source digest but not the interface digest; public interface change alters the interface digest | pass |
| `manifest_binds_exact_module_sources_for_shared_basenames` | identical basenames in different directories bind to their exact source | pass |
| `manifest_binds_native_inputs_capabilities_and_relocated_identities` | native source/header digests recorded; capability set bound; identities stable across relocation; header content change changes the digest | pass |
| `build_manifest_round_trips_and_rejects_valid_looking_but_incorrect_metadata` (duplicate-field and version cases) | duplicate singleton field and `ec-manifest-v2` rejected during parsing | pass |
| `failed_separate_manifest_or_link_preserves_the_previous_executable` | manifest/link failure preserves the previous executable | pass |
| `rejected_manifest_never_publishes_an_executable` | a corrupted manifest never publishes | pass |
| `source_change_during_the_build_is_refused` | source change during the build refused on both backends | pass |
| `native_input_change_during_the_build_is_refused` | native input change during the build refused | pass |

Not covered by execution (stated, not claimed): a *concurrent hostile* filesystem
mutation after the final input check; see §5.4 and §9.

---

## 6. C03 — two-backend runtime verification

### 6.1 Proof of real separate compilation

`scripts/sanitizers.sh` now builds the controlled (`test-support`) compiler and,
for **every** separate-backend fixture, reads the build trace and asserts:

- `backend=separate` (no silent fallback),
- `unit=ec_entry.c` and `unit=ec_runtime.c` (dedicated entry and one shared runtime),
- `unit=ec_module_*` for fixtures that have local modules,
- `link=` starts with the entry object and ends with the shared runtime object.

The trace hook exists only with the non-default `test-support` feature; the
ordinary-binary test proves an ordinary build ignores every test-only variable and
creates no pause marker.

### 6.2 Flag symmetry (N08 corrected)

Backend A is now compiled with the same debug profile the separate backend gets
from `ec build`: `-O0 -g -DEC_DEBUG=1` plus the sanitizer flags and
`-fno-omit-frame-pointer`. Without this the differential comparisons would be
meaningless. The single-unit expected-output checks were retained unchanged.

### 6.3 Binary-safe comparison

All output comparisons use `cmp` on files. Embedded NUL bytes are never passed
through shell variables or command substitution; mismatches are reported with
`od -An -c` so NULs are visible in the log. The restored separate dynamic-string
fixture compares

```text
printf '%b' 'A\0B\n3\nagain\n'
```

against the real stdout of **both** backends.

### 6.4 Coverage matrix

| Group | Fixtures executed on **both** backends | Cases |
|---|---|---|
| Memory | `sanitizer_memory`, `sanitizer_extended_memory`, `sanitizer_memory_invalid_realloc` (E-R0014), `sanitizer_memory_bad_count` (E-R0015), `extended_memory_overlap` (E-R0024), `extended_memory_range` (E-R0023) | 6 |
| Dynamic strings | `sanitizer_strings` (embedded NUL), `sanitizer_dynamic_writing` (UTF-8 + NUL file output) | 2 |
| Collections | `sanitizer_collection`, `collection_oob` (E-R0010) | 2 |
| File resources | `sanitizer_file`, `sanitizer_file_resources`, `sanitizer_file_reading` (prepared input, produced-file parity) | 3 |
| Console input | `sanitizer_input` (CRLF, UTF-8, EOF, scripted stdin) | 1 |
| Mathematics | `sanitizer_math` | 1 |
| Native interoperability | `sanitizer_native_interop` (native object compiled separately in staging) | 1 |
| Aggregates / ABI | `sanitizer_aggregates`, `sanitizer_aggregate_abi` | 2 |
| Control flow | `sanitizer_control_flow`, `sanitizer_simplified_loops` | 2 |
| Arithmetic / conversions | `sanitizer_bounds` (E-R0010), `sanitizer_conversion` (E-R0009), `sanitizer_overflow` (E-R0001), `sanitizer_neg_overflow` (E-R0008) | 4 |
| Indexing / null | `sanitizer_indexing`, `sanitizer_index_oob` (E-R0010), `sanitizer_index_null` (E-R0012), `sanitizer_index_unregistered` (E-R0017), `sanitizer_null`, `sanitizer_null_deref` (E-R0012) | 6 |
| Modules / shared registry | `modular/main`, `modular/index_oob` (module units asserted) | 2 |

Each case asserts: identical stdout bytes, identical stderr bytes, identical exit
status, and no sanitizer report on either side.

**Documented exclusions (with technical justification):**

| Fixture | Why it is single-unit only |
|---|---|
| `sanitizer_portable`, `sanitizer_loop_overflow` (portable), `sanitizer_mul_overflow`, `sanitizer_neg_overflow` (portable variant) | Portable arithmetic requires the C define `EC_FORCE_PORTABLE_ARITH`. The experimental backend has no approved mechanism to inject a C define, and this order forbids adding public CLI surface. The portable variants remain covered on backend A; the native-mode overflow paths are covered on both backends. |
| `sanitizer_input` NUL/1 MiB limit sub-cases | The fixture exercises CRLF/UTF-8/EOF; embedded NUL and length-limit behaviour are covered by `input_runtime_faults.rs` native tests, not by this fixture. No separate sanitizer fixture for those sub-cases exists, and creating new language fixtures was limited to what this order authorised. |
| Windows | ASan/UBSan are unavailable in the supported Windows toolchain configuration; `scripts/sanitizers.sh` documents this and CI skips it with `if: runner.os != 'Windows'`. **No Windows sanitizer coverage is claimed.** |

### 6.5 Retained single-unit coverage

All DO023/DO024 single-unit sanitizer cases are retained verbatim (same fixtures,
same expected outputs), with three deliberate harness changes: `cmp` instead of
`diff` (binary safety), the debug-profile flag parity of §6.2, and the trace
assertions for the separate side.

---

## 7. Quality gates

Environment (`00-environment.log`): macOS 27.0.1 arm64, Apple clang 21.0.0,
rustc/cargo 1.100.1, HEAD `57c489ff6d8dd98120cd7f0f385ad8bf89831c16`, DO025.2
changes present as working-tree modifications. Timestamps are UTC.

| # | Command | Exit | Duration | Notes |
|---|---|---:|---:|---|
| 01 | `cargo fmt --all -- --check` | 0 | <1s | formatting clean |
| 02 | `cargo clippy --workspace --all-targets -- -D warnings` | 0 | 1s | ordinary configuration |
| 02b | `cargo clippy --workspace --all-targets --features ec-cli/test-support -- -D warnings` | 0 | <1s | controlled configuration |
| 03 | `cargo test --workspace` | 0 | 115s | 48 test binaries, **706 passed, 0 failed, 0 ignored** |
| 03b | `EC_REQUIRE_NATIVE_TESTS=1 cargo test --workspace` | see §7.1 | — | same suite with mandatory native execution (CI configuration) |
| 04 | `cargo test --workspace --features ec-cli/test-support` | 0 | 95s | 48 test binaries, **725 passed, 0 failed, 0 ignored** |
| 04b | `EC_REQUIRE_NATIVE_TESTS=1 cargo test --workspace --features ec-cli/test-support` | see §7.1 | — | controlled configuration, mandatory native execution |
| 05 | `cargo build --workspace` | 0 | <1s | debug |
| 05b | `cargo build --workspace --release` | 0 | 2s | release configuration (AC: debug and release) |
| 06 | `bash scripts/sanitizers.sh` | 0 | 49s | ASan+UBSan, both backends, macOS clang; 69 `translate` compilations, 31 separate `ec build`s |
| 07 | `cargo test --workspace --test c17_references` | 0 | 14s | strict C17 reference programs compiled and executed with `-std=c17 -Wall -Wextra -Werror -pedantic -ffp-contract=off` |
| 08 | `cargo test -p ec-cli --features ec-cli/test-support --test publication_safety` | 0 | 5s | 12/12 C01–C02 process-level tests |
| 09 | `cargo test -p ec-cli --features ec-cli/test-support --test separate_compilation` | 0 | 5s | 18/18 separate-compilation and manifest-binding tests |

Raw logs: `docs/development/evidence/do0252-final-closure/01-…` to `09-…`,
plus `00-environment.log` and `gates.tsv` (machine-readable command log).

### 7.1 Native execution and skipped tests

`EC_REQUIRE_NATIVE_TESTS` is set by CI and makes native fixtures mandatory. Runs
03/04 were executed without it first; the affected tests then take their
"compiler unavailable" early-return path. Runs 03b/04b re-execute the same suites
with the variable set, so that no native fixture is counted as passed without
having run. The result of 03b/04b is recorded in
`03b-test-ordinary-native-required.log` and
`04b-test-support-native-required.log`, and summarised here:

Both native-required runs pass with the same totals as 03/04:

| Run | Configuration | Test binaries | Passed | Failed | Ignored | Duration |
|---|---|---:|---:|---:|---:|---:|
| 03 | ordinary | 48 | 706 | 0 | 0 | 115s |
| 03b | ordinary, `EC_REQUIRE_NATIVE_TESTS=1` | 48 | 706 | 0 | 0 | 112s |
| 04 | `test-support` | 48 | 725 | 0 | 0 | 95s |
| 04b | `test-support`, `EC_REQUIRE_NATIVE_TESTS=1` | 48 | 725 | 0 | 0 | 120s |

The identical totals confirm that the conditional native fixtures executed rather
than returning early: `EC_REQUIRE_NATIVE_TESTS` turns an unavailable compiler into
a hard failure, so a silent skip could not have produced exit 0.

`0 ignored` across all binaries. No test was skipped, filtered or allowed to fail.

Note on run 06: the sanitizer gate was executed once as part of the sequential gate
run (exit 0) and re-executed after adding per-case confirmation lines to the
harness. The retained log is the second run; both passed. The log now records, for
every separate-build fixture, `trace verified`, and for every differential case
`stdout, stderr and exit status identical across backends`.

`0 ignored` across all binaries. No test was skipped, filtered or allowed to fail.

### 7.2 Strict C17 requirements

| Requirement | Where enforced |
|---|---|
| `-std=c17 -Wall -Wextra -Werror -pedantic -ffp-contract=off` for GCC/Clang | `toolchain::compile`, `compile_object`, `link_objects`; `scripts/sanitizers.sh`; C17 reference suite |
| `/std:c17 /W4 /WX` for MSVC | same functions, MSVC branch (compile-checked only here, executed by Windows CI) |
| Debug and release configurations | `05`/`05b`; sanitizer debug-profile parity §6.2; `run_and_build_honor_the_separate_selector_in_both_profiles` |
| Both compilation backends | `06`, `08`, `09` |
| Ordinary builds expose no test instrumentation | `ordinary_binary_ignores_legacy_test_environment` (run in 03/03b) |

---

## 8. Test counts and their calculation method

### 8.1 Method

Counts are read from the `test result:` line of every test binary in a run, then
summed per run. They are never combined across runs that overlap.

```text
for each "test result: ok. N passed; F failed; I ignored" line:
    passed_total += N; failed_total += F; ignored_total += I; binaries += 1
```

| Run | Binaries | Passed | Failed | Ignored | Overlaps with |
|---|---:|---:|---:|---:|---|
| `cargo test --workspace` (03) | 48 | **706** | 0 | 0 | — |
| `EC_REQUIRE_NATIVE_TESTS=1` ordinary (03b) | 48 | **706** | 0 | 0 | superset-execution of 03, same tests |
| `cargo test --workspace --features ec-cli/test-support` (04) | 48 | **725** | 0 | 0 | separate configuration |
| `EC_REQUIRE_NATIVE_TESTS=1` test-support (04b) | 48 | **725** | 0 | 0 | superset-execution of 04, same tests |
| `--test publication_safety` (08) | 1 | 12 | 0 | 0 | **subset of 04** — not added |
| `--test separate_compilation` (09) | 1 | 18 | 0 | 0 | **subset of 04** — not added |
| `--test c17_references` (07) | 1 | 1 | 0 | 0 | **subset of 03** — not added |

Reported totals: **706 ordinary tests** and **725 test-support tests**, 0 failed,
0 ignored. The targeted runs (07, 08, 09) are verification evidence for specific
requirements and are **not** added to those totals.

### 8.2 Reconciliation with DO025.2 (baseline 699 / 707)

| Change | Ordinary | `test-support` |
|---|---:|---:|
| DO025.2 baseline (`DO0252_GATE_H_VERIFICATION.md`) | 699 | 707 |
| New `driver.rs` unit tests (reserved lock names, lock-identity replacement, interrupted install, symlink target resolution) | +4 | +4 |
| New `compiler/cli/tests/publication_safety.rs` | +3 | +12 |
| New `separate_compilation.rs` manifest-binding tests (return type / struct layout, native inputs / capabilities / relocation) | 0 | +2 |
| Removed or skipped tests | 0 | 0 |
| **This order** | **706** | **725** |

The ordinary configuration contains 3 of the 12 publication-safety tests because
the other 9 require the controlled `test-support` instrumentation (pause hooks,
fault injection). That is intentional: those tests must not be runnable against a
release binary, and the ordinary run proves the instrumentation is absent.

### 8.3 C03 fixture accounting

From `06-sanitizers.log`:

| Measure | Count |
|---|---:|
| Single-unit `ec translate` compilations | 69 |
| Separate-backend `ec build` executions | 31 |
| Separate traces asserting `backend=separate`, entry + module units, shared runtime unit, approved link order | 31 |
| Differential cases comparing stdout, stderr and exit status byte-for-byte | 31 |
| Produced-file parity comparisons | 2 (`sanitizer-output.txt`, `sanitizer-resource.txt`) |
| Embedded-NUL comparisons (single-unit and separate) | 2 |

All 31 differential cases passed with identical stdout, identical stderr,
identical exit status and no sanitizer report on either side.

---

## 9. Known limitations and unavailable evidence

1. **Exact-commit remote CI is not available.** This execution cannot push to
   GitHub (not authorised), so Ubuntu/macOS/Windows CI has **not** verified the
   modified sources. AC26 is **awaiting remote CI**. No historical CI run is
   presented as verification of the new code.
2. **No Windows execution.** Windows-specific code paths (share mode, file index
   identity, `MoveFileExW` replacement, PDB isolation) compile but were not
   executed here. AC17 rests on preserving the existing Windows tests plus the new
   cross-platform tests, to be executed by Windows CI.
3. **Sanitizers were run on macOS (Apple clang) only.** The GCC/Linux path of
   `scripts/sanitizers.sh` was not re-executed in this environment; CI runs it on
   Ubuntu.
4. **Network filesystems** are not evaluated (see §2.3).
5. **Input consistency boundary** is bounded as described in §5.4; hostile
   concurrent mutation after the final check is not prevented.
6. **The publication protocol's Windows atomicity** is `MoveFileExW`-based and
   best-effort with respect to a machine crash (no `ReplaceFile` transaction); the
   destination is still never absent, but no formal crash-consistency guarantee
   beyond that is claimed.
7. **Evidence delivery.** The consolidated engineering PDF is produced locally.
   If DevBridge cannot transfer it, the exact local path is given in §13 for
   manual attachment.

---

## 10. Architecture preservation

| Requirement | Status |
|---|---|
| Generated layout `ec_types.h`, `ec_runtime.h`, `ec_runtime.c`, `ec_entry.c`, `ec_module_<hash>.h/.c` | unchanged |
| Native object isolation (`native_<hash>.o/.obj` in staging) | unchanged |
| One shared runtime instance | unchanged |
| Deterministic module identities and symbol names | unchanged; relocation test retained |
| Private declaration visibility | unchanged; test retained |
| Link order entry → modules → runtime → native objects → libraries → platform | unchanged; now also asserted from the build trace in the sanitizer harness |
| Single-unit compilation remains the default | unchanged |
| Existing single-unit generated naming | unchanged |
| `ec translate --to c`, `ec build`, `ec run` semantics | unchanged except the C01 safety rules |
| Experimental selector `EC_SEPARATE_COMPILATION=1` only; no public flag | unchanged |
| No public binary ABI guarantee | unchanged |

Language and API compatibility: no keyword, syntax, ELib API, ownership or
allocation semantics changed; the six-module ELib inventory and its 52 operations
are untouched. No new language examples were required, because no new syntax or
API was introduced.

ADR impact: ADR-023 §"Staging and publication" (rename-away protocol) and ADR-030
(rollback window) are superseded **only** in the mechanical sense that the backup
is now a hard link and the install is a single atomic rename; their guarantees
(previous artifact preserved, recovery artifacts named, no silent loss) are
strictly preserved and strengthened. This report records the change; the ADRs
themselves were not rewritten, and updating them remains an architect decision.

---

## 11. Files and functions changed

### `compiler/fslock/src/lib.rs`

| Item | Change |
|---|---|
| `LockIdentity` (new) | stable `(device, object)` identity from the open handle |
| `FileLock::acquire` | binds identity after locking, re-checks the pathname, refuses a resource replaced during acquisition, no truncation, Windows share mode without `FILE_SHARE_DELETE` |
| `FileLock::verify` (new) | re-checks that the pathname still refers to the locked object |
| `FileLock::identity` (new) | exposes the bound identity |
| `Drop` | unchanged semantics: release only, never unlink |

### `compiler/cli/src/driver.rs`

| Item | Change |
|---|---|
| `BuildManifest`, `ManifestModule`, `ManifestObject` (new) | authoritative expectation and parsed evidence in one value type |
| `BuildManifest::render`, `BuildManifest::parse` | strict serialization and strict parsing |
| `expected_manifest` (new) | derives the expectation from the analysed program and the real build configuration |
| `compare_build_manifest`, `verify_manifest_objects` (new) | field-by-field comparison and object re-inspection |
| `validate_build_manifest` | new signature `(path, expected, object_directory)`; no presence-only acceptance |
| `module_source_records`, `module_interface_digest` | now fail instead of recording `unavailable`/`error:CODE` |
| `native_library_record` | resolves to `path#digest` or explicit `default-search`; rejects missing/ambiguous |
| `native_input_records`, `native_input_fingerprint`, `analysed_sources_digest` (new) | digest of declared inputs and of the analysed snapshot |
| `verify_build_inputs`, `verify_manifest_against_inputs` (new) | pre-publication consistency checks |
| `capability_record` (new) | single source of truth for the capability string |
| `corrupt_manifest_for_test` (new, `test-support` only) | end-to-end rejection test hook |
| `LOCK_RESOURCE_SUFFIX`, `lock_resource_name`, `is_reserved_lock_resource` (new) | reserved lock namespace |
| `resolve_publish_target` (new) | lock identity == publication identity for symlinked destinations |
| `validate_output_target` | rejects reserved lock resources |
| `DestinationLock` | stores the resource, verifies identity before use |
| `BuildLayout::verify_locks`, `publish` | verify all locks before any write |
| `publish_file` | hard-link backup + single atomic rename; refuses a destination that became a symlink; test-only install pause |
| `test_pause` (new, `test-support` only) | deterministic pause/release for kill and during-build tests |
| `build`, `translate` | resolve the destination, verify inputs, verify locks |
| unit tests | manifest round-trip and 28 rejection cases, reserved-name rejection, lock replacement detection, interrupted-install preservation, symlink resolution |

### `compiler/cli/tests/publication_safety.rs` (new)

Twelve process-level tests; see §4 and §5. Four are `test-support`-gated, two are
Unix-gated, one is Windows-relevant but platform-agnostic.

### `compiler/cli/tests/separate_compilation.rs`

Added: return-type and structure-layout interface fingerprints, native
input/capability/relocation bindings. Extended the ordinary-binary isolation test
with the new instrumentation variables. No existing test was removed, skipped or
weakened; the one edited assertion (`!executable.exists()` →
`executable == previous bytes`) was **strengthened** to the new protocol.

### `scripts/sanitizers.sh`

Rewritten around `cmp`-based comparison, flag symmetry, trace-based proof of
separate compilation, and the two-backend matrix. All previous single-unit cases
retained.

### Documentation

`DEVBRIDGE_PHASE01_TECHNICAL_REPORT.md` §31 and
`PHASE01_ARCHITECT_HANDOVER.md` note: Phase 1 evidence-review limitation, as
authorised by §2 of the order.

---

## 12. Deferred work

- DO026 incremental compilation, artifact reuse and any persistent cache.
- Public `--separate` flag, `.eo`/`.elib` formats, package distribution.
- General FFI and any native interoperability beyond the approved scalar boundary.
- Performance optimisation of the separate backend (the DO025.2 benchmark
  evidence is unchanged and still shows clean-build overhead for many modules).
- Documentation-test parallelism (still deferred, unmeasured here).
- Updating ADR-023/ADR-030 wording for the new backup mechanism (architect decision).
- `compiler/fslock` local `unsafe_code = "allow"` versus the workspace
  `forbid` (Phase 1 finding N01) — unchanged, documented deviation.

---

## 13. Evidence inventory

All raw logs are retained under `docs/development/evidence/do0252-final-closure/`.
Their exact paths, byte sizes and SHA-256 checksums are listed in
`docs/development/DO0252_FINAL_CLOSURE_TRACEABILITY.md` §"Evidence inventory";
the checksums of the PDF, of the technical report and of the traceability matrix
are in `docs/development/evidence/do0252-final-closure/SHA256SUMS`, which was
generated after the final PDF render and verifies with
`shasum -a 256 -c docs/development/evidence/do0252-final-closure/SHA256SUMS`.

Consolidated engineering report (PDF):

```text
E Language Report/E-Language-Technical-Report-DO025.2-Final-Closure.pdf
```

The authoritative byte size, page count and SHA-256 of the delivered PDF are
recorded in `SHA256SUMS`, which is generated after the final render, so those
numbers always describe the file that exists. If DevBridge cannot transfer it, the
exact local path above is the file to attach manually.

---

## 14. Required independent review actions

1. Inspect the C01 protocol in `compiler/fslock/src/lib.rs` and
   `driver.rs::publish_file`, and decide whether resolving a symlinked destination
   (rather than refusing it) is the approved alias policy.
2. Accept or amend the manifest field set as the DO026 trust boundary, in
   particular the native library `default-search` record and the
   `dependencies_complete=false` overclaim rejection.
3. Accept the documented consistency boundary in §5.4, or require a stronger
   mechanism before DO026.
4. Confirm the C03 exclusions in §6.4 (portable arithmetic, Windows sanitizers).
5. Authorise an exact-commit CI run (Ubuntu, macOS, Windows) for AC26, including a
   Windows execution of the new publication-safety tests.
6. Decide whether ADR-023/ADR-030 should be amended to describe the hard-link
   backup and the single-rename install.
7. Then, and only then, consider Phase 2 acceptance. This report does not declare
   it.

---

## 15. Final working-tree status

Recorded after all gates, all documents and the PDF were produced.

### 15.1 Tracked files modified (4)

```text
 M compiler/cli/src/driver.rs
 M compiler/cli/tests/separate_compilation.rs
 M compiler/fslock/src/lib.rs
 M scripts/sanitizers.sh
```

### 15.2 Tracked files added (1)

```text
?? compiler/cli/tests/publication_safety.rs
```

(The file is present in the working tree only. Staging or committing it is not
authorized by this order.)

### 15.3 Documentation added by this order

```text
docs/development/DO0252_FINAL_CLOSURE_REPORT.md
docs/development/DO0252_FINAL_CLOSURE_TRACEABILITY.md
docs/development/evidence/do0252-final-closure/   (19 files, including SHA256SUMS)
E Language Report/E-Language-Technical-Report-DO025.2-Final-Closure.pdf
```

### 15.4 Documentation appended, not rewritten

```text
docs/development/DEVBRIDGE_PHASE01_TECHNICAL_REPORT.md   (§31 added)
docs/development/PHASE01_ARCHITECT_HANDOVER.md           (limitation note added)
```

### 15.5 Preserved

- All 124 pre-existing untracked entries (Phase 1 evidence, reports, `E Language
  Promo/`, `E Language Report/`, `docs/development/evidence/devbridge-phase01/`)
  are untouched; the untracked count is now 147 = 124 + 23 new files.
- No file was deleted, renamed or reverted.
- No commit, push, merge, tag, release, branch creation or worktree was performed.
- HEAD is still `57c489ff6d8dd98120cd7f0f385ad8bf89831c16`.

### 15.6 Reproduce this evidence

```bash
bash docs/development/evidence/do0252-final-closure/run-gates.sh
shasum -a 256 -c docs/development/evidence/do0252-final-closure/SHA256SUMS
```
